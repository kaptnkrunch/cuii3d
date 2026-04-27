//! Mesh builder - converts glTF data to wgpu GPU buffers

use wgpu::util::DeviceExt;
use wgpu::{Buffer, Device};

/// GPU-ready mesh buffer set
pub struct MeshBuffers {
    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
    pub index_count: u32,
}

impl MeshBuffers {
    /// Create mesh buffers from vertex and index data
    pub fn new(device: &Device, vertices: &[super::gltf_loader::Vertex], indices: &[u32]) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("gltf_vertex_buffer"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("gltf_index_buffer"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }
}

/// Build GPU buffers for an entire glTF scene
pub struct SceneBuffers {
    pub meshes: Vec<MeshBuffers>,
}

impl SceneBuffers {
    pub fn new(device: &Device, scene: &super::gltf_loader::GltfScene) -> Self {
        let meshes = scene
            .meshes
            .iter()
            .flat_map(|mesh| {
                mesh.primitives
                    .iter()
                    .map(|prim| MeshBuffers::new(device, &prim.vertices, &prim.indices))
            })
            .collect();

        Self { meshes }
    }
}
