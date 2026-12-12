use super::*;
use crate::checksum::Checksum;

impl World {
    pub fn state_hash(&self) -> String {
        let mut hash = Checksum::default();
        hash.bytes(b"hestia-state/rubble-1\n");
        self.rubble.hash_into(&mut hash);
        self.loose_collision.hash_into(&mut hash);
        hash.value(&self.loose_revision);
        let revisions: BTreeMap<_, _> = self.loose_block_revisions.iter().collect();
        hash.value(&revisions.into_iter().collect::<Vec<_>>());
        hash.value(&(&self.config, self.step, &self.limits, self.next_body_id));
        self.terrain.hash_into(|bytes| hash.bytes(bytes));
        self.floor_columns.hash_into(&mut hash);
        hash.value(&self.terrain.cached_label_keys());
        hash.value(&(
            &self.initial_stock,
            &self.unspawned_stock,
            &self.direct_removed,
            &self.implicit_lost,
            &self.particle_stock,
            self.fragment_cells_total,
            self.fragment_particle_cells_total,
            self.particle_history.finish(),
        ));
        hash.value(&self.escaped_scan);
        hash.value(&self.escaped_loss.as_ref().map(|job| {
            (
                job.body_id,
                job.body_index,
                job.next_cell,
                pose_values(job.pose),
                job.centers.each_ref().map(|centers| centers.0.map(|(cells, center)| (cells, center.to_array()))),
            )
        }));

        let mut bodies: Vec<_> = self.bodies.iter().collect();
        bodies.sort_unstable_by_key(|body| body.id);
        hash.value(&bodies.len());
        for body in bodies {
            let rigid = &self.physics.bodies[body.handle];
            let activation = rigid.activation();
            hash.value(&(
                body.id,
                body.handle.into_raw_parts(),
                body.origin,
                body.stock.mass_kg,
                body.size.to_array(),
            ));
            hash.value(&(
                pose_values(*rigid.position()),
                pose_values(*rigid.next_position()),
                rigid.linvel().to_array(),
                rigid.angvel().to_array(),
                rigid.user_force().to_array(),
                rigid.user_torque().to_array(),
                rigid.linear_damping(),
                rigid.angular_damping(),
                rigid.gravity_scale(),
            ));
            hash.value(&(
                activation.sleeping,
                activation.time_since_can_sleep,
                activation.time_until_sleep,
                activation.normalized_linear_threshold,
                activation.angular_threshold,
            ));
            hash.value(&(
                body.sleeping_since,
                body.quiet_rest_since,
                body.quiet_rest_anchor.map(pose_values),
                body.quiet_rest_step_delta.to_bits(),
                body.retirement_retry_after,
                body.retirement_discard_streak,
                body.return_attempts,
                body.raster_rejected_at,
                body.return_budget_blocked_at,
                pose_values(body.previous_pose),
                body.previous_center.to_array(),
                body.center_drift_per_step.to_array(),
                body.quiet_contact_steps,
                body.last_active_contact,
                body.contact_drift_mm_per_second,
                body.escaped,
            ));
            // Members are already in the Z/Y/X order used for impact lookup.
            hash.value(&body.released_faces);
            hash.value(&body.members.len());
            for voxel in &body.members {
                for coordinate in voxel.cell.0 {
                    hash.bytes(&coordinate.to_le_bytes());
                }
                hash.bytes(&[voxel.material_id]);
            }
        }
        self.hash_contacts(&mut hash);
        hash.value(&(
            &self.pending_edits,
            &self.active_edit,
            self.edits_offered,
            &self.release_invalidation,
            &self.damage,
            &self.next_damage,
            &self.release_queue,
            &self.queued_detached_ages,
            self.queued_detached_cells,
            self.queued_partition_exact,
            &self.queued_blocks,
        ));
        hash.value(&(
            &self.structure_launch,
            &self.edit_centers,
            self.first_release_pending,
            &self.release_wait,
        ));
        hash.value(&self.impulses.len());
        for impulse in &self.impulses {
            hash.value(&(impulse.center.to_array(), impulse.reach, impulse.speed));
        }
        hash.value(&(
            &self.impacts,
            &self.body_fracture,
            self.structure_yields_to_body,
        ));
        hash.value(&self.prepared_body_impact.is_some());
        if let Some(impact) = &self.prepared_body_impact {
            hash_impact_preparation(&mut hash, impact);
        }
        if let Some(transfer) = &self.body_impact_transfer {
            hash.bytes(b"impact-transfer/1\n");
            hash.value(&(
                &transfer.stock,
                transfer.queued_step,
                transfer.bodies_remaining,
                transfer.count_child_fragments,
                transfer.admission_limit,
                transfer.ordered_by_size,
                transfer.part_count,
                transfer.next_part,
                transfer.active_part,
                transfer.active_part_overloaded,
                transfer.no_slot_since,
                transfer.next_particle,
            ));
            hash.value(&(
                pose_values(transfer.motion.pose),
                transfer.motion.origin,
                transfer.motion.center.to_array(),
                transfer.motion.linear.to_array(),
                transfer.motion.angular.to_array(),
            ));
            hash_impact_preparation(&mut hash, &transfer.prepared);
        }
        if let Some(transfer) = &self.deadline_impact {
            hash.bytes(b"deadline-impact/1\n");
            hash.value(&(
                &transfer.stock,
                transfer.queued_step,
                transfer.next_cell,
                &transfer.members[transfer.next_cell..],
                pose_values(transfer.motion.pose),
                transfer.motion.origin,
                transfer.motion.center.to_array(),
                transfer.motion.linear.to_array(),
                transfer.motion.angular.to_array(),
            ));
        }
        hash.value(&self.large_release.is_some());
        if let Some(release) = &self.large_release {
            hash.value(&(
                release.packet,
                release.formation.as_ref().map(BodyFormation::hash_state),
                release.next_particle_cell,
                &release.blocks,
                &release.boundary_blocks,
                release.removed_by_block.iter().collect::<Vec<_>>(),
                &release.pending_seams,
            ));
            for shapes in [&release.terrain_shapes, &release.joined_shapes] {
                hash.value(&shapes.iter()
                    .map(|(key, shape)| (*key, shape.is_some()))
                    .collect::<Vec<_>>());
            }
            hash.value(&release.shape_work.as_ref().map(|(key, shape)| {
                (key, shape.removed_cursor, shape.collider.hash_state())
            }));
            hash.value(&release.seam_work.as_ref().map(|(key, seam)| (key, seam.hash_state())));
        }
        hash.value(&self.release_collider_previews.len());
        for (key, preview) in &self.release_collider_previews {
            hash.value(&(
                key,
                preview.revision,
                &preview.removed,
                preview.shape.is_some(),
            ));
        }
        let revisions: BTreeMap<_, _> = self.terrain_block_revisions.iter().collect();
        hash.value(&revisions.into_iter().collect::<Vec<_>>());
        hash.value(&(
            self.terrain_revision,
            self.body_revision,
            self.previous_awake_contact_points,
            self.previous_physics_substeps,
        ));
        hash.value(&(&self.haufen, &self.rest, &self.return_stats));
        hash.value(&self.retirement_batch.is_some());
        if let Some(batch) = &self.retirement_batch {
            let staged: BTreeSet<_> = batch.staged_cells.iter().collect();
            let staged_handles: BTreeSet<_> = batch.staged_handles.iter()
                .map(|(handle, &ordinal)| (handle.into_raw_parts(), ordinal))
                .collect();
            let rubble_reservations: BTreeSet<_> = batch.rubble_reservations.cells().collect();
            hash.value(&(
                batch.current,
                batch.started_step,
                batch.work_units,
                batch.bounds.mins.to_array(),
                batch.bounds.maxs.to_array(),
                &batch.raster,
                &batch.dependencies,
                &batch.raster_dependencies,
                &batch.revision_changes,
                &batch.revision_cursor,
                rubble_reservations,
                staged,
                staged_handles,
            ));
            hash.value(&sleeping_member(&batch.seed));
            hash.value(&batch.prefixes.as_ref().map(|prefixes| {
                (prefixes.next_len, prefixes.members.iter().map(sleeping_member).collect::<Vec<_>>())
            }));
            hash.value(&batch.staging.is_some());
            if let Some(staging) = &batch.staging {
                hash.value(&(
                    &staging.placement,
                    staging.next_cell,
                    staging.next_face,
                    staging.next_remnant,
                    staging.terrain_stock,
                    &staging.deposits,
                ));
                staging.rubble.hash_into(&mut hash);
            }
            batch.pages.terrain.hash(&mut hash);
            let connectivity: BTreeSet<_> = batch.pages.connectivity.iter().collect();
            hash.value(&(&batch.pages.dirty, connectivity, &batch.pages.returned, &batch.pages.adjacent));
            for group in [
                &batch.members,
                &batch.nearby,
                &batch.rejected,
                &batch.retained_supports,
            ] {
                hash.value(&group.iter().map(sleeping_member).collect::<Vec<_>>());
            }
            hash.value(&batch.placements.len());
            for placement in &batch.placements {
                hash.value(&(
                    sleeping_member(&placement.member),
                    placement.terrain_stock,
                    &placement.deposits,
                ));
                placement.rubble.hash_into(&mut hash);
            }
            let plan = &batch.deposit_plan;
            hash.value(&(plan.body, &plan.reserved, plan.search.is_some()));
            if let Some(search) = &plan.search {
                search.hash_into(&mut hash);
            }
            hash.value(&batch.changed_blocks.iter().collect::<Vec<_>>());
            hash.value(&batch.unjoined_shapes.iter().map(|(key, shape)| (*key, shape.is_some())).collect::<Vec<_>>());
            hash.value(&batch.pending_seams);
            hash.value(&shape_keys(&batch.prepared_shapes));
            hash.value(&batch.shape_work.as_ref().map(collider_work::ColliderShapeWork::hash_state));
            hash.value(&batch.seam_work.as_ref().map(collider_work::ColliderSeamWork::hash_state));
            hash.value(&batch.collider_sources.iter().collect::<Vec<_>>());
            let scan = &batch.contact_scan;
            let supports: BTreeSet<_> = scan.supports_to_keep.iter()
                .map(|handle| handle.into_raw_parts())
                .collect();
            hash.value(&(
                scan.next_nearby,
                scan.support_chain.iter().map(|handle| handle.into_raw_parts()).collect::<Vec<_>>(),
                scan.wakes.iter().map(|handle| handle.into_raw_parts()).collect::<Vec<_>>(),
                supports,
            ));
            hash.value(&batch.wakes.as_ref().map(|wakes| {
                wakes
                    .iter()
                    .map(|handle| handle.into_raw_parts())
                    .collect::<Vec<_>>()
            }));
        }
        hash.value(&(
            &self.dirty_blocks,
            &self.new_bodies,
            &self.removed_ids,
            &self.particles,
        ));
        let published: BTreeMap<_, _> = self.published_block_bits.iter().collect();
        hash.value(&published.len());
        for (key, bits) in published {
            hash.value(key);
            hash.bytes(bits);
        }
        let materials: BTreeMap<_, _> = self.published_block_materials.iter().collect();
        hash.value(&materials.into_iter().collect::<Vec<_>>());
        hash.finish()
    }

