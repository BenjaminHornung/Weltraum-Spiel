use std::ops::Range;

use super::*;
use crate::sprengplatz::{FractureEdit, FracturePlan, RegionBox};

pub(super) const EDIT_ADMISSION_UNITS: usize = 1;
const EDIT_VISITS_PER_UNIT: usize = 16;
const EDIT_COLLIDER_VISITS_PER_UNIT: usize = 28;
const MAX_EDIT_BATCH_CELLS: usize = 1024;
const EDIT_COLLIDER_ASSEMBLY_UNITS: usize = 30;
const EDIT_COLLIDER_EMPTY_UNITS: usize = 2;
const EDIT_COLLIDER_INSTALL_UNITS: usize = 4;
const EDIT_COMMIT_BASE_UNITS: usize = 4;
const EDIT_SELECTION_PRICE: WorkPrice = WorkPrice::new(3, 20);
const RELEASE_INVALIDATION_VISIT_UNITS: usize = 1_800;

fn ordered_entries<K: Serialize, V: Serialize, S: serde::Serializer>(
    map: &BTreeMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(map.iter())
}

#[derive(Serialize)]
pub(super) struct EditOffer {
    pub(super) edit: Edit,
    pub(super) step: u64,
    pub(super) expected_material: Option<u8>,
}

#[derive(Serialize)]
pub(super) struct DirectEdit {
    edit: Edit,
    offered_step: u64,
    selection: EditSelection,
    plan: Option<FracturePlan>,
    blast: Option<einsturz::Blast>,
    #[serde(serialize_with = "ordered_entries")]
    blocks: BTreeMap<Cell, VecDeque<Cell>>,
    batch: Option<EditBatch>,
    started: bool,
    defer_standing: bool,
}

#[derive(Serialize)]
enum EditSelection {
    Fracture(FractureEdit),
    Special {
        regions: VecDeque<RegionBox>,
        cursor: usize,
        supports: Option<(crate::BuildingScene, u32, usize)>,
    },
    Done,
}

#[derive(Serialize)]
struct EditBatch {
    cells: Vec<Cell>,
    rebuild: Vec<Cell>,
    #[serde(serialize_with = "ordered_entries")]
    revisions: BTreeMap<Cell, u64>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    removed: HashSet<Cell>,
    prepared: usize,
    shape_cursor: usize,
    shape_cells: Vec<Cell>,
    #[serde(skip)]
    shapes: Vec<(Cell, Option<SharedShape>)>,
}

impl DirectEdit {
    fn new(world: &World, offer: EditOffer) -> Self {
        let edit = offer.edit;
        let mut blast = None;
        let selection = match edit {
            Edit::SupportGroup { index } => EditSelection::Special {
                regions: VecDeque::new(),
                cursor: 0,
                supports: match world.config.terrain {
                    TerrainKind::Bauwerk(scene) => Some((scene, index, 0)),
                    _ => None,
                },
            },
            Edit::StructureBlast | Edit::HouseSideBlast | Edit::HouseWallHole => {
                let regions = if matches!(world.config.terrain, TerrainKind::Haus) {
                    vec![einsturz::house_wall_edit(matches!(edit, Edit::HouseWallHole))]
                } else if matches!(edit, Edit::StructureBlast) {
                    blast = einsturz::Blast::for_terrain(world.config.terrain);
                    blast.as_ref().map(einsturz::Blast::regions).unwrap_or_default()
                } else {
                    Vec::new()
                };
                EditSelection::Special {
                    regions: regions.into(),
                    cursor: 0,
                    supports: None,
                }
            }
            Edit::Impact { cell, .. }
                if offer.expected_material.is_some()
                    && world.terrain.material_at(Cell(cell)) != offer.expected_material =>
            {
                EditSelection::Done
            }
            _ => FractureEdit::new(&world.terrain, edit)
                .map_or(EditSelection::Done, EditSelection::Fracture),
        };
        Self {
            edit,
            offered_step: offer.step,
            selection,
            plan: None,
            blast,
            blocks: BTreeMap::new(),
            batch: None,
            started: false,
            defer_standing: false,
        }
    }

