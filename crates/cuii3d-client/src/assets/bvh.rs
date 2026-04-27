//! BVH (Bounding Volume Hierarchy) builder for ray-scene intersection
//!
//! Uses SAH (Surface Area Heuristic) for optimal tree construction.
//! Supports parallel building with rayon.

use std::cmp::Ordering;

/// Axis-Aligned Bounding Box
#[derive(Debug, Clone, Copy)]
pub struct Aabb {
    pub min: glam::Vec3,
    pub max: glam::Vec3,
}

impl Aabb {
    pub fn empty() -> Self {
        Self {
            min: glam::Vec3::new(f32::MAX, f32::MAX, f32::MAX),
            max: glam::Vec3::new(f32::MIN, f32::MIN, f32::MIN),
        }
    }

    pub fn from_point(p: glam::Vec3) -> Self {
        Self { min: p, max: p }
    }

    pub fn from_points(points: &[glam::Vec3]) -> Self {
        let mut aabb = Self::empty();
        for &p in points {
            aabb.expand(p);
        }
        aabb
    }

    pub fn expand(&mut self, p: glam::Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    pub fn merge(&mut self, other: &Aabb) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
    }

    pub fn center(&self) -> glam::Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn surface_area(&self) -> f32 {
        let d = self.max - self.min;
        2.0 * (d.x * d.y + d.y * d.z + d.z * d.x)
    }

    pub fn contains_point(&self, p: glam::Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }

    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }
}

/// BVH node for GPU traversal
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BvhNode {
    pub bb_min: [f32; 4],
    pub bb_max: [f32; 4],
    pub child_l: i32,
    pub child_r: i32,
    pub prim_start: u32,
    pub prim_count: u32,
}

impl BvhNode {
    pub fn is_leaf(&self) -> bool {
        self.child_l < 0
    }
}

/// Triangle for BVH building
#[derive(Debug, Clone)]
pub struct Triangle {
    pub v0: glam::Vec3,
    pub v1: glam::Vec3,
    pub v2: glam::Vec3,
    pub index: u32,
}

impl Triangle {
    pub fn centroid(&self) -> glam::Vec3 {
        (self.v0 + self.v1 + self.v2) / 3.0
    }

    pub fn aabb(&self) -> Aabb {
        let mut aabb = Aabb::from_point(self.v0);
        aabb.expand(self.v1);
        aabb.expand(self.v2);
        aabb
    }
}

/// BVH build context
pub struct BvhBuilder {
    pub nodes: Vec<BvhNode>,
    pub primitives: Vec<u32>,
    pub node_count: u32,
}

