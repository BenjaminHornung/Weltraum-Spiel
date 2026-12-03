use serde::Serialize;

use crate::{
    DEFAULT_SEED, Edit, REPEAT_SPHERE_CENTERS, REPEAT_SPHERE_INTERVAL_STEPS,
    REPEAT_SPHERE_REST_STEPS, SPHERE_IMPULSE, SPHERE_RADIUS, StepReport, TerrainKind, World,
    WorldConfig,
};

#[derive(Clone, Copy, Debug)]
pub enum Case {
    Halle,
    Turm,
    Haus,
    RepeatSphere,
}

impl Case {
    pub fn verify(self) -> Result<Digest, String> {
        let reference = self.run(|_| {})?;
        let replay = self.run(|_| {})?;
        if reference != replay {
            return Err(format!(
                "{self:?} replay differs: {reference:?} vs {replay:?}"
            ));
        }
        Ok(reference)
    }

    pub(crate) fn run(self, mut before_step: impl FnMut(&mut World)) -> Result<Digest, String> {
        let repeat_sphere = matches!(self, Self::RepeatSphere);
        let terrain = match self {
            Self::Halle => TerrainKind::Halle,
            Self::Turm => TerrainKind::Turm,
            Self::Haus => TerrainKind::Haus,
            Self::RepeatSphere => TerrainKind::Sprengplatz,
        };
        let steps = if repeat_sphere {
            1 + (REPEAT_SPHERE_CENTERS.len() - 1) * REPEAT_SPHERE_INTERVAL_STEPS
                + REPEAT_SPHERE_REST_STEPS
        } else if matches!(self, Self::Haus) {
            3600
        } else {
            1320
        };
        let mut world = World::new(WorldConfig {
            terrain,
            seed: DEFAULT_SEED,
            haufen_count: 200,
        });
        let mut digest = Digest {
            trace_hash: 0xcbf29ce484222325,
            ..Digest::default()
        };
        world.take_changes();
        for step in 0..steps {
            if repeat_sphere
                && step % REPEAT_SPHERE_INTERVAL_STEPS == 0
                && let Some(&center) =
                    REPEAT_SPHERE_CENTERS.get(step / REPEAT_SPHERE_INTERVAL_STEPS)
            {
                world.submit(Edit::Sphere {
                    center,
                    radius: SPHERE_RADIUS,
                    impulse: SPHERE_IMPULSE,
                });
            } else if !repeat_sphere && step == 0 {
                world.submit(Edit::StructureBlast);
            }
            before_step(&mut world);
            let report = world.step();
            if report.max_terrain_penetration_m > 0.25 {
                return Err(format!(
                    "{self:?}: terrain penetration {:.3} m in step {}",
                    report.max_terrain_penetration_m, report.step
                ));
            }
            if report.initial_cells
                != report.terrain_cells
                    + report.loose_cells
                    + report.body_cells
                    + report.particle_cells
                    + report.direct_removed_cells_total
                    + report.implicit_lost_cells_total
                    + report.unspawned_cells
                || report.initial_mass_kg
                    != report.terrain_mass_kg
                        + report.loose_mass_kg
                        + report.body_mass_kg
                        + report.particle_mass_kg
                        + report.direct_removed_mass_kg
                        + report.implicit_lost_mass_kg
                        + report.unspawned_mass_kg
            {
                return Err(format!(
                    "{self:?}: cell or mass balance failed in step {}",
                    report.step
                ));
            }
            digest.record(&report, step + 60 >= steps);
            world.take_changes();
        }
        digest.state_hash = world.state_hash();
        Ok(digest)
    }
}

