#[cfg(feature = "dim2")]
use crate::bounding_volume::Aabb;
use crate::bounding_volume::BoundingVolume;
use crate::math::{vect_to_ivect, IVector, Pose, Real, Vector};
use crate::query::contact_manifolds::{
    contact_manifold_cuboid_cuboid, CanonicalVoxelShape, VoxelsShapeContactManifoldsWorkspace,
};
use crate::query::details::VoxelsShapeSubDetector;
use crate::query::{
    ContactManifold, ContactManifoldsWorkspace, PersistentQueryDispatcher, TypedWorkspaceData,
    WorkspaceData,
};
use crate::shape::{Cuboid, Shape, SupportMap, VoxelData, VoxelType, Voxels};
use crate::utils::hashmap::Entry;
use crate::utils::PoseOps;
use alloc::{boxed::Box, vec::Vec};

impl WorkspaceData for VoxelsShapeContactManifoldsWorkspace<4> {
    fn as_typed_workspace_data(&self) -> TypedWorkspaceData<'_> {
        TypedWorkspaceData::VoxelsVoxelsContactManifoldsWorkspace(self)
    }

    fn clone_dyn(&self) -> Box<dyn WorkspaceData> {
        Box::new(self.clone())
    }
}

/// Computes the contact manifold between a convex shape and a ball, both represented as a `Shape` trait-object.
pub fn contact_manifolds_voxels_voxels_shapes<ManifoldData, ContactData>(
    dispatcher: &dyn PersistentQueryDispatcher<ManifoldData, ContactData>,
    pos12: &Pose,
    shape1: &dyn Shape,
    shape2: &dyn Shape,
    prediction: Real,
    manifolds: &mut Vec<ContactManifold<ManifoldData, ContactData>>,
    workspace: &mut Option<ContactManifoldsWorkspace>,
) where
    ManifoldData: Default + Clone,
    ContactData: Default + Copy,
{
    if let (Some(voxels1), Some(voxels2)) = (shape1.as_voxels(), shape2.as_voxels()) {
        contact_manifolds_voxels_voxels(
            dispatcher, pos12, voxels1, voxels2, prediction, manifolds, workspace,
        );
    }
}