    fn select(&mut self, world: &World, work: &mut WorkBudget) -> bool {
        match &mut self.selection {
            EditSelection::Fracture(scan) => {
                let has_loose = world.rubble.ground.len() != 0;
                if !scan.advance_observing_sphere(&world.terrain, work, |cell| {
                    if has_loose && world.rubble.ground.material(cell).is_some() {
                        self.blocks.entry(cell.block()).or_default().push_back(cell);
                    }
                }) {
                    return false;
                }
                let selection = std::mem::replace(&mut self.selection, EditSelection::Done);
                let EditSelection::Fracture(scan) = selection else {
                    unreachable!()
                };
                self.plan = scan.finish(world.config.seed, self.offered_step);
            }
            EditSelection::Special {
                regions,
                cursor,
                supports,
            } => loop {
                if let Some(region) = regions.front().copied() {
                    if !work.try_charge(1) {
                        return false;
                    }
                    let end = (*cursor + EDIT_VISITS_PER_UNIT).min(region.volume());
                    for index in *cursor..end {
                        let cell = region.cell_at(index);
                        if world.terrain.contains(cell)
                            && self.blast.as_ref().is_none_or(|blast| blast.contains(cell))
                        {
                            self.blocks.entry(cell.block()).or_default().push_back(cell);
                        }
                    }
                    *cursor = end;
                    if end == region.volume() {
                        regions.pop_front();
                        *cursor = 0;
                    }
                } else if let Some((scene, group, index)) = supports
                    && *index < scene.support_grid().volume()
                {
                    if !work.try_charge(1) {
                        return false;
                    }
                    let grid = scene.support_grid();
                    let end = (*index + EDIT_VISITS_PER_UNIT).min(grid.volume());
                    for i in *index..end {
                        if let Some(region) = scene.support_region(*group, grid.cell_at(i)) {
                            regions.push_back(region);
                        }
                    }
                    *index = end;
                } else {
                    self.selection = EditSelection::Done;
                    break;
                }
            },
            EditSelection::Done => {}
        }
        true
    }

    fn select_plan_cells(&mut self, work: &mut WorkBudget) -> bool {
        if let Some(plan) = &mut self.plan {
            // The plan uses its cut mask during fracture; the commit owns the cell list.
            while !plan.removed.is_empty() {
                if !work.try_charge(1) {
                    return false;
                }
                for _ in 0..EDIT_VISITS_PER_UNIT {
                    let Some(cell) = plan.removed.pop() else {
                        break;
                    };
                    self.blocks.entry(cell.block()).or_default().push_back(cell);
                }
            }
        }
        true
    }

    fn can_commit_with_checkpoint(&self, damage: &DamageWork, work: &mut WorkBudget) -> bool {
        if self.started
            && !damage.search.as_ref().is_some_and(ConnectivitySearch::materializing_detached_walk)
        {
            return true;
        }
        let Some((&home, cells)) = self.blocks.first_key_value() else { return true };
        if !work.try_charge(1) || damage.checkpoint_touches_block(home) {
            return false;
        }
        if let Some(search) = &damage.stability {
            let count = cells.len().min(MAX_EDIT_BATCH_CELLS);
            if !work.try_charge(count.div_ceil(EDIT_VISITS_PER_UNIT))
                || cells.iter().take(count).any(|&cell| search.touches(cell))
            {
                return false;
            }
        }
        if self.blocks.len() == 1 && cells.len() <= MAX_EDIT_BATCH_CELLS
            && let Some(plan) = &self.plan
        {
            for block in plan.affected_blocks() {
                if !work.try_charge(1) || damage.checkpoint_touches_block(block) {
                    return false;
                }
            }
        }
        true
    }

