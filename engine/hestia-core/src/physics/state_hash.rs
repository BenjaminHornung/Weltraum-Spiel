use super::*;
use crate::checksum::Checksum;

impl World {
    pub fn state_hash(&self) -> String {
        let mut hash = Checksum::default();
        hash.bytes(b"hestia-state-2.3d/v1\n");
        hash.value(&(&self.config, self.step, &self.limits, self.next_body_id));
        self.terrain.hash_into(|bytes| hash.bytes(bytes));
        hash.value(&self.terrain.cached_label_keys());
        hash.value(&(
            &self.initial_stock,
            &self.unspawned_stock,
            &self.direct_removed,
            &self.particle_stock,
            self.fragment_cells_total,
            self.fragment_particle_cells_total,
            self.particle_history.finish(),
        ));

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
                body.mass_kg,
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
                body.return_attempts,
                body.raster_rejected_at,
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
            &self.damage,
            &self.next_damage,
            &self.release_payment,
            &self.release_queue,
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
            hash.value(&impact.split);
            hash.value(&impact.transfer_paid);
            // Collider geometry follows from the corresponding split fragment.
            hash.value(
                &impact
                    .colliders
                    .iter()
                    .map(|fragment| fragment.as_ref().map(|body| &body.released_faces))
                    .collect::<Vec<_>>(),
            );
        }
        hash.value(&self.large_release.is_some());
        if let Some(release) = &self.large_release {
            hash.value(&release.released_faces);
            let removed: BTreeSet<_> = release.removed_cells.iter().collect();
            hash.value(&(release.next_cell, &release.bounds, &release.blocks, removed));
            hash.value(&shape_keys(&release.terrain_shapes));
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
            self.previous_awake_contact_points,
            self.previous_physics_substeps,
        ));
        hash.value(&(&self.haufen, &self.rest, &self.return_stats));
        hash.value(&self.retirement_batch.is_some());
        if let Some(batch) = &self.retirement_batch {
            let staged: BTreeSet<_> = batch.staged_cells.iter().collect();
            hash.value(&(
                batch.current,
                batch.terrain_revision,
                batch.bounds.mins.to_array(),
                batch.bounds.maxs.to_array(),
                &batch.raster,
                staged,
            ));
            for group in [
                &batch.members,
                &batch.nearby,
                &batch.rejected,
                &batch.retained_supports,
            ] {
                hash.value(&group.iter().map(sleeping_member).collect::<Vec<_>>());
            }
            hash.value(&batch.placements.len());
            for (member, placement) in &batch.placements {
                hash.value(&(sleeping_member(member), placement));
            }
            hash.value(&batch.changed_blocks.iter().collect::<Vec<_>>());
            hash.value(&shape_keys(&batch.prepared_shapes));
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

fn pose_values(pose: Pose) -> ([f32; 3], [f32; 4]) {
    (pose.translation.to_array(), pose.rotation.to_array())
}

fn sleeping_member(member: &SleepingMember) -> (u32, ([f32; 3], [f32; 4])) {
    (member.id, pose_values(member.pose))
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
        world.pending_edits[0] = Edit::Cut { cell: [3, 2, 1] };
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
            world.publish_particle(&members, Vector::ONE, velocity, &mut StepReport::default());
            assert_eq!(world.take_changes().particles.len(), 1);
        }
        assert_eq!(first.particle_stock.mass_kg, second.particle_stock.mass_kg);
        assert_ne!(first.state_hash(), second.state_hash());
    }
}
