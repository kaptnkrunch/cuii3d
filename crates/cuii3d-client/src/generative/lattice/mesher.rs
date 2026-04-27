//! Voxel-to-mesh generation for crystalline lattices.
//!
//! This module provides utilities to convert 3D occupancy grids into
//! renderable `GltfMesh` objects using a cube-based approach.
//!
//! Rust guideline compliant 2026-02-21

use cuii3d_gateway::common::VoxelGrid;
use glam::Vec3;
use wgpu::{Device, Queue};
use crate::assets::manager::GltfMesh;

/// Converts a `VoxelGrid` into a `GltfMesh`.
pub fn generate_mesh_from_grid(grid: &VoxelGrid, device: &Device, queue: &Queue) -> GltfMesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // Cube vertex templates (local positions)
    let cube_verts = [
        Vec3::new(-0.5, -0.5, 0.5),
        Vec3::new(0.5, -0.5, 0.5),
        Vec3::new(0.5, 0.5, 0.5),
        Vec3::new(-0.5, 0.5, 0.5),
        Vec3::new(-0.5, -0.5, -0.5),
        Vec3::new(0.5, -0.5, -0.5),
        Vec3::new(0.5, 0.5, -0.5),
        Vec3::new(-0.5, 0.5, -0.5),
    ];

    let cube_indices = [
        0, 1, 2, 2, 3, 0, // Front
        1, 5, 6, 6, 2, 1, // Right
        7, 6, 5, 5, 4, 7, // Back
        4, 0, 3, 3, 7, 4, // Left
        4, 5, 1, 1, 0, 4, // Bottom
        3, 2, 6, 6, 7, 3, // Top
    ];

    for z in 0..grid.size[2] {
        for y in 0..grid.size[1] {
            for x in 0..grid.size[0] {
                if grid.get(x as isize, y as isize, z as isize) {
                    let offset = Vec3::new(x as f32, y as f32, z as f32);
                    let start_idx = vertices.len() as u32;

                    for v in &cube_verts {
                        vertices.push((*v + offset).extend(1.0));
                    }

                    for i in &cube_indices {
                        indices.push(start_idx + *i);
                    }
                }
            }
        }
    }

    // This is a placeholder for actual buffer creation.
    // Since GltfMesh::from_vertices is currently a stub in assets/manager.rs,
    // we call it and return it. In a real implementation, we would
    // create the buffers from the generated vertices/indices.
    GltfMesh::from_vertices(device, queue)
}