    fn advance_batch(
        &mut self,
        world: &World,
        work: &mut WorkBudget,
        collider: &mut crate::work::WorkMeasure,
    ) -> bool {
        // A commit can replace the changed block and up to six seam neighbors.
        let overhead = EDIT_COMMIT_BASE_UNITS + 7 * EDIT_COLLIDER_INSTALL_UNITS;
        let capacity = work.limit().saturating_sub(overhead);
        let loose_cells = if matches!(self.edit, Edit::Sphere { .. }) {
            world.rubble.ground.len()
        } else {
            0
        };
        let loose_units = LooseCollision::PROJECT_TILE_UNITS;
        let cap = capacity
            .saturating_sub(loose_projection_quote(loose_cells))
            .max(capacity / (1 + loose_units))
            .min(MAX_EDIT_BATCH_CELLS);
        if self.batch.as_ref().is_some_and(|batch| {
            batch.cells.len() > cap
                || batch.revisions.iter().any(|(&key, &revision)| {
                    revision != world.terrain_block_revision(key)
                })
        }) {
            self.batch = None;
        }
        if self.batch.is_none() {
            let Some((_, block)) = self.blocks.first_key_value() else {
                return true;
            };
            let len = block.len().min(cap);
            if len == 0 || !work.try_charge(len.div_ceil(EDIT_VISITS_PER_UNIT)) {
                return false;
            }
            let cells: Vec<_> = block.iter().take(len).copied().collect();
            let mut rebuild = BTreeSet::new();
            let mut revisions = BTreeMap::new();
            for &cell in &cells {
                if world.terrain.contains(cell) {
                    world.collect_collider_blocks(cell, &mut rebuild);
                }
                let key = cell.block();
                revisions.insert(key, world.terrain_block_revision(key));
                for (axis, local) in cell.local().0.into_iter().enumerate() {
                    if local == 0 || local == WIDTH - 1 {
                        let neighbor = key.offset(axis, if local == 0 { -1 } else { 1 });
                        revisions.insert(neighbor, world.terrain_block_revision(neighbor));
                    }
                }
            }
            self.batch = Some(EditBatch {
                removed: cells.iter().copied().collect(),
                cells,
                rebuild: rebuild.into_iter().collect(),
                revisions,
                prepared: 0,
                shape_cursor: 0,
                shape_cells: Vec::new(),
                shapes: Vec::new(),
            });
        }
        let batch = self.batch.as_mut().unwrap();
        let home = batch.cells[0].block();
        let started = now_ms();
        let before = work.used();
        while let Some(&key) = batch.rebuild.get(batch.prepared) {
            const BLOCK_SLOTS: usize = (WIDTH * WIDTH * WIDTH) as usize;
            while batch.shape_cursor < BLOCK_SLOTS {
                if !work.try_charge(1) {
                    collider.record(work.used() - before, now_ms() - started);
                    return false;
                }
                let end = (batch.shape_cursor + EDIT_COLLIDER_VISITS_PER_UNIT).min(BLOCK_SLOTS);
                batch.shape_cells.extend(
                    world
                        .terrain
                        .block_cells_in(key, batch.shape_cursor..end)
                        .filter(|cell| key != home || !batch.removed.contains(cell)),
                );
                batch.shape_cursor = end;
            }
            let assembly = if batch.shape_cells.is_empty() {
                EDIT_COLLIDER_EMPTY_UNITS
            } else {
                EDIT_COLLIDER_ASSEMBLY_UNITS
            };
            if !work.try_charge(assembly) {
                collider.record(work.used() - before, now_ms() - started);
                return false;
            }
            // Parry builds one fixed-size block's BVH and its face flags together.
            let shape = terrain_shape_from_cells(key, batch.shape_cells.drain(..));
            batch.shapes.push((key, shape));
            batch.prepared += 1;
            batch.shape_cursor = 0;
        }
        collider.record(work.used() - before, now_ms() - started);
        let edit_units = EDIT_COMMIT_BASE_UNITS + batch.cells.len();
        let install_units = batch.shapes.len() * EDIT_COLLIDER_INSTALL_UNITS
            + loose_projection_quote(batch.cells.len().min(loose_cells));
        // Reserve both collider installs before mutating either occupancy owner.
        work.remaining() >= edit_units + install_units && work.try_charge(edit_units)
    }
}

fn loose_projection_quote(cells: usize) -> usize {
    cells.min(LooseCollision::MAX_PROJECT_TILES_PER_TERRAIN_BLOCK) * LooseCollision::PROJECT_TILE_UNITS
}

#[derive(Clone, Copy, Serialize)]
enum InvalidationSource {
    Current,
    Next,
}

#[derive(Serialize)]
pub(super) struct ReleaseInvalidation {
    source: InvalidationSource,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    removed: HashSet<Cell>,
    removed_range: Range<usize>,
    removed_indexed: usize,
    plans_range: Range<usize>,
    checked_fragments: usize,
    plan: Option<usize>,
    member: usize,
    touches: bool,
    seeded: bool,
    retained: VecDeque<QueuedFragment>,
}

