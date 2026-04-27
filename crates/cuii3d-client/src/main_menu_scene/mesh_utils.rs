//! Mesh generation utilities for the Main Menu scene.
//! Provides helpers to convert procedural terrain and L-systems into GPU meshes.

use glam::{Vec2, Vec3, Mat4, Quat};
use wgpu::util::DeviceExt;
use std::sync::Arc;
use cuii3d_render::types::{MeshVertex, Mesh};
use cuii3d_render::RenderContext;
use cuii3d_world::planting::l_system::PlantGrowth;

/// Generates a terrain mesh based on a heightfield sampler.
pub fn generate_terrain_mesh(
    context: &RenderContext,
    size: u32,
    world_metres: f32,
    sample_fn: impl Fn(Vec2) -> f32,
) -> Mesh {
    let mut vertices = Vec::with_capacity((size * size) as usize);
    let mut indices = Vec::with_capacity(((size - 1) * (size - 1) * 6) as usize);

    let step = world_metres / size as f32;

    for z in 0..size {
        for x in 0..size {
            let pos = Vec2::new(x as f32 * step, z as f32 * step);
            let h = sample_fn(pos);
            
            // Simple normal calculation
            let eps = 0.1;
            let h_l = sample_fn(pos + Vec2::new(-eps, 0.0));
            let h_r = sample_fn(pos + Vec2::new(eps, 0.0));
            let h_d = sample_fn(pos + Vec2::new(0.0, -eps));
            let h_u = sample_fn(pos + Vec2::new(0.0, eps));
            let normal = Vec3::new(h_l - h_r, 2.0, h_d - h_u).normalize();

            vertices.push(MeshVertex {
                position: [pos.x, h, pos.y],
                normal: normal.to_array(),
                tangent: [1.0, 0.0, 0.0, 1.0],
                uv: [x as f32 / size as f32, z as f32 / size as f32],
                color: [0.4, 0.6, 0.3, 1.0], // Grass-like
                joint_indices: [0; 4],
                joint_weights: [0.0; 4],
            });
        }
    }

    for z in 0..size - 1 {
        for x in 0..size - 1 {
            let i = z * size + x;
            indices.push(i as u16);
            indices.push((i + 1) as u16);
            indices.push((i + size) as u16);

            indices.push((i + 1) as u16);
            indices.push((i + size + 1) as u16);
            indices.push((i + size) as u16);
        }
    }

    let vb = context.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Terrain VB"),
        contents: bytemuck::cast_slice(&vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let ib = context.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Terrain IB"),
        contents: bytemuck::cast_slice(&indices),
        usage: wgpu::BufferUsages::INDEX,
    });

    Mesh {
        vertex_buffer: Arc::new(vb),
        index_buffer: Arc::new(ib),
        index_count: indices.len() as u32,
    }
}

/// Generates a mesh for an L-System plant.
/// Each segment is represented as a simple low-poly cylinder.
pub fn generate_plant_mesh(
    context: &RenderContext,
    growth: &PlantGrowth,
    radius: f32,
) -> Mesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let segments_per_ring = 6;

    for (i, transform) in growth.transforms.iter().enumerate() {
        let pos: glam::Vec3 = transform.position.into();
        let rot = Quat::from_array(transform.rotation);
        let scale: glam::Vec3 = transform.scale.into();
        let r = radius * scale.x;

        // Segment start and end
        // We assume each segment is length 1.0 in local space along Z
        let start_center = pos;
        let end_center = pos + (rot * Vec3::Z) * 1.0; // Simplified length

        // Generate ring vertices
        for j in 0..segments_per_ring {
            let angle = (j as f32 / segments_per_ring as f32) * std::f32::consts::TAU;
            let offset = Vec3::new(angle.cos() * r, angle.sin() * r, 0.0);
            let world_offset = rot * offset;

            vertices.push(MeshVertex {
                position: (start_center + world_offset).to_array(),
                normal: world_offset.normalize().to_array(),
                tangent: [0.0, 0.0, 0.0, 0.0],
                uv: [j as f32 / segments_per_ring as f32, 0.0],
                color: [0.2, 0.5, 0.2, 1.0],
                joint_indices: [0; 4],
                joint_weights: [0.0; 4],
            });

            vertices.push(MeshVertex {
                position: (end_center + world_offset).to_array(),
                normal: world_offset.normalize().to_array(),
                tangent: [0.0, 0.0, 0.0, 0.0],
                uv: [j as f32 / segments_per_ring as f32, 1.0],
                color: [0.2, 0.5, 0.2, 1.0],
                joint_indices: [0; 4],
                joint_weights: [0.0; 4],
            });
        }

        // Generate indices for the cylinder walls
        let base_idx = i * segments_per_ring * 2;
        for j in 0..segments_per_ring {
            let next_j = (j + 1) % segments_per_ring;
            let v0 = base_idx + j * 2;
            let v1 = base_idx + j * 2 + 1;
            let v2 = base_idx + next_j * 2;
            let v3 = base_idx + next_j * 2 + 1;

            indices.push(v0 as u16);
            indices.push(v2 as u16);
            indices.push(v1 as u16);

            indices.push(v1 as u16);
            indices.push(v2 as u16);
            indices.push(v3 as u16);
        }
    }

    let vb = context.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Plant VB"),
        contents: bytemuck::cast_slice(&vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let ib = context.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Plant IB"),
        contents: bytemuck::cast_slice(&indices),
        usage: wgpu::BufferUsages::INDEX,
    });

    Mesh {
        vertex_buffer: Arc::new(vb),
        index_buffer: Arc::new(ib),
        index_count: indices.len() as u32,
    }
}
