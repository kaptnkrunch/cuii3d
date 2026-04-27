//! Acceleration structures for ray-scene intersection.
//!
//! Provides a BVH (Bounding Volume Hierarchy) for efficient ray tracing.
//! This is a simplified CPU-side implementation; production would use
//! GPU RT cores or an optimized BVH2/BVH8.

use cuii3d_math::restir::geometry::{Ray, Aabb, HitInfo, Triangle};
use crate::restir::scene::MeshInstance;

/// Acceleration structure for ray-scene intersection.
#[derive(Debug, Clone, PartialEq)]
pub enum AccelerationStructure {
    /// Empty acceleration structure.
    Empty,
    /// A bounding volume hierarchy.
    Bvh {
        /// BVH nodes in linearized array form.
        nodes: Vec<BvhNode>,
        /// Primitive indices (triangle references).
        primitives: Vec<PrimitiveRef>,
    },
}

impl AccelerationStructure {
    /// Creates an empty acceleration structure.
    pub fn empty() -> Self {
        Self::Empty
    }

    /// Builds a BVH from mesh instances.
    pub fn build_bvh(meshes: &[MeshInstance]) -> Self {
        let mut primitives = Vec::new();
        for (mesh_idx, mesh) in meshes.iter().enumerate() {
            for (tri_idx, _tri) in mesh.triangles.iter().enumerate() {
                primitives.push(PrimitiveRef {
                    mesh_index: mesh_idx as u32,
                    triangle_index: tri_idx as u32,
                });
            }
        }

        if primitives.is_empty() {
            return Self::Empty;
        }

        // Simplified: just create a single root node
        let nodes = vec![BvhNode::Leaf {
            bounds: Aabb::empty(),
            primitive_start: 0,
            primitive_count: primitives.len() as u32,
        }];

        Self::Bvh { nodes, primitives }
    }

    /// Intersects a ray with the scene, returning the closest hit.
    pub fn intersect(&self, ray: &Ray, meshes: &[MeshInstance]) -> Option<HitInfo> {
        match self {
            Self::Empty => None,
            Self::Bvh { nodes, primitives } => {
                self.intersect_bvh(ray, meshes, nodes, primitives, 0)
            }
        }
    }

    fn intersect_bvh(
        &self,
        ray: &Ray,
        meshes: &[MeshInstance],
        nodes: &[BvhNode],
        primitives: &[PrimitiveRef],
        node_idx: usize,
    ) -> Option<HitInfo> {
        let node = nodes.get(node_idx)?;
        match node {
            BvhNode::Leaf { bounds, primitive_start, primitive_count } => {
                if !bounds.intersect_ray(ray) {
                    return None;
                }
                let mut closest: Option<HitInfo> = None;
                for i in *primitive_start..primitive_start + primitive_count {
                    let prim = primitives.get(i as usize)?;
                    let mesh = meshes.get(prim.mesh_index as usize)?;
                    let tri = mesh.triangles.get(prim.triangle_index as usize)?;
                    if let Some(hit) = intersect_triangle(ray, tri, prim.mesh_index, prim.triangle_index) {
                        if closest.as_ref().map_or(true, |h| hit.t < h.t) {
                            closest = Some(hit);
                        }
                    }
                }
                closest
            }
            BvhNode::Internal { bounds, left_child, right_child } => {
                if !bounds.intersect_ray(ray) {
                    return None;
                }
                let left = self.intersect_bvh(ray, meshes, nodes, primitives, *left_child);
                let right = self.intersect_bvh(ray, meshes, nodes, primitives, *right_child);
                match (left, right) {
                    (Some(l), Some(r)) => if l.t < r.t { Some(l) } else { Some(r) },
                    (Some(l), None) => Some(l),
                    (None, Some(r)) => Some(r),
                    (None, None) => None,
                }
            }
        }
    }
}

/// A node in the BVH.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BvhNode {
    /// Internal node with two children.
    Internal {
        /// Bounding box of this node.
        bounds: Aabb,
        /// Index of the left child node.
        left_child: usize,
        /// Index of the right child node.
        right_child: usize,
    },
    /// Leaf node containing primitives.
    Leaf {
        /// Bounding box of this node.
        bounds: Aabb,
        /// Start index in the primitive array.
        primitive_start: u32,
        /// Number of primitives in this leaf.
        primitive_count: u32,
    },
}

/// Reference to a primitive (triangle) in a mesh.
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct PrimitiveRef {
    /// Index into the mesh array.
    pub mesh_index: u32,
    /// Index into the mesh's triangle array.
    pub triangle_index: u32,
}

/// Strategy for BVH construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BvhBuildStrategy {
    /// Surface Area Heuristic (SAH).
    Sah,
    /// Median split.
    MedianSplit,
    /// Linear bounding volume hierarchy (LBVH).
    Lbvh,
}


/// Möller-Trumbore ray-triangle intersection.
fn intersect_triangle(ray: &Ray, tri: &Triangle, mesh_id: u32, tri_id: u32) -> Option<HitInfo> {
    let h = ray.direction.cross(tri.e1);
    let a = tri.e0.dot(h);
    if a.abs() < 1e-6 {
        return None;
    }
    let f = 1.0 / a;
    let s = ray.origin - tri.v0;
    let u = f * s.dot(h);
    if u < 0.0 || u > 1.0 {
        return None;
    }
    let q = s.cross(tri.e0);
    let v = f * ray.direction.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * tri.e1.dot(q);
    if t < ray.t_min || t > ray.t_max {
        return None;
    }

    let point = ray.at(t);
    let normal = tri.geometric_normal();
    let normal = if normal.dot(ray.direction) > 0.0 { -normal } else { normal };

    Some(HitInfo {
        point,
        normal,
        t,
        barycentric: Some((u, v)),
        primitive_id: tri_id,
        instance_id: mesh_id,
    })
}