impl World {
    pub(super) fn apply_direct_edits(
        &mut self,
        work: &mut WorkBudget,
        report: &mut StepReport,
    ) -> bool {
        let before = work.used();
        let mut changed = false;
        let hold_edits = self.oldest_detached_step()
            .is_some_and(|since| self.step - since >= DEADLINE_SERVICE_AGE);
        while work.remaining() > 0 && self.advance_release_invalidation(work, report) {
            if hold_edits {
                break;
            }
            if self.active_edit.is_none() {
                if self.pending_edits.is_empty() || !work.try_charge(EDIT_ADMISSION_UNITS) {
                    break;
                }
                let offer = self.pending_edits.pop_front().unwrap();
                self.active_edit = Some(DirectEdit::new(self, offer));
                report.edits_accepted += 1;
            }
            let mut edit = self.active_edit.take().unwrap();
            let started = now_ms();
            let visit_limit = work.remaining().saturating_mul(2);
            let (selected, _) = work.with_price_limit(EDIT_SELECTION_PRICE, visit_limit, |work| {
                edit.select(self, work) && edit.select_plan_cells(work)
            });
            report.generate_ms += now_ms() - started;
            if !selected {
                self.active_edit = Some(edit);
                break;
            }
            if self.release_queue.is_empty() && self.damage.protects_checkpoint(self.step)
                && !edit.can_commit_with_checkpoint(&self.damage, work)
            {
                self.active_edit = Some(edit);
                break;
            }
            let started = now_ms();
            let prepared = edit.advance_batch(self, work, &mut report.work_by_kind.collider_build);
            report.rapier_transfer_ms += now_ms() - started;
            if !prepared {
                self.active_edit = Some(edit);
                break;
            }
            if let Some(batch) = edit.batch.take() {
                let home = batch.cells[0].block();
                let cells = edit.blocks.get_mut(&home).unwrap();
                cells.drain(..batch.cells.len());
                if cells.is_empty() {
                    edit.blocks.remove(&home);
                }
                changed |= self.commit_edit_batch(&mut edit, batch, work, report);
            }
            if !edit.blocks.is_empty() {
                self.active_edit = Some(edit);
            }
        }
        report.edits_offered = std::mem::take(&mut self.edits_offered);
        report.edits_waiting = self.pending_edits.len();
        report.oldest_edit_wait_steps = self
            .pending_edits
            .front()
            .map_or(0, |offer| self.step - offer.step);
        report.edits_in_progress = usize::from(self.active_edit.is_some());
        report.edit_work_units = work.used() - before;
        changed
    }

    fn commit_edit_batch(
        &mut self,
        edit: &mut DirectEdit,
        batch: EditBatch,
        work: &mut WorkBudget,
        report: &mut StepReport,
    ) -> bool {
        let mut accepted = DamageWork::default();
        let mut impact_chips = Vec::new();
        let mut removed_loose = Vec::new();
        let sphere = matches!(edit.edit, Edit::Sphere { .. });
        let install_units = batch.shapes.len() * EDIT_COLLIDER_INSTALL_UNITS;
        let started = now_ms();
        for cell in batch.cells {
            let Some(material_id) = self.terrain.material_at(cell) else {
                if sphere && let Some(material_id) = self.rubble.ground.remove(cell) {
                    self.note_loose_change(cell);
                    self.direct_removed.record(Voxel { cell, material_id });
                    report.removed_cells += 1;
                    removed_loose.push(cell);
                }
                continue;
            };
            self.terrain.remove(cell);
            self.rubble.ground.terrain_changed(cell);
            if self.queued_detached_members.remove(&cell) {
                self.queued_detached_cells -= 1;
            }
            self.damage.mark_waiting_removed(cell);
            self.next_damage.mark_waiting_removed(cell);
            let voxel = Voxel { cell, material_id };
            if matches!(edit.edit, Edit::Impact { .. }) {
                impact_chips.push(voxel);
            } else {
                self.direct_removed.record(voxel);
                report.removed_cells += 1;
            }
            accepted.affected_blocks.insert(cell.block());
            accepted.applied.removed.push(cell);
            self.dirty_blocks.insert(cell.block());
        }
        if !impact_chips.is_empty() {
            report.impact_terrain_cells += impact_chips.len();
            self.publish_particle(
                &impact_chips,
                WORLD_ORIGIN,
                Pose::IDENTITY,
                |_| Vector::Y * 0.5,
                report,
            );
        }
        let changed_fixed = !accepted.applied.removed.is_empty();
        if changed_fixed && !edit.started {
            edit.started = true;
            let isolated_blast = edit.blast.is_some()
                && self.pending_edits.is_empty()
                && self.bodies.is_empty();
            edit.defer_standing = (edit.plan.is_some() || isolated_blast)
                && !self.damage.pending()
                && !self.next_damage.pending()
                && self.release_queue.is_empty();
            match edit.edit {
                Edit::Cut { cell } | Edit::Grenade { cell } | Edit::Impact { cell, .. } => {
                    self.edit_centers.push(Cell(cell));
                }
                Edit::Sphere { center, radius, impulse } => {
                    self.edit_centers.push(Cell(center));
                    if impulse.is_finite() && impulse > 0.0 {
                        self.impulses.push(SphereImpulse {
                            center: local_meters(Cell(center), WORLD_ORIGIN)
                                + Vector::splat(0.5 * CELL_SIZE),
                            reach: (radius + sprengplatz::SPHERE_FRACTURE_MARGIN) as f32 * CELL_SIZE,
                            speed: impulse,
                        });
                    }
                }
                Edit::StructureBlast => {
                    if let Some(blast) = edit.blast.take() {
                        self.edit_centers.push(blast.center);
                        self.structure_launch = Some(blast);
                    }
                }
                _ => {}
            }
        }
        if edit.blocks.is_empty()
            && edit.started
            && let Some(plan) = edit.plan.take()
        {
            accepted.affected_blocks.extend(plan.affected_blocks());
            accepted.plans.push_back(plan);
            report.fracture_plans_accepted += 1;
        }
        if accepted.pending() || !accepted.plans.is_empty() {
            let interrupted = self
                .damage
                .invalidate(self.step, &accepted.applied.removed, &accepted.affected_blocks);
            report.edit_search_restarts += usize::from(interrupted);
            let overlaps_queue = !self.release_queue.is_empty()
                && accepted
                    .affected_blocks
                    .iter()
                    .any(|key| self.queued_blocks.contains(key));
            let removed_count = accepted.applied.removed.len();
            let plan_count = accepted.plans.len();
            let (source, removed_start, plans_start) = if interrupted {
                // Invalidation discarded stale search cursors; retain their input.
                let removed_start = self.damage.applied.removed.len();
                let plans_start = self.damage.plans.len();
                self.damage.append(accepted);
                (InvalidationSource::Current, removed_start, plans_start)
            } else {
                let removed_start = self.next_damage.applied.removed.len();
                let plans_start = self.next_damage.plans.len();
                self.next_damage.append(accepted);
                (InvalidationSource::Next, removed_start, plans_start)
            };
            if overlaps_queue {
                self.begin_release_invalidation(
                    source,
                    removed_start..removed_start + removed_count,
                    plans_start..plans_start + plan_count,
                );
            }
        }
        report.apply_ms += now_ms() - started;
        let changed_loose = !removed_loose.is_empty();
        if changed_fixed {
            work.charge(install_units);
            let started = now_ms();
            self.install_terrain_colliders(batch.shapes);
            let elapsed = now_ms() - started;
            report.work_by_kind.collider_build.record(install_units, elapsed);
            report.rapier_transfer_ms += elapsed;
        }
        if changed_loose {
            let started = now_ms();
            let before = work.used();
            self.loose_collision.project(&mut self.physics, &self.rubble.ground, removed_loose, work);
            let elapsed = now_ms() - started;
            report.work_by_kind.loose.record(work.used() - before, elapsed);
            report.rapier_transfer_ms += elapsed;
        }
        changed_fixed || changed_loose
    }