#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Digest {
    pub state_hash: String,
    pub body_count: usize,
    pub bodies_created: usize,
    pub impact_fragments: usize,
    pub particle_groups: usize,
    pub returned_bodies: usize,
    pub fragment_cells: usize,
    pub fragment_particle_cells: usize,
    pub pending_fragments: usize,
    pub pending_detached_cells: usize,
    pub pending_detached_parts: usize,
    pub pending_detached_counts_exact: bool,
    pub max_detached_age_steps: u64,
    pub max_plan_age_steps: u64,
    pub pending_changes: usize,
    pub last_pose_change_step: u64,
    pub steps: u64,
    pub max_terrain_penetration_m: f32,
    pub max_physics_substeps: usize,
    pub final_second_pose_delta_mm_per_second: f32,
    pub final_second_quiet_awake: usize,
    pub final_second_block_changes: usize,
    pub final_second_suppressed_block_changes: usize,
    pub rest_quiet_window_end_step: Option<u64>,
    pub rest_settled_step: Option<u64>,
    pub rest_stable_steps: u64,
    pub retirement_wake_waves: u64,
    pub rest_retained_large_bodies: usize,
    pub rest_retained_geometry_bodies: usize,
    trace_hash: u64,
}

impl Digest {
    fn record(&mut self, report: &StepReport, final_second: bool) {
        self.steps = report.step;
        self.rest_quiet_window_end_step = report.rest_quiet_window_end_step;
        self.rest_settled_step = report.rest_settled_step;
        self.rest_stable_steps = report.rest_stable_steps;
        self.retirement_wake_waves = report.retirement_wake_waves;
        self.rest_retained_large_bodies = report.rest_retained_large_bodies;
        self.rest_retained_geometry_bodies = report.rest_retained_geometry_bodies;
        self.max_physics_substeps = self.max_physics_substeps.max(report.physics_substeps);
        self.max_terrain_penetration_m = self
            .max_terrain_penetration_m
            .max(report.max_terrain_penetration_m);
        if report.max_pose_delta_mm_per_second > 1.0 {
            self.last_pose_change_step = report.step;
        }
        self.body_count = report.body_count;
        self.bodies_created += report.new_bodies;
        self.impact_fragments += report.impact_body_fragments;
        self.particle_groups += report.particles;
        self.returned_bodies += report.returned_bodies;
        self.fragment_cells = report.fragment_cells_total;
        self.fragment_particle_cells = report.fragment_particle_cells_total;
        self.pending_fragments = report.release_queue_length;
        self.pending_detached_cells = report.detached_waiting_cells;
        self.pending_detached_parts = report.detached_waiting_parts;
        self.pending_detached_counts_exact = report.detached_waiting_counts_exact;
        self.max_detached_age_steps = self.max_detached_age_steps
            .max(report.oldest_detached_wait_steps).max(report.release_wait_max_steps);
        self.max_plan_age_steps = self.max_plan_age_steps
            .max(report.oldest_plan_wait_steps).max(report.completed_plan_age_steps);
        self.pending_changes =
            report.generation_pending + report.connectivity_pending + report.impact_pending;
        if final_second {
            self.final_second_pose_delta_mm_per_second = self
                .final_second_pose_delta_mm_per_second
                .max(report.max_pose_delta_mm_per_second);
            self.final_second_quiet_awake =
                self.final_second_quiet_awake.max(report.quiet_awake_bodies);
            self.final_second_block_changes += report.changed_terrain_blocks;
            self.final_second_suppressed_block_changes += report.unchanged_dirty_blocks_suppressed;
        }
        for value in [
            report.body_count,
            report.new_bodies,
            report.impact_body_fragments,
            report.particles,
            report.particle_cells,
            report.returned_bodies,
            report.fragment_cells_total,
            report.fragment_particle_cells_total,
            report.stability_released_cells,
            report.terrain_cells,
            report.loose_cells,
            report.work_units,
            report.detached_waiting_cells,
            report.detached_waiting_parts,
            usize::from(report.detached_waiting_counts_exact),
            report.oldest_detached_wait_steps as usize,
            report.oldest_plan_wait_steps as usize,
            report.completed_plan_age_steps as usize,
        ] {
            for byte in (value as u64).to_le_bytes() {
                self.trace_hash = (self.trace_hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
    }
}
