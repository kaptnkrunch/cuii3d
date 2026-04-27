//! Fast Octree Neighborhood Search (TreeNSearch) implementation.
//!
//! This module provides a high-performance spatial acceleration structure for
//! neighborhood queries, utilizing Z-curve (Morton) sorting for cache efficiency
//! and AVX2 SIMD for distance calculations.
//!
//! // Rust guideline compliant 2026-02-21

use glam::Vec3;
use std::arch::x86_64::*;
use crate::geometry::aabb::Aabb;

/// A node in the TreeNSearch Octree.
#[derive(Debug, Clone)]
struct OctreeNode {
    bounds: Aabb,
    children: Option<[u32; 8]>,
    point_range: std::ops::Range<usize>,
}

/// Fast Octree Neighborhood Search structure.
///
/// Provides efficient radius-based neighborhood queries for a set of 3D points.
#[derive(Debug)]
pub struct TreeNSearch {
    pub points: Vec<Vec3>,
    nodes: Vec<OctreeNode>,
    _bounds: Aabb,
    root_idx: u32,
}

impl TreeNSearch {
    /// Creates a new TreeNSearch structure from a set of points.
    ///
    /// # Panics
    ///
    /// Panics if the input points list is empty.
    pub fn new(points: Vec<Vec3>) -> Self {
        if points.is_empty() {
            panic!("TreeNSearch requires at least one point");
        }

        let mut bounds = Aabb::empty();
        for &p in &points {
            bounds.expand(p);
        }

        // Ensure bounds are not degenerate
        let mut size = bounds.max - bounds.min;
        let min_size = 1e-6;
        size.x = size.x.max(min_size);
        size.y = size.y.max(min_size);
        size.z = size.z.max(min_size);
        bounds.max = bounds.min + size;

        // 1. Initial Z-curve sorting to bring points closer in memory
        let mut indexed_points: Vec<(u64, Vec3)> = points
            .iter()
            .map(|&p| (Self::compute_morton(p, &bounds), p))
            .collect();
        indexed_points.sort_unstable_by_key(|(code, _)| *code);
        let mut sorted_points: Vec<Vec3> = indexed_points.into_iter().map(|(_, p)| p).collect();

        // 2. Build Octree and further partition points for cache efficiency
        let mut nodes = Vec::new();
        let len = sorted_points.len();
        let root_idx = Self::build_recursive(&mut sorted_points, &mut nodes, bounds, 0..len);

        Self {
            points: sorted_points,
            nodes,
            _bounds: bounds,
            root_idx,
        }
    }

    /// Computes a 64-bit Morton code for a point relative to the scene bounds.
    fn compute_morton(p: Vec3, bounds: &Aabb) -> u64 {
        let size = bounds.max - bounds.min;
        let normalized = (p - bounds.min) / size;

        let x = (normalized.x.clamp(0.0, 1.0) * 2097151.0) as u64;
        let y = (normalized.y.clamp(0.0, 1.0) * 2097151.0) as u64;
        let z = (normalized.z.clamp(0.0, 1.0) * 2097151.0) as u64;

        Self::interleave(x) | (Self::interleave(y) << 1) | (Self::interleave(z) << 2)
    }

    fn interleave(mut x: u64) -> u64 {
        x = (x | (x << 32)) & 0x00000000FFFFFFFF;
        x = (x | (x << 16)) & 0x0000FFFF0000FFFF;
        x = (x | (x << 8)) & 0x00FF00FF00FF00FF;
        x = (x | (x << 4)) & 0x0F0F0F0F0F0F0F0F;
        x = (x | (x << 2)) & 0x3333333333333333;
        x = (x | (x << 1)) & 0x5555555555555555;
        x
    }

    fn build_recursive(
        points: &mut [Vec3],
        nodes: &mut Vec<OctreeNode>,
        bounds: Aabb,
        range: std::ops::Range<usize>,
    ) -> u32 {
        let node_idx = nodes.len() as u32;

        nodes.push(OctreeNode {
            bounds,
            children: None,
            point_range: range.clone(),
        });

        if range.end - range.start <= 16 {
            return node_idx;
        }

        let mid = (bounds.min + bounds.max) * 0.5;
        let mut children = [u32::MAX; 8];

        let mut bucket_counts = [0usize; 8];
        for p in &points[range.clone()] {
            let octant = (if p.x >= mid.x { 1 } else { 0 })
                | (if p.y >= mid.y { 2 } else { 0 })
                | (if p.z >= mid.z { 4 } else { 0 });
            bucket_counts[octant] += 1;
        }

        let mut offsets = [0usize; 8];
        for i in 1..8 {
            offsets[i] = offsets[i - 1] + bucket_counts[i - 1];
        }

        let mut temp_points = vec![Vec3::ZERO; range.end - range.start];
        for p in &points[range.clone()] {
            let octant = (if p.x >= mid.x { 1 } else { 0 })
                | (if p.y >= mid.y { 2 } else { 0 })
                | (if p.z >= mid.z { 4 } else { 0 });
            temp_points[offsets[octant]] = *p;
            offsets[octant] += 1;
        }

        points[range.start..range.end].copy_from_slice(&temp_points);

        let mut current_offset = range.start;
        for i in 0..8 {
            let count = bucket_counts[i];
            if count == 0 {
                continue;
            }

            let child_min = Vec3::new(
                if (i & 1) != 0 { mid.x } else { bounds.min.x },
                if (i & 2) != 0 { mid.y } else { bounds.min.y },
                if (i & 4) != 0 { mid.z } else { bounds.min.z },
            );
            let child_max = Vec3::new(
                if (i & 1) != 0 { bounds.max.x } else { mid.x },
                if (i & 2) != 0 { bounds.max.y } else { mid.y },
                if (i & 4) != 0 { bounds.max.z } else { mid.z },
            );

            children[i] = Self::build_recursive(
                points,
                nodes,
                Aabb {
                    min: child_min,
                    max: child_max,
                },
                current_offset..current_offset + count,
            );
            current_offset += count;
        }

        nodes[node_idx as usize].children = Some(children);
        node_idx
    }