    pub(super) fn start_release_invalidation(&mut self) {
        if self.release_queue.is_empty() {
            return;
        }
        self.begin_release_invalidation(
            InvalidationSource::Next,
            0..self.next_damage.applied.removed.len(),
            0..self.next_damage.plans.len(),
        );
    }

    fn begin_release_invalidation(
        &mut self,
        source: InvalidationSource,
        removed_range: Range<usize>,
        plans_range: Range<usize>,
    ) {
        if removed_range.is_empty() && plans_range.is_empty() {
            return;
        }
        self.release_invalidation = Some(ReleaseInvalidation {
            source,
            removed: HashSet::new(),
            removed_indexed: removed_range.start,
            removed_range,
            plans_range,
            checked_fragments: 0,
            plan: None,
            member: 0,
            touches: false,
            seeded: false,
            retained: VecDeque::new(),
        });
    }

    pub(super) fn release_queue_count(&self) -> usize {
        self.release_queue.len()
            + self
                .release_invalidation
                .as_ref()
                .map_or(0, |pending| pending.retained.len())
    }

    pub(super) fn oldest_release_step(&self) -> Option<u64> {
        self.queued_detached_ages.first_key_value().map(|(&age, _)| age)
    }

    pub(super) fn oldest_edit_step(&self) -> Option<u64> {
        self.active_edit
            .as_ref()
            .map(|edit| edit.offered_step)
            .or_else(|| self.pending_edits.front().map(|offer| offer.step))
    }

    pub(super) fn direct_edit_defers_topology(&self) -> bool {
        self.active_edit.as_ref().is_some_and(|edit| edit.defer_standing)
    }

    pub(super) fn oldest_terrain_impact_offer_step(&self) -> Option<u64> {
        self.active_edit.as_ref()
            .filter(|edit| matches!(edit.edit, Edit::Impact { .. }))
            .map(|edit| edit.offered_step)
            .into_iter()
            .chain(self.pending_edits.iter()
                .filter(|offer| matches!(offer.edit, Edit::Impact { .. }))
                .map(|offer| offer.step))
            .min()
    }