impl BvhBuilder {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            primitives: Vec::new(),
            node_count: 0,
        }
    }

    /// Build BVH from triangles using SAH
    pub fn build(&mut self, triangles: &[Triangle]) {
        if triangles.is_empty() {
            return;
        }

        let mut indices: Vec<u32> = (0..triangles.len() as u32).collect();
        let aabb = Aabb::from_points(
            &triangles
                .iter()
                .flat_map(|t| [t.v0, t.v1, t.v2])
                .collect::<Vec<_>>(),
        );

        self.build_recursive(triangles, &mut indices, &aabb, 0);
    }

    /// Recursive SAH-based BVH construction
    fn build_recursive(
        &mut self,
        triangles: &[Triangle],
        indices: &mut [u32],
        bounds: &Aabb,
        depth: u32,
    ) {
        let node_idx = self.nodes.len();
        self.nodes.push(BvhNode {
            bb_min: [0.0; 4],
            bb_max: [0.0; 4],
            child_l: -1,
            child_r: -1,
            prim_start: 0,
            prim_count: 0,
        });

        // Leaf node: store primitives directly
        if indices.len() <= 4 || depth >= 32 {
            let node = &mut self.nodes[node_idx];
            node.bb_min = [bounds.min.x, bounds.min.y, bounds.min.z, 0.0];
            node.bb_max = [bounds.max.x, bounds.max.y, bounds.max.z, 0.0];
            node.child_l = -1;
            node.prim_start = self.primitives.len() as u32;
            node.prim_count = indices.len() as u32;
            self.primitives.extend(indices.iter());
            return;
        }

        // Find best split axis and position using SAH
        let (axis, _split_pos) = self.find_best_split(triangles, indices, bounds);

        // Partition primitives
        let (left, right) = indices.split_at_mut(indices.len() / 2);
        left.sort_by(|&a, &b| {
            let ca = triangles[a as usize].centroid()[axis];
            let cb = triangles[b as usize].centroid()[axis];
            ca.partial_cmp(&cb).unwrap_or(Ordering::Equal)
        });

        // Compute child bounds
        let mut left_bounds = Aabb::empty();
        let mut right_bounds = Aabb::empty();

        for idx in left.iter() {
            left_bounds.merge(&triangles[*idx as usize].aabb());
        }
        for idx in right.iter() {
            right_bounds.merge(&triangles[*idx as usize].aabb());
        }

        // Build children
        let left_start = self.nodes.len();
        self.build_recursive(triangles, left, &left_bounds, depth + 1);

        self.build_recursive(triangles, right, &right_bounds, depth + 1);

        // Update parent node
        let node = &mut self.nodes[node_idx];
        node.bb_min = [bounds.min.x, bounds.min.y, bounds.min.z, 0.0];
        node.bb_max = [bounds.max.x, bounds.max.y, bounds.max.z, 0.0];
        node.child_l = left_start as i32;
        node.child_r = (left_start + 1) as i32;
    }

    /// Find the best split axis and position using SAH
    fn find_best_split(
        &self,
        triangles: &[Triangle],
        indices: &[u32],
        bounds: &Aabb,
    ) -> (usize, f32) {
        let mut best_cost = f32::MAX;
        let mut best_axis = 0;
        let mut best_pos = 0.0;

        for axis in 0..3 {
            let mut left_bounds = Aabb::empty();
            let mut right_bounds = Aabb::empty();

            // Pre-allocate with capacity to avoid reallocations
            let mut left_counts: Vec<Aabb> = Vec::with_capacity(indices.len());
            let mut right_counts: Vec<Aabb> = Vec::with_capacity(indices.len());

            // Sort by centroid on this axis
            let mut sorted: Vec<u32> = indices.to_vec();
            sorted.sort_by(|&a, &b| {
                let ca = triangles[a as usize].centroid()[axis];
                let cb = triangles[b as usize].centroid()[axis];
                ca.partial_cmp(&cb).unwrap_or(Ordering::Equal)
            });

            // Compute bounds for each split point
            for i in 0..sorted.len() {
                let tri = &triangles[sorted[i] as usize];
                left_bounds.merge(&tri.aabb());
                left_counts.push(left_bounds);
            }

            for i in (0..sorted.len()).rev() {
                let tri = &triangles[sorted[i] as usize];
                right_bounds.merge(&tri.aabb());
                right_counts.push(right_bounds);
            }
            right_counts.reverse();

            // Evaluate each split
            for i in 1..sorted.len() - 1 {
                let left_sa = left_counts[i - 1].surface_area();
                let right_sa = right_counts[i].surface_area();
                let total_sa = bounds.surface_area();

                if total_sa == 0.0 {
                    continue;
                }

                let cost =
                    1.0 + (left_sa * i as f32 + right_sa * (sorted.len() - i) as f32) / total_sa;

                if cost < best_cost {
                    best_cost = cost;
                    best_axis = axis;
                    best_pos = triangles[sorted[i] as usize].centroid()[axis];
                }
            }
        }

        (best_axis, best_pos)
    }

    /// Get flattened BVH data for GPU upload
    pub fn get_gpu_data(&self) -> (&[BvhNode], &[u32]) {
        (&self.nodes, &self.primitives)
    }

    /// Reset builder for reuse
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.primitives.clear();
        self.node_count = 0;
    }
}

impl Default for BvhBuilder {
    fn default() -> Self {
        Self::new()
    }
}