    fn hash_contacts(&self, hash: &mut Checksum) {
        let mut pairs: Vec<_> = self.physics.contact_pairs().collect();
        pairs.sort_unstable_by_key(|pair| {
            (
                pair.collider1.into_raw_parts(),
                pair.collider2.into_raw_parts(),
            )
        });
        hash.value(&pairs.len());
        for pair in pairs {
            hash.value(&(
                pair.collider1.into_raw_parts(),
                pair.collider2.into_raw_parts(),
                pair.manifolds().len(),
            ));
            for manifold in pair.manifolds() {
                hash.value(&(
                    manifold.subshape1,
                    manifold.subshape2,
                    manifold.local_n1.to_array(),
                    manifold.local_n2.to_array(),
                    manifold.data.normal.to_array(),
                    manifold.points.len(),
                ));
                for point in &manifold.points {
                    let data = &point.data;
                    hash.value(&(
                        point.fid1.0,
                        point.fid2.0,
                        point.local_p1.to_array(),
                        point.local_p2.to_array(),
                        point.dist,
                        data.impulse,
                        data.tangent_impulse.as_slice(),
                        data.warmstart_impulse,
                        data.warmstart_tangent_impulse.as_slice(),
                        data.warmstart_twist_impulse,
                        data.warmstart_tangent_world.to_array(),
                        data.solver_dp1.to_array(),
                        data.solver_dp2.to_array(),
                    ));
                }
                hash.value(&manifold.data.solver_contacts.len());
                for contact in &manifold.data.solver_contacts {
                    hash.value(&(
                        contact.contact_id,
                        contact.anchor1.to_array(),
                        contact.anchor2.to_array(),
                        contact.dist,
                        contact.tangent_velocity.to_array(),
                    ));
                }
            }
        }
    }
}