/// Computes the contact manifold between two voxel shapes.
pub fn contact_manifolds_voxels_voxels<'a, ManifoldData, ContactData>(
    _dispatcher: &dyn PersistentQueryDispatcher<ManifoldData, ContactData>,
    pos12: &Pose,
    voxels1: &'a Voxels,
    voxels2: &'a Voxels,
    prediction: Real,
    manifolds: &mut Vec<ContactManifold<ManifoldData, ContactData>>,
    workspace: &mut Option<ContactManifoldsWorkspace>,
) where
    ManifoldData: Default + Clone,
    ContactData: Default + Copy,
{
    VoxelsShapeContactManifoldsWorkspace::<4>::ensure_exists(workspace);
    let workspace: &mut VoxelsShapeContactManifoldsWorkspace<4> =
        workspace.as_mut().unwrap().0.downcast_mut().unwrap();
    let new_timestamp = !workspace.timestamp;
    workspace.timestamp = new_timestamp;

    let mut old_manifolds = core::mem::take(manifolds);
    manifolds.reserve(old_manifolds.len());

    let radius1 = voxels1.voxel_size() / 2.0;
    let radius2 = voxels2.voxel_size() / 2.0;

    let aabb1 = voxels1.local_aabb().loosened(prediction / 2.0);
    let aabb2 = voxels2.local_aabb().loosened(prediction / 2.0);

    let pos21 = pos12.inverse();

    if let Some((intersection_aabb1, intersection_aabb2)) =
        aabb1.aligned_intersections(pos12, &aabb2)
    {
        let domain_margin = (radius1 + radius2) * 10.0;
        let full_domain2_1 = voxels2.compute_aabb(pos12).add_half_extents(domain_margin);
        let domain2_1 = full_domain2_1
            .intersection(&aabb1.add_half_extents(domain_margin))
            .unwrap_or(full_domain2_1);
        let full_domain1_2 = voxels1.compute_aabb(&pos21).add_half_extents(domain_margin);
        let domain1_2 = full_domain1_2
            .intersection(&aabb2.add_half_extents(domain_margin))
            .unwrap_or(full_domain1_2);

        let domain1 = voxels1.domain();
        let domain2 = voxels2.domain();
        let test_half1 = radius1 + Vector::splat(1.0e-2);
        let test_half2 = radius2 + Vector::splat(1.0e-2);
        let cuboid1 = Cuboid::new(radius1);
        let cuboid2 = Cuboid::new(radius2);

        let mut detect_hit = |canon1: CanonicalVoxelShape,
                              canon2: CanonicalVoxelShape,
                              vox1: &VoxelData,
                              vox2: &VoxelData| {
            let workspace_key = [
                canon1.workspace_key[0],
                canon1.workspace_key[1],
                canon2.workspace_key[0],
                canon2.workspace_key[1],
            ];

            let (sub_detector, manifold_updated) =
                match workspace.sub_detectors.entry(workspace_key.into()) {
                    Entry::Occupied(entry) => {
                        let sub_detector = entry.into_mut();

                        if sub_detector.timestamp != new_timestamp {
                            let manifold = old_manifolds[sub_detector.manifold_id].take();
                            *sub_detector = VoxelsShapeSubDetector {
                                manifold_id: manifolds.len(),
                                timestamp: new_timestamp,
                                selected_contacts: 0,
                            };

                            manifolds.push(manifold);
                            (sub_detector, false)
                        } else {
                            (sub_detector, true)
                        }
                    }
                    Entry::Vacant(entry) => {
                        let sub_detector = VoxelsShapeSubDetector {
                            manifold_id: manifolds.len(),
                            selected_contacts: 0,
                            timestamp: new_timestamp,
                        };

                        manifolds.push(ContactManifold::with_data(
                            vox1.linear_id.flat_id() as u32,
                            vox2.linear_id.flat_id() as u32,
                            ManifoldData::default(),
                        ));

                        (entry.insert(sub_detector), false)
                    }
                };

            /*
             * Update the contact manifold if needed.
             */
            let manifold = &mut manifolds[sub_detector.manifold_id];

            if !manifold_updated {
                let (canonical_center1, canonical_pseudo_cube1) =
                    canon1.cuboid(voxels1, vox1, domain2_1);
                let (canonical_center2, canonical_pseudo_cube2) =
                    canon2.cuboid(voxels2, vox2, domain1_2);

                let canonical_pos12 = Pose::from_translation(-canonical_center1)
                    * pos12
                    * Pose::from_translation(canonical_center2);

                let prev_center1 = manifold
                    .subshape_pos1()
                    .as_ref()
                    .map(|p| p.translation)
                    .unwrap_or_default();
                let delta_center1 = canonical_center1 - prev_center1;
                let prev_center2 = manifold
                    .subshape_pos2()
                    .as_ref()
                    .map(|p| p.translation)
                    .unwrap_or_default();
                let delta_center2 = canonical_center2 - prev_center2;

                for pt in &mut manifold.points {
                    pt.local_p1 -= delta_center1;
                    pt.local_p2 -= delta_center2;
                }

                manifold.set_subshape_pos1(Some(Pose::from_translation(canonical_center1)));
                manifold.set_subshape_pos2(Some(Pose::from_translation(canonical_center2)));
                contact_manifold_cuboid_cuboid(
                    &canonical_pos12,
                    &canonical_pseudo_cube1,
                    &canonical_pseudo_cube2,
                    prediction,
                    manifold,
                );
            }

            /*
             * Filter-out points that don’t belong to this block.
             */
            let npts = manifold.points.len();
            if npts == 0 {
                return;
            }
            let all_selected = if npts < 32 {
                (1u32 << npts) - 1
            } else {
                u32::MAX
            };
            if sub_detector.selected_contacts == all_selected {
                return;
            }

            let sub_t1 = manifold
                .subshape_pos1()
                .as_ref()
                .map(|p| p.translation)
                .unwrap_or_default();
            let sub_t2 = manifold
                .subshape_pos2()
                .as_ref()
                .map(|p| p.translation)
                .unwrap_or_default();
            let penetration_dir1 = manifold.local_n1;
            let mut cached_test_dist: Option<Real> = None;

            for (i, pt) in manifold.points.iter().enumerate() {
                let bit = 1u32 << i;
                if (sub_detector.selected_contacts & bit) != 0 {
                    continue;
                }

                let p1 = (pt.local_p1 + sub_t1 - vox1.center).abs();
                if !p1.cmple(test_half1).all() {
                    continue;
                }
                let p2 = (pt.local_p2 + sub_t2 - vox2.center).abs();
                if !p2.cmple(test_half2).all() {
                    continue;
                }

                if pt.dist < 0.0 {
                    let test_dist = *cached_test_dist.get_or_insert_with(|| {
                        let sp1 = cuboid1.local_support_point(-penetration_dir1) + vox1.center;
                        let sp2 = cuboid2.support_point(
                            &(pos12 * Pose::from_translation(vox2.center)),
                            penetration_dir1,
                        );
                        (sp2 - sp1).dot(-penetration_dir1)
                    });
                    if !(test_dist < pt.dist) {
                        continue;
                    }
                }

                sub_detector.selected_contacts |= bit;
            }
        };

        #[cfg(feature = "dim3")]
        {
            let half_ext1_in_2 = pos21.absolute_transform_vector(radius1 + Vector::splat(prediction));
            let half_ext2_in_1 = pos12.absolute_transform_vector(radius2 + Vector::splat(prediction));
            let inv_vs1 = Vector::ONE / voxels1.voxel_size();
            let inv_vs2 = Vector::ONE / voxels2.voxel_size();

            let [mins1, maxs1] = voxels1.voxel_range_intersecting_local_aabb(&intersection_aabb1);
            let mut chunk_cache2 = (IVector::splat(i32::MAX), None);
            voxels1.for_each_voxel_in_range(
                mins1,
                maxs1,
                None,
                |state| matches!(state.voxel_type(), VoxelType::Vertex | VoxelType::Edge),
                |vox1| {
                    let type1 = vox1.state.voxel_type();
                    let canon1 = CanonicalVoxelShape::from_voxel_with_domain(domain1, &vox1);
                    let center2 = pos21 * vox1.center;
                    let qmin2 = vect_to_ivect(((center2 - half_ext1_in_2) * inv_vs2).floor());
                    let qmax2 = vect_to_ivect(((center2 + half_ext1_in_2) * inv_vs2).ceil());

                    voxels2.for_each_voxel_in_range(
                        qmin2,
                        qmax2,
                        Some(&mut chunk_cache2),
                        |state| match (type1, state.voxel_type()) {
                            (
                                VoxelType::Vertex,
                                VoxelType::Vertex | VoxelType::Edge | VoxelType::Face,
                            )
                            | (VoxelType::Edge, VoxelType::Vertex | VoxelType::Edge) => true,
                            _ => false,
                        },
                        |vox2| {
                            let canon2 =
                                CanonicalVoxelShape::from_voxel_with_domain(domain2, &vox2);
                            detect_hit(canon1, canon2, &vox1, &vox2);
                        },
                    );
                },
            );

            let [mins2, maxs2] = voxels2.voxel_range_intersecting_local_aabb(&intersection_aabb2);
            let mut chunk_cache1 = (IVector::splat(i32::MAX), None);
            voxels2.for_each_voxel_in_range(
                mins2,
                maxs2,
                None,
                |state| matches!(state.voxel_type(), VoxelType::Vertex | VoxelType::Edge),
                |vox2| {
                    let type2 = vox2.state.voxel_type();
                    let canon2 = CanonicalVoxelShape::from_voxel_with_domain(domain2, &vox2);
                    let center1 = pos12 * vox2.center;
                    let qmin1 = vect_to_ivect(((center1 - half_ext2_in_1) * inv_vs1).floor());
                    let qmax1 = vect_to_ivect(((center1 + half_ext2_in_1) * inv_vs1).ceil());

                    voxels1.for_each_voxel_in_range(
                        qmin1,
                        qmax1,
                        Some(&mut chunk_cache1),
                        |state| match (state.voxel_type(), type2) {
                            (
                                VoxelType::Vertex,
                                VoxelType::Vertex | VoxelType::Edge | VoxelType::Face,
                            )
                            | (VoxelType::Edge, VoxelType::Vertex | VoxelType::Edge)
                            | (VoxelType::Face, VoxelType::Vertex) => true,
                            _ => false,
                        },
                        |vox1| {
                            let canon1 =
                                CanonicalVoxelShape::from_voxel_with_domain(domain1, &vox1);
                            detect_hit(canon1, canon2, &vox1, &vox2);
                        },
                    );
                },
            );
        }

        #[cfg(feature = "dim2")]
        {
            for vox1 in voxels1.voxels_intersecting_local_aabb(&intersection_aabb1) {
                let type1 = vox1.state.voxel_type();
                if type1 != VoxelType::Vertex {
                    continue;
                }
                let canon1 = CanonicalVoxelShape::from_voxel_with_domain(domain1, &vox1);
                let centered_aabb1_2 = Aabb::from_half_extents(
                    pos21 * vox1.center,
                    pos21.absolute_transform_vector(radius1 + Vector::splat(prediction)),
                );
                for vox2 in voxels2.voxels_intersecting_local_aabb(&centered_aabb1_2) {
                    if matches!(vox2.state.voxel_type(), VoxelType::Vertex | VoxelType::Face) {
                        let canon2 = CanonicalVoxelShape::from_voxel_with_domain(domain2, &vox2);
                        detect_hit(canon1, canon2, &vox1, &vox2);
                    }
                }
            }
            for vox2 in voxels2.voxels_intersecting_local_aabb(&intersection_aabb2) {
                if vox2.state.voxel_type() != VoxelType::Vertex {
                    continue;
                }
                let canon2 = CanonicalVoxelShape::from_voxel_with_domain(domain2, &vox2);
                let centered_aabb2_1 = Aabb::from_half_extents(
                    pos12 * vox2.center,
                    pos12.absolute_transform_vector(radius2 + Vector::splat(prediction)),
                );
                for vox1 in voxels1.voxels_intersecting_local_aabb(&centered_aabb2_1) {
                    if vox1.state.voxel_type() == VoxelType::Face {
                        let canon1 = CanonicalVoxelShape::from_voxel_with_domain(domain1, &vox1);
                        detect_hit(canon1, canon2, &vox1, &vox2);
                    }
                }
            }
        }

        // Remove contacts marked as ignored.
        for sub_detector in workspace.sub_detectors.values() {
            if sub_detector.timestamp == new_timestamp {
                let manifold = &mut manifolds[sub_detector.manifold_id];
                let mut k = 0;
                manifold.points.retain(|_| {
                    let keep = (sub_detector.selected_contacts & (1 << k)) != 0;
                    k += 1;
                    keep
                });
            }
        }
    }

    // Remove detectors which no longer index a valid manifold.
    workspace
        .sub_detectors
        .retain(|_, detector| detector.timestamp == new_timestamp);
}