    /// Queries all points within the given radius.
    pub fn query_radius(&self, center: Vec3, radius: f32) -> Vec<usize> {
        let mut results = Vec::new();
        self.query_recursive(self.root_idx, center, radius, &mut results);
        results
    }

    fn query_recursive(&self, node_idx: u32, center: Vec3, radius: f32, results: &mut Vec<usize>) {
        let node = &self.nodes[node_idx as usize];

        if !node.bounds.overlaps_sphere(center, radius) {
            return;
        }

        if let Some(children) = node.children {
            for &child_idx in &children {
                if child_idx != u32::MAX {
                    self.query_recursive(child_idx, center, radius, results);
                }
            }
        } else {
            let range = &node.point_range;
            let points = &self.points[range.start..range.end];

            let mut i = 0;
            while i + 8 <= points.len() {
                let mask = unsafe { self.simd_distance_check(&points[i..i + 8], center, radius) };

                for bit in 0..8 {
                    if (mask & (1 << bit)) != 0 {
                        results.push(range.start + i + bit);
                    }
                }
                i += 8;
            }

            for (j, p) in points.iter().enumerate().skip(i) {
                if (p - center).length_squared() <= radius * radius {
                    results.push(range.start + j);
                }
            }
        }
    }

    #[target_feature(enable = "avx2")]
    unsafe fn simd_distance_check(&self, points: &[Vec3], center: Vec3, radius: f32) -> u8 {
        let cx = _mm256_set1_ps(center.x);
        let cy = _mm256_set1_ps(center.y);
        let cz = _mm256_set1_ps(center.z);
        let r2 = _mm256_set1_ps(radius * radius);

        let mut px = [0.0f32; 8];
        let mut py = [0.0f32; 8];
        let mut pz = [0.0f32; 8];

        for i in 0..8 {
            px[i] = points[i].x;
            py[i] = points[i].y;
            pz[i] = points[i].z;
        }

        let vx = _mm256_loadu_ps(px.as_ptr());
        let vy = _mm256_loadu_ps(py.as_ptr());
        let vz = _mm256_loadu_ps(pz.as_ptr());

        let dx = _mm256_sub_ps(vx, cx);
        let dy = _mm256_sub_ps(vy, cy);
        let dz = _mm256_sub_ps(vz, cz);

        let d2 = _mm256_add_ps(
            _mm256_add_ps(_mm256_mul_ps(dx, dx), _mm256_mul_ps(dy, dy)),
            _mm256_mul_ps(dz, dz),
        );

        let mask = _mm256_cmp_ps(d2, r2, _CMP_LE_OQ);
        _mm256_movemask_ps(mask) as u8
    }
}

/*
#[cfg(test)]
mod tests {
    use super::*;
    use crate::bvh::{Aabb as CoreAabb, Bvh, BvhBuilder, BvhPrimitive};
    use std::time::Instant;

    struct PointPrim(Vec3);
    impl BvhPrimitive for PointPrim {
        fn aabb(&self) -> CoreAabb {
            CoreAabb::from_point(self.0)
        }
        fn centroid(&self) -> Vec3 {
            self.0
        }
    }

    #[test]
    fn test_tns_performance() {
        let num_points = 100_000;
        let mut points = Vec::with_capacity(num_points);
        for _ in 0..num_points {
            points.push(Vec3::new(
                rand::random::<f32>() * 100.0,
                rand::random::<f32>() * 100.0,
                rand::random::<f32>() * 100.0,
            ));
        }

        let tns = TreeNSearch::new(points.clone());

        let mut bvh_builder = BvhBuilder::new();
        let prims: Vec<PointPrim> = points.iter().map(|&p| PointPrim(p)).collect();
        bvh_builder.build(prims);
        let bvh = bvh_builder.finalize();

        let query_point = Vec3::new(50.0, 50.0, 50.0);
        let radius = 5.0;
        let query_aabb = CoreAabb {
            min: query_point - Vec3::splat(radius),
            max: query_point + Vec3::splat(radius),
        };

        let start = Instant::now();
        let tns_results = tns.query_radius(query_point, radius);
        let tns_duration = start.elapsed();

        let start = Instant::now();
        let mut bvh_results = Vec::new();
        bvh.query_aabb(&query_aabb, &mut bvh_results);
        let bvh_filtered: Vec<_> = bvh_results
            .into_iter()
            .filter(|&idx| (points[idx as usize] - query_point).length_squared() <= radius * radius)
            .collect();
        let bvh_duration = start.elapsed();

        println!(
            "TNS duration: {:?}, results: {}",
            tns_duration,
            tns_results.len()
        );
        println!(
            "BVH duration: {:?}, results: {}",
            bvh_duration,
            bvh_filtered.len()
        );

        assert!(tns_results.len() > 0);
        assert!(tns_duration < bvh_duration * 2);
    }
}
*/
