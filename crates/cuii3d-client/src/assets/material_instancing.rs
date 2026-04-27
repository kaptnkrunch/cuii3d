//! Material instancing and draw call optimization
//!
//! Batches draw calls by material to minimize state changes.
//! Uses instance buffers for repeated geometry with different transforms.

use std::collections::HashMap;
use wgpu::{Buffer, Device, Queue};

/// Instance data for GPU instancing
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct InstanceData {
    pub model_matrix: [[f32; 4]; 4],
    pub normal_matrix: [[f32; 3]; 3],
    pub material_index: u32,
    pub _pad: [u32; 3],
}

/// A batch of instances sharing the same mesh
pub struct InstanceBatch {
    pub instance_buffer: Buffer,
    pub instance_count: u32,
    pub capacity: u32,
}

impl InstanceBatch {
    pub fn new(device: &Device, initial_capacity: u32) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instance_buffer"),
            size: (initial_capacity as usize * std::mem::size_of::<InstanceData>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            instance_buffer: buffer,
            instance_count: 0,
            capacity: initial_capacity,
        }
    }

    /// Update instance data on GPU
    pub fn update(&mut self, device: &Device, queue: &Queue, instances: &[InstanceData]) {
        if instances.len() > self.capacity as usize {
            self.grow(device, instances.len() as u32);
        }
        self.instance_count = instances.len() as u32;

        queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(instances));
    }

    /// Grow the instance buffer
    fn grow(&mut self, device: &Device, new_capacity: u32) {
        self.capacity = new_capacity.next_power_of_two();
        self.instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instance_buffer"),
            size: (self.capacity as usize * std::mem::size_of::<InstanceData>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
    }
}

/// Material batcher - groups draw calls by material
pub struct MaterialBatcher {
    /// Map of material_index -> list of instance data
    batches: HashMap<u32, Vec<InstanceData>>,
    /// Statistics
    pub total_draw_calls: u32,
    pub batched_draw_calls: u32,
}

impl MaterialBatcher {
    pub fn new() -> Self {
        Self {
            batches: HashMap::new(),
            total_draw_calls: 0,
            batched_draw_calls: 0,
        }
    }

    /// Add an instance to a material batch
    pub fn add_instance(&mut self, material_index: u32, instance: InstanceData) {
        self.batches
            .entry(material_index)
            .or_default()
            .push(instance);
        self.total_draw_calls += 1;
    }

    /// Get batches sorted by material index
    pub fn get_batches(&self) -> Vec<(u32, &[InstanceData])> {
        let mut batches: Vec<_> = self
            .batches
            .iter()
            .map(|(&k, v)| (k, v.as_slice()))
            .collect();
        batches.sort_by_key(|&(mat_idx, _)| mat_idx);
        batches
    }

    /// Get total number of batches (potential draw calls after optimization)
    pub fn batch_count(&self) -> usize {
        self.batches.len()
    }

    /// Calculate draw call reduction ratio
    pub fn reduction_ratio(&self) -> f32 {
        if self.total_draw_calls == 0 {
            return 1.0;
        }
        self.batch_count() as f32 / self.total_draw_calls as f32
    }

    /// Clear all batches (call at end of frame)
    pub fn clear(&mut self) {
        self.batches.clear();
        self.batched_draw_calls = self.total_draw_calls;
        self.total_draw_calls = 0;
    }
}

impl Default for MaterialBatcher {
    fn default() -> Self {
        Self::new()
    }
}

/// Bind group layout for instanced rendering
pub struct InstanceBindGroupLayout {
    pub layout: wgpu::BindGroupLayout,
}

impl InstanceBindGroupLayout {
    pub fn new(device: &Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("instance_bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        Self { layout }
    }
}
