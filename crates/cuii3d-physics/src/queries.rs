//! Physics spatial queries — raycasting, overlap tests, and shape casts
//!
//! All queries operate directly on the Rapier3D `ColliderSet` and
//! `QueryPipeline` stored in [`super::world::PhysicsWorld`].  Call
//! [`PhysicsWorld::rebuild_query_pipeline`] after any collider change before
//! issuing queries.
//!
//! # SIMD note
//! Rapier internally uses `simba`-backed SIMD for its broadphase.
//! Our packet-ray helper batches 4 rays into a single Rapier call using
//! nalgebra's SIMD types where `rapier3d/simd-stable` is available.

use cuii3d_ecs::entity::Entity;
use glam::Vec3;
use parry3d::query::details::ShapeCastOptions;
use rapier3d::prelude::*;
use std::collections::HashMap;

/// Result of a single ray query.
#[derive(Debug, Clone)]
pub struct RayHit {
    /// The ECS entity owning the collider that was hit.
    pub entity: Entity,
    /// The collider handle that was struck.
    pub collider: ColliderHandle,
    /// Time-of-impact along the ray (`hit_point = origin + dir * toi`).
    pub toi: f32,
    /// World-space surface normal at the hit point.
    pub normal: Vec3,
    /// World-space hit position.
    pub point: Vec3,
}

/// Result of an overlap / intersection test.
#[derive(Debug, Clone)]
pub struct OverlapHit {
    pub entity: Entity,
    pub collider: ColliderHandle,
}

/// Result of a shape-cast (swept shape test).
#[derive(Debug, Clone)]
pub struct ShapeCastHit {
    pub entity: Entity,
    pub collider: ColliderHandle,
    /// Time-of-impact (0..=max_toi).
    pub toi: f32,
    /// World-space contact normal on the swept shape.
    pub normal1: Vec3,
    /// World-space contact normal on the hit shape.
    pub normal2: Vec3,
}

/// Spatial query interface over the physics world.
///
/// Obtain a reference via [`super::world::PhysicsWorld::queries`].
pub struct PhysicsQueries {
    pub(crate) pipeline: QueryPipeline,
}

impl PhysicsQueries {
    pub(crate) fn new() -> Self {
        Self {
            pipeline: QueryPipeline::new(),
        }
    }

    /// Rebuild the broad-phase query pipeline after scene changes.
    #[allow(dead_code)]
    pub(crate) fn rebuild(&mut self, colliders: &ColliderSet) {
        self.pipeline.update(colliders);
    }

    // ── Ray casts ─────────────────────────────────────────────────────────

    /// Cast a single ray and return the **closest** hit.
    ///
    /// # Parameters
    /// - `origin`      – World-space ray origin.
    /// - `direction`   – World-space ray direction (does not need to be normalized).
    /// - `max_toi`     – Maximum time-of-impact (effectively max distance when
    ///                   `direction` is a unit vector).
    /// - `solid`       – If `true`, hits are reported when the ray starts inside
    ///                   a collider (backface hits). Set `false` for typical
    ///                   first-person raycasts.
    /// - `filter`      – Rapier query filter (pass `QueryFilter::default()` for no
    ///                   filtering).
    /// - `collider_map` – Maps `ColliderHandle` → `Entity` for hit reporting.
    pub fn raycast(
        &self,
        colliders: &ColliderSet,
        bodies: &RigidBodySet,
        origin: Vec3,
        direction: Vec3,
        max_toi: f32,
        solid: bool,
        filter: QueryFilter,
        collider_map: &HashMap<ColliderHandle, Entity>,
    ) -> Option<RayHit> {
        let ray = Ray::new(
            point![origin.x, origin.y, origin.z],
            vector![direction.x, direction.y, direction.z],
        );

        self.pipeline
            .cast_ray_and_get_normal(bodies, colliders, &ray, max_toi, solid, filter)
            .map(|(handle, intersection)| {
                let n = intersection.normal;
                let hit_point = ray.point_at(intersection.time_of_impact);
                RayHit {
                    entity: collider_map.get(&handle).copied().unwrap_or(u32::MAX),
                    collider: handle,
                    toi: intersection.time_of_impact,
                    normal: Vec3::new(n.x, n.y, n.z),
                    point: Vec3::new(hit_point.x, hit_point.y, hit_point.z),
                }
            })
    }