fn hash_impact_preparation(hash: &mut Checksum, impact: &PreparedImpact) {
    hash.value(&impact.split);
    hash.value(&(
        &impact.priorities,
        impact.body_count,
        impact.particle_count,
        impact.next_particle,
        impact.processed_cells,
        &impact.particles,
        impact.formation.as_ref().map(BodyFormation::hash_state),
    ));
    for part in &impact.parts {
        hash.value(&part.particles);
        hash.value(&part.body.as_ref().map(|(body, _, _)| &body.released_faces));
    }
    if let Some(geometry) = &impact.geometry {
        hash.bytes(b"impact-prepared-mass/1\n");
        hash.value(geometry);
    }
}

fn pose_values(pose: Pose) -> ([f32; 3], [f32; 4]) {
    (pose.translation.to_array(), pose.rotation.to_array())
}

fn sleeping_member(member: &SleepingMember) -> (u32, ([f32; 3], [f32; 4]), bool) {
    (member.id, pose_values(member.pose), member.sleeping)
}

fn shape_keys(shapes: &[(Cell, Option<SharedShape>)]) -> Vec<(Cell, bool)> {
    shapes
        .iter()
        .map(|(key, shape)| (*key, shape.is_some()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hall() -> World {
        World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        })
    }

    #[test]
    fn replay_hash_distinguishes_velocity_and_future_work_at_the_same_pose() {
        let mut world = hall();
        let cells = vec![Voxel {
            cell: Cell([1, 40, 1]),
            material_id: 1,
        }];
        let handle = world.insert_fragment(
            PreparedFragment::new(&cells),
            cells,
            Pose::IDENTITY,
            Vector::ZERO,
        );
        let baseline = world.state_hash();
        world.physics.bodies[handle].set_linvel(Vector::X, false);
        assert_ne!(world.state_hash(), baseline, "linear velocity");
        world.physics.bodies[handle].set_linvel(Vector::ZERO, false);
        world.physics.bodies[handle].set_angvel(Vector::Y, false);
        assert_ne!(world.state_hash(), baseline, "angular velocity");
        world.physics.bodies[handle].set_angvel(Vector::ZERO, false);
        assert_eq!(world.state_hash(), baseline);
        assert!(world.configure_work(WorkLimits {
            active_limit: 1,
            ..world.work_limits()
        }));
        assert_ne!(world.state_hash(), baseline, "active limit");

        world.submit(Edit::Cut { cell: [1, 2, 3] });
        let queued = world.state_hash();
        world.pending_edits[0].edit = Edit::Cut { cell: [3, 2, 1] };
        assert_ne!(
            world.state_hash(),
            queued,
            "different pending inputs with identical lengths"
        );
        world.damage.waiting_since.insert(Cell([1, 2, 3]), 7);
        let waiting = world.state_hash();
        world.damage.waiting_since.insert(Cell([1, 2, 3]), 8);
        assert_ne!(
            world.state_hash(),
            waiting,
            "different wait at the same cell"
        );
    }

    #[test]
    fn replay_hash_retains_particle_trajectories_after_delivery() {
        let mut first = hall();
        let mut second = hall();
        assert_eq!(
            first.state_hash(),
            second.state_hash(),
            "identical fresh worlds"
        );
        let members = [Voxel {
            cell: Cell([1, 2, 3]),
            material_id: 1,
        }];
        for (world, velocity) in [(&mut first, Vector::X), (&mut second, Vector::Y)] {
            world.publish_particle(
                &members,
                WORLD_ORIGIN,
                Pose::IDENTITY,
                |_| velocity,
                &mut StepReport::default(),
            );
            assert_eq!(world.take_changes().particles.len(), 1);
        }
        assert_eq!(first.particle_stock.mass_kg, second.particle_stock.mass_kg);
        assert_ne!(first.state_hash(), second.state_hash());
    }

    #[test]
    fn replay_hash_serializes_pending_retirement_revision_keys_deterministically() {
        let members = vec![Voxel { cell: Cell([8, 1, 8]), material_id: crate::material::STONE }];
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(Cell([8, 1, 8]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.step();
        world.physics.bodies[handle].sleep();
        world.bodies[0].sleeping_since = Some(0);
        world.step = RETURN_AFTER_STEPS;

        let mut batch = world.begin_retirement(6_000).expect("eligible sleeping body");
        let read = Cell([80, 80, 80]);
        batch.dependencies.read_terrain_cell_at(read, false, world.terrain_block_revision(read));
        world.terrain.insert(Voxel { cell: read, material_id: crate::material::STONE });
        world.terrain_revision += 1;
        world.terrain_block_revisions.insert(read.block(), world.terrain_revision);
        batch.record_revision_change(retirement::ReadKind::Terrain, read.block(), world.terrain_revision);
        let mut work = WorkBudget::new(1);
        assert_eq!(
            world.retirement_dependencies_valid_slice(&mut batch, &mut work),
            retirement::DependencyValidation::Pending,
        );
        world.retirement_batch = Some(batch);

        let first = world.state_hash();
        assert_eq!(world.state_hash(), first);
    }

    #[test]
    fn replay_hash_serializes_staged_handle_ordinals_as_stable_pairs() {
        let members = vec![Voxel { cell: Cell([8, 1, 8]), material_id: crate::material::STONE }];
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(Cell([8, 1, 8]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.step();
        world.physics.bodies[handle].sleep();
        world.bodies[0].sleeping_since = Some(0);
        world.step = RETURN_AFTER_STEPS;

        let mut batch = world.begin_retirement(6_000).expect("eligible sleeping body");
        batch.staged_handles.insert(handle, 0);
        world.retirement_batch = Some(batch);

        let ordinal_zero = world.state_hash();
        assert_eq!(world.state_hash(), ordinal_zero, "same staged handle and ordinal hash deterministically");
        world.retirement_batch.as_mut().unwrap().staged_handles.insert(handle, 1);
        let ordinal_one = world.state_hash();
        assert_ne!(ordinal_one, ordinal_zero, "the ordinal changes future readset validation");
        assert_eq!(world.state_hash(), ordinal_one, "the changed ordinal also hashes deterministically");
    }
}