    fn advance_release_invalidation(
        &mut self,
        work: &mut WorkBudget,
        report: &mut StepReport,
    ) -> bool {
        let Some(mut pending) = self.release_invalidation.take() else {
            return true;
        };
        let started = now_ms();
        let before = work.used();
        let visits = &mut report.release_invalidation_visit_units;
        let damage = match pending.source {
            InvalidationSource::Current => &mut self.damage,
            InvalidationSource::Next => &mut self.next_damage,
        };
        let done = pending.advance(
            damage, work, &self.terrain, &mut self.release_queue, &mut self.large_release,
            &mut self.queued_detached_members, &mut self.queued_detached_cells,
            &mut self.queued_detached_ages, visits,
        );
        if done {
            self.release_queue = pending.retained;
            if self.release_queue.is_empty() {
                self.queued_blocks.clear();
                self.queued_partition_exact = true;
                self.queued_detached_members.clear();
            }
        } else {
            self.release_invalidation = Some(pending);
        }
        let elapsed = now_ms() - started;
        report.work_by_kind.release.record(work.used() - before, elapsed);
        report.invalidate_releases_ms += elapsed;
        done
    }
}

impl ReleaseInvalidation {
    fn advance(
        &mut self,
        damage: &mut DamageWork,
        work: &mut WorkBudget,
        terrain: &Terrain,
        queue: &mut VecDeque<QueuedFragment>,
        large_release: &mut Option<LargeRelease>,
        queued_members: &mut BlockCellSet,
        queued_cells: &mut usize,
        queued_ages: &mut BTreeMap<u64, usize>,
        visits: &mut usize,
    ) -> bool {
        while self.removed_indexed < self.removed_range.end {
            if !work.try_charge(1) {
                return false;
            }
            let end = (self.removed_indexed + EDIT_VISITS_PER_UNIT).min(self.removed_range.end);
            self.removed.extend(damage.applied.removed[self.removed_indexed..end].iter().copied());
            self.removed_indexed = end;
        }
        while let Some(fragment) = queue.front() {
            let expensive = self.touches || self.plan.is_some()
                || self.removed_range.len() < fragment.members.len();
            if (expensive && *visits == RELEASE_INVALIDATION_VISIT_UNITS) || !work.try_charge(1) {
                return false;
            }
            *visits += usize::from(expensive);
            let visit_limit = if expensive { EDIT_VISITS_PER_UNIT / 2 } else { EDIT_VISITS_PER_UNIT };
            let mut end = (self.member + visit_limit).min(fragment.members.len());
            let mut len = fragment.members.len();
            if self.touches {
                for voxel in &fragment.members[self.member..end] {
                    if terrain.contains(voxel.cell) {
                        if queued_members.remove(&voxel.cell) {
                            *queued_cells -= 1;
                        }
                        damage.remember_waiting(voxel.cell, fragment.detached_step);
                        if !self.seeded {
                            damage.seeds.push(voxel.cell);
                            self.seeded = true;
                        }
                    }
                }
            } else {
                if let Some(index) = self.plan {
                    let (touches, done) = damage.plans[index].check_intersection(
                        &fragment.members, &mut self.member, visit_limit,
                    );
                    self.touches = touches;
                    if !touches && !done {
                        continue;
                    }
                    end = len;
                } else if self.removed_range.len() < len {
                    let removed = &damage.applied.removed[self.removed_range.clone()];
                    len = removed.len();
                    end = (self.member + visit_limit).min(len);
                    self.touches = removed[self.member..end].iter().any(|cell| {
                        fragment.members.binary_search_by_key(&cell.order_zyx(), |voxel| voxel.cell.order_zyx()).is_ok()
                    });
                } else {
                    self.touches = fragment.members[self.member..end].iter().any(|voxel| self.removed.contains(&voxel.cell));
                }
                if self.touches {
                    self.member = 0;
                    continue;
                }
            }
            self.member = end;
            if end == len {
                let next_plan = self.plan.map_or(self.plans_range.start, |index| index + 1);
                if !self.touches && self.plans_range.contains(&next_plan) {
                    self.member = 0;
                    self.plan = Some(next_plan);
                    continue;
                }
                let fragment = queue.pop_front().unwrap();
                if self.touches {
                    untrack_release_age(queued_ages, fragment.detached_step);
                    if self.checked_fragments == 0 {
                        *large_release = None;
                    }
                } else {
                    self.retained.push_back(fragment);
                }
                self.checked_fragments += 1;
                self.member = 0;
                self.plan = None;
                self.seeded = false;
                self.touches = false;
            }
        }
        true
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
#[path = "rubble_edit_tests.rs"]
mod rubble_edit_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::cells;

    fn test_world(terrain: Terrain) -> World {
        World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: 1,
                haufen_count: 0,
            },
            terrain,
            None,
        )
        .unwrap()
    }

    #[test]
    fn started_two_block_edit_waits_for_the_overlapping_proof() {
        let mut world = test_world(Terrain::default());
        let first = Cell([15, 18, 1]);
        let overlap = Cell([17, 18, 1]);
        let survivor = Cell([17, 17, 1]);
        for cell in [first, overlap, survivor] {
            world.terrain.insert(Voxel { cell, material_id: 7 });
        }
        world.rebuild_terrain_colliders(BTreeSet::from([first.block(), overlap.block()]));
        world.damage.seeds.push(overlap);
        let mut search = ConnectivitySearch::new(&AppliedChanges::default(), vec![overlap]);
        let mut slices = ConnectivitySlices {
            labels: WorkBudget::new(usize::MAX),
            members: WorkBudget::new(0),
            seams: WorkBudget::new(usize::MAX),
        };
        assert!(search.advance_at(
            &mut world.terrain, &mut WorkBudget::new(usize::MAX), Some(12), &mut slices,
        ).is_none());
        assert!(search.materializing_detached_walk());
        assert!(!search.touches_block(first.block()));
        assert!(search.touches_block(overlap.block()));
        world.damage.search = Some(search);

        world.step = 25;
        world.submit(Edit::Cut { cell: first.0 });
        let mut report = StepReport::default();
        assert!(world.apply_direct_edits(&mut WorkBudget::new(6_000), &mut report));
        assert!(!world.terrain.contains(first), "the disjoint first block can commit");
        assert!(world.terrain.contains(overlap), "a started edit must wait at the proved block");
        assert!(world.active_edit.as_ref().is_some_and(|edit| edit.started));
        assert_eq!(world.oldest_detached_step(), Some(12));

        world.step = 38;
        slices.members = WorkBudget::new(usize::MAX);
        let result = world.damage.search.as_mut().unwrap().advance_at(
            &mut world.terrain, &mut WorkBudget::new(usize::MAX), Some(38), &mut slices,
        ).unwrap();
        assert_eq!(result.proof_steps.front(), Some(&Some(12)));
        world.queue_disconnected(result, 38, true);
        assert!(world.apply_direct_edits(&mut WorkBudget::new(6_000), &mut report));
        assert!(world.active_edit.is_none());
        assert!(!world.terrain.contains(overlap));
        assert!(world.terrain.contains(survivor));
        let mut carry = world.damage.enqueue_age.take().unwrap();
        assert!(carry.advance(&world.terrain, &mut world.damage, &mut WorkBudget::new(20)));
        assert_eq!(world.damage.detached_waiting(), (1, Some(12)));
    }

    #[test]
    fn radius_sixteen_and_backlog_drain_in_fifo_slices() {
        let mut terrain = Terrain::default();
        for cell in cells(Cell([0; 3]), Cell([33; 3])) {
            terrain.insert_ground(Voxel { cell, material_id: 1 });
        }
        let marker = Cell([48, 0, 0]);
        terrain.insert_ground(Voxel { cell: marker, material_id: 1 });
        let mut world = test_world(terrain);
        world.submit(Edit::Sphere { center: [16; 3], radius: 16, impulse: 0.0 });
        world.submit(Edit::Cut { cell: marker.0 });
        for x in 49..67 {
            world.submit(Edit::Cut { cell: [x, 0, 0] });
        }

        let mut total_accepted = 0;
        let mut steps_with_removals = 0;
        for step in 1..=100 {
            world.step = step;
            let mut work = WorkBudget::new(6_000);
            let mut report = StepReport::default();
            world.apply_direct_edits(&mut work, &mut report);
            total_accepted += report.edits_accepted;
            steps_with_removals += usize::from(report.removed_cells != 0);
            assert_eq!(report.edit_work_units, work.used());
            assert!(work.used() <= 6_000);
            assert!(!world.state_hash().is_empty());
            assert_eq!(world.terrain.stock().cells + world.direct_removed.cells, 33_usize.pow(3) + 1);
            assert_eq!(report.edits_offered, if step == 1 { 20 } else { 0 });
            assert_eq!(total_accepted + report.edits_waiting, 20);
            if report.edits_in_progress != 0 {
                assert!(world.terrain.contains(marker), "the following cut overtook the sphere");
                assert_eq!(report.oldest_edit_wait_steps, step);
            }
            if report.edits_waiting + report.edits_in_progress == 0 {
                assert_eq!(total_accepted, 20);
                assert!(steps_with_removals >= 2);
                assert_eq!(world.direct_removed.cells, 17_078);
                assert!(!world.terrain.contains(marker));
                assert!(!world.terrain_colliders.contains_key(&marker.block()));
                return;
            }
        }
        panic!("edit queue did not drain");
    }

    #[test]
    fn low_budget_collider_preparation_leaves_terrain_and_shape_in_sync() {
        let mut terrain = Terrain::default();
        for cell in cells(Cell([0; 3]), Cell([4; 3])) {
            terrain.insert_ground(Voxel { cell, material_id: 1 });
        }
        let mut world = test_world(terrain);
        world.submit(Edit::Cut { cell: [0; 3] });
        for step in 1..=24 {
            world.step = step;
            let mut work = WorkBudget::new(62);
            let mut report = StepReport::default();
            world.apply_direct_edits(&mut work, &mut report);
            assert!(work.used() <= 62);
            let shape = world
                .terrain_colliders
                .get(&Cell([0; 3]))
                .and_then(|&handle| world.physics.colliders[handle].shape().as_voxels());
            for cell in cells(Cell([0; 3]), Cell([4; 3])) {
                let occupied = shape
                    .and_then(|voxels| voxels.voxel_state(IVector::from_array(cell.0)))
                    .is_some_and(|state| !state.is_empty());
                assert_eq!(occupied, world.terrain.contains(cell));
            }
            if step == 1 {
                assert_eq!(report.removed_cells, 0);
                assert_eq!(report.edits_in_progress, 1);
            }
            if report.edits_in_progress == 0 {
                assert_eq!(world.direct_removed.cells, 64);
                return;
            }
        }
        panic!("low-budget collider preparation did not finish");
    }

    #[test]
    fn stale_direct_edit_candidates_do_not_pay_for_uninstalled_colliders() {
        let cell = Cell([4, 0, 4]);
        let mut terrain = Terrain::default();
        terrain.insert_ground(Voxel { cell, material_id: 1 });
        let mut world = test_world(terrain);
        let mut edit = DirectEdit::new(&world, EditOffer {
            edit: Edit::Cut { cell: cell.0 },
            step: 0,
            expected_material: None,
        });
        let mut select = WorkBudget::new(1_000);
        assert!(edit.select(&world, &mut select));
        assert!(edit.select_plan_cells(&mut select));
        assert!(edit.blocks[&cell.block()].iter().copied().eq([cell]));

        assert!(world.terrain.remove(cell));
        world.rebuild_terrain_colliders(BTreeSet::from([cell.block()]));
        let terrain_revision = world.terrain_revision;
        world.active_edit = Some(edit);

        let mut commit = WorkBudget::new(1_000);
        let mut report = StepReport::default();
        assert!(!world.apply_direct_edits(&mut commit, &mut report));
        assert_eq!(world.terrain_revision, terrain_revision);
        assert_eq!(report.removed_cells, 0);
        assert_eq!(
            commit.used() - report.work_by_kind.collider_build.units,
            EDIT_COMMIT_BASE_UNITS + 2, // Candidate staging and one cell check.
        );
    }

    #[test]
    fn release_invalidation_keeps_fifo_and_seeds_surviving_cells_at_original_age() {
        let mut terrain = Terrain::default();
        let members: Vec<_> = (0..32)
            .map(|x| Voxel { cell: Cell([x, 0, 0]), material_id: 1 })
            .collect();
        for &voxel in &members {
            terrain.insert_ground(voxel);
        }
        let mut world = test_world(terrain);
        let removed = members[0].cell;
        world.terrain.remove(removed);
        for (detached_step, group) in [(3, &members[16..]), (2, &members[..16])] {
            world.queue_fixture(QueuedFragment {
                members: group.to_vec(),
                detached_step,
                distance_squared: 0,
                overload_started: false,
                geometry: None,
            });
        }
        world.next_damage.applied.removed.push(removed);
        world.start_release_invalidation();
        let mut report = StepReport::default();
        assert!(!world.advance_release_invalidation(&mut WorkBudget::new(2), &mut report));
        assert_eq!(world.release_queue_count(), 2);
        assert_eq!(world.oldest_release_step(), Some(2));
        while !world.advance_release_invalidation(&mut WorkBudget::new(1), &mut report) {}
        assert_eq!(world.release_queue_count(), 1);
        assert_eq!(world.oldest_release_step(), Some(3));
        assert_eq!(world.release_queue[0].members, members[16..]);
        assert_eq!(world.next_damage.seeds, vec![members[1].cell]);
        assert_eq!(world.next_damage.waiting_since.len(), 15);
        assert!(world.next_damage.waiting_since.values().all(|&step| step == 2));
    }
}