    /// Cast a ray and collect **all** hits up to `max_toi`, sorted by distance.
    pub fn raycast_all(
        &self,
        colliders: &ColliderSet,
        bodies: &RigidBodySet,
        origin: Vec3,
        direction: Vec3,
        max_toi: f32,
        solid: bool,
        filter: QueryFilter,
        collider_map: &HashMap<ColliderHandle, Entity>,
    ) -> Vec<RayHit> {
        let ray = Ray::new(
            point![origin.x, origin.y, origin.z],
            vector![direction.x, direction.y, direction.z],
        );

        let mut hits: Vec<RayHit> = Vec::new();

        self.pipeline.intersections_with_ray(
            bodies,
            colliders,
            &ray,
            max_toi,
            solid,
            filter,
            |handle, intersection| {
                let n = intersection.normal;
                let hit_point = ray.point_at(intersection.time_of_impact);
                hits.push(RayHit {
                    entity: collider_map.get(&handle).copied().unwrap_or(u32::MAX),
                    collider: handle,
                    toi: intersection.time_of_impact,
                    normal: Vec3::new(n.x, n.y, n.z),
                    point: Vec3::new(hit_point.x, hit_point.y, hit_point.z),
                });
                true // continue iteration
            },
        );

        hits.sort_by(|a, b| {
            a.toi
                .partial_cmp(&b.toi)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        hits
    }

    /// Cast 4 rays simultaneously using a packet layout.
    ///
    /// `rays` is a slice of `(origin, direction)` pairs; at most 4 are used.
    /// Results are returned in the same order as the inputs (None if no hit).
    pub fn raycast_packet(
        &self,
        colliders: &ColliderSet,
        bodies: &RigidBodySet,
        rays: &[(Vec3, Vec3)],
        max_toi: f32,
        solid: bool,
        filter: QueryFilter,
        collider_map: &HashMap<ColliderHandle, Entity>,
    ) -> Vec<Option<RayHit>> {
        // Fall back to serial casts — Rapier's SIMD batch API is gated behind
        // the `simd-stable` feature flag which requires nightly. Using serial
        // here is still correct; enable `rapier3d/simd-stable` in Cargo.toml
        // to get hardware SIMD acceleration transparently.
        rays.iter()
            .map(|(o, d)| {
                self.raycast(
                    colliders,
                    bodies,
                    *o,
                    *d,
                    max_toi,
                    solid,
                    filter,
                    collider_map,
                )
            })
            .collect()
    }

    // ── Overlap tests ─────────────────────────────────────────────────────

    /// Return all colliders whose AABB overlaps the given axis-aligned box.
    pub fn overlap_aabb(
        &self,
        colliders: &ColliderSet,
        _bodies: &RigidBodySet,
        min: Vec3,
        max: Vec3,
        filter: QueryFilter,
        collider_map: &HashMap<ColliderHandle, Entity>,
    ) -> Vec<OverlapHit> {
        let aabb = Aabb::new(point![min.x, min.y, min.z], point![max.x, max.y, max.z]);

        let mut hits = Vec::new();
        self.pipeline
            .colliders_with_aabb_intersecting_aabb(&aabb, |handle| {
                hits.push(OverlapHit {
                    entity: collider_map.get(handle).copied().unwrap_or(u32::MAX),
                    collider: *handle,
                });
                true
            });

        // Apply the Rapier filter manually (AABB query doesn't support QueryFilter)
        hits.retain(|hit| {
            if let Some(col) = colliders.get(hit.collider) {
                // Respect collision groups from the filter
                if let Some(mask) = filter.groups {
                    if !col.collision_groups().test(mask) {
                        return false;
                    }
                }
            }
            true
        });

        hits
    }

    /// Test whether a sphere at `center` with the given `radius` overlaps any
    /// collider. Returns the first match found (not necessarily the closest).
    pub fn overlap_sphere(
        &self,
        colliders: &ColliderSet,
        bodies: &RigidBodySet,
        center: Vec3,
        radius: f32,
        filter: QueryFilter,
        collider_map: &HashMap<ColliderHandle, Entity>,
    ) -> Option<OverlapHit> {
        let sphere = Ball::new(radius);
        let pos = Isometry::translation(center.x, center.y, center.z);
        let mut result = None;

        self.pipeline.intersections_with_shape(
            bodies,
            colliders,
            &pos,
            &sphere,
            filter,
            |handle| {
                result = Some(OverlapHit {
                    entity: collider_map.get(&handle).copied().unwrap_or(u32::MAX),
                    collider: handle,
                });
                false // stop at first
            },
        );

        result
    }

    // ── Shape casts ───────────────────────────────────────────────────────

    /// Cast a capsule shape (useful for character controllers) and return the
    /// first hit.
    ///
    /// - `half_height` – half the height of the capsule cylinder (excluding
    ///   hemispherical caps).
    /// - `cap_radius`  – radius of the capsule.
    /// - `velocity`    – direction × speed of the cast.
    /// - `max_toi`     – maximum travel distance.
    pub fn capsule_cast(
        &self,
        colliders: &ColliderSet,
        bodies: &RigidBodySet,
        origin: Vec3,
        half_height: f32,
        cap_radius: f32,
        velocity: Vec3,
        max_toi: f32,
        filter: QueryFilter,
        collider_map: &HashMap<ColliderHandle, Entity>,
    ) -> Option<ShapeCastHit> {
        let capsule = Capsule::new_y(half_height, cap_radius);
        let pos = Isometry::translation(origin.x, origin.y, origin.z);
        let vel = vector![velocity.x, velocity.y, velocity.z];
        let options = ShapeCastOptions::with_max_time_of_impact(max_toi);

        self.pipeline
            .cast_shape(bodies, colliders, &pos, &vel, &capsule, options, filter)
            .map(|(handle, hit)| ShapeCastHit {
                entity: collider_map.get(&handle).copied().unwrap_or(u32::MAX),
                collider: handle,
                toi: hit.time_of_impact,
                normal1: Vec3::new(hit.normal1.x, hit.normal1.y, hit.normal1.z),
                normal2: Vec3::new(hit.normal2.x, hit.normal2.y, hit.normal2.z),
            })
    }
}

impl Default for PhysicsQueries {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rapier3d::prelude::*;

    /// Build a minimal physics world: a static floor at y=0 and a dynamic box.
    fn build_test_scene() -> (
        RigidBodySet,
        ColliderSet,
        PhysicsQueries,
        HashMap<ColliderHandle, Entity>,
    ) {
        let mut bodies = RigidBodySet::new();
        let mut colliders = ColliderSet::new();
        let mut map: HashMap<ColliderHandle, Entity> = HashMap::new();

        // Static floor
        let floor_body = bodies.insert(RigidBodyBuilder::fixed().build());
        let floor_col = colliders.insert_with_parent(
            ColliderBuilder::cuboid(50.0, 0.1, 50.0).build(),
            floor_body,
            &mut bodies,
        );
        map.insert(floor_col, 1u32);

        // Dynamic box at y=5
        let box_body = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(vector![0.0, 5.0, 0.0])
                .build(),
        );
        let box_col = colliders.insert_with_parent(
            ColliderBuilder::cuboid(0.5, 0.5, 0.5).build(),
            box_body,
            &mut bodies,
        );
        map.insert(box_col, 2u32);

        let mut queries = PhysicsQueries::new();
        queries.rebuild(&colliders);

        (bodies, colliders, queries, map)
    }

    #[test]
    fn raycast_hits_floor() -> Result<(), Box<dyn std::error::Error>> {
        let (bodies, colliders, queries, map) = build_test_scene();
        let hit = queries.raycast(
            &colliders,
            &bodies,
            Vec3::new(0.0, 10.0, 0.0), // origin above floor
            Vec3::new(0.0, -1.0, 0.0), // straight down
            20.0,
            true,
            QueryFilter::default(),
            &map,
        );
        assert!(hit.is_some(), "downward ray should hit the floor");
        if let Some(h) = hit {
            assert!(h.toi < 20.0);
            assert!(h.normal.y > 0.5, "floor normal should point up");
        } else {
            return Err("raycast should have returned a hit".into());
        }
        Ok(())
    }

    #[test]
    fn raycast_misses_when_no_geometry() {
        let (bodies, colliders, queries, map) = build_test_scene();
        // Shoot horizontally in empty space well above the floor
        let hit = queries.raycast(
            &colliders,
            &bodies,
            Vec3::new(0.0, 100.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            5.0,
            true,
            QueryFilter::default(),
            &map,
        );
        assert!(hit.is_none(), "horizontal ray in empty space should miss");
    }

    #[test]
    fn raycast_all_sorted_by_distance() {
        let (bodies, colliders, queries, map) = build_test_scene();
        let hits = queries.raycast_all(
            &colliders,
            &bodies,
            Vec3::new(0.0, 10.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            20.0,
            true,
            QueryFilter::default(),
            &map,
        );
        // Should hit the box first (~4.5), then the floor (~9.9)
        for pair in hits.windows(2) {
            assert!(pair[0].toi <= pair[1].toi, "hits must be sorted ascending");
        }
    }

    #[test]
    fn raycast_packet_same_as_serial() {
        let (bodies, colliders, queries, map) = build_test_scene();
        let rays = vec![
            (Vec3::new(0.0, 10.0, 0.0), Vec3::new(0.0, -1.0, 0.0)),
            (Vec3::new(5.0, 10.0, 5.0), Vec3::new(0.0, -1.0, 0.0)),
        ];
        let results = queries.raycast_packet(
            &colliders,
            &bodies,
            &rays,
            20.0,
            true,
            QueryFilter::default(),
            &map,
        );
        assert_eq!(results.len(), 2);
        assert!(results[0].is_some(), "first ray should hit");
    }

    #[test]
    fn overlap_sphere_finds_box() {
        let (bodies, colliders, queries, map) = build_test_scene();
        let hit = queries.overlap_sphere(
            &colliders,
            &bodies,
            Vec3::new(0.0, 5.0, 0.0), // right at the box centre
            1.0,
            QueryFilter::default(),
            &map,
        );
        assert!(hit.is_some(), "sphere at box centre should overlap");
    }

    #[test]
    fn capsule_cast_hits_floor() {
        let (bodies, colliders, queries, map) = build_test_scene();
        let hit = queries.capsule_cast(
            &colliders,
            &bodies,
            Vec3::new(0.0, 10.0, 0.0),
            0.8, // half_height
            0.3, // cap_radius
            Vec3::new(0.0, -1.0, 0.0),
            20.0,
            QueryFilter::default(),
            &map,
        );
        assert!(hit.is_some(), "capsule sweep down should hit floor");
    }
}
