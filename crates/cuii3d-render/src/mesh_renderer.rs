//! Mesh rendering system for the Cuii3D engine.

use std::sync::Arc;
use wgpu::{TextureFormat, util::DeviceExt};
use crate::render_loop::RenderContext;
use crate::{Transform, RenderComponent};

pub struct MeshRenderer {
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    material_buffer: wgpu::Buffer,
    material_bind_group: wgpu::BindGroup,
    meshes: std::collections::HashMap<u32, crate::types::Mesh>,
    materials: std::collections::HashMap<u32, crate::types::MeshMaterial>,
}

impl MeshRenderer {
    pub fn new(context: &RenderContext, format: TextureFormat) -> Self {
        // ... (shader and pipeline setup stays the same)
        let shader = context.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Mesh Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("mesh.wgsl").into()),
        });

        let layout = context.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Mesh Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let material_layout = context.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Mesh Material Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = context.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Mesh Pipeline Layout"),
            bind_group_layouts: &[Some(&layout), Some(&material_layout)],
            immediate_size: 0,
        });

        let pipeline = context.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Mesh Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<crate::types::MeshVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 },
                        wgpu::VertexAttribute { offset: 12, shader_location: 1, format: wgpu::VertexFormat::Float32x3 },
                        wgpu::VertexAttribute { offset: 24, shader_location: 2, format: wgpu::VertexFormat::Float32x4 },
                        wgpu::VertexAttribute { offset: 40, shader_location: 3, format: wgpu::VertexFormat::Float32x2 },
                        wgpu::VertexAttribute { offset: 48, shader_location: 4, format: wgpu::VertexFormat::Float32x4 },
                    ],
                }],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let uniform_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Mesh Uniforms"),
            size: std::mem::size_of::<crate::types::MeshUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let uniform_bind_group = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Mesh Bind Group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let material_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Mesh Material Buffer"),
            size: 1024 * std::mem::size_of::<crate::types::MeshMaterial>() as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let material_bind_group = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Mesh Material Bind Group"),
            layout: &material_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: material_buffer.as_entire_binding(),
            }],
        });

        Self {
            pipeline,
            uniform_buffer,
            uniform_bind_group,
            material_buffer,
            material_bind_group,
            meshes: std::collections::HashMap::new(),
            materials: std::collections::HashMap::new(),
        }
    }

    pub fn add_mesh(&mut self, id: u32, mesh: crate::types::Mesh) {
        self.meshes.insert(id, mesh);
    }

    pub fn add_material(&mut self, id: u32, material: crate::types::MeshMaterial, queue: &wgpu::Queue) {
        self.materials.insert(id, material);
        let offset = (id as usize) * std::mem::size_of::<crate::types::MeshMaterial>();
        queue.write_buffer(&self.material_buffer, offset as u64, bytemuck::cast_slice(&[material]));
    }

    pub fn render(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        world_state: &cuii3d_world::snapshot::WorldState,
        queue: &wgpu::Queue,
        view_proj: &glam::Mat4,
        camera_pos: &glam::Vec3,
        time: f32,
        lights: &[crate::types::MeshLight],
    ) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.uniform_bind_group, &[]);
        pass.set_bind_group(1, &self.material_bind_group, &[]);

        for (entity, state) in &world_state.entity_states {
            if let Some(transform) = &state.transform {
                let (pos, rot, scale) = transform.to_components();
                let model = glam::Mat4::from_scale_rotation_translation(scale, rot, pos);

                let uniforms = crate::types::MeshUniforms {
                    view_proj: view_proj.to_cols_array_2d(),
                    model: model.to_cols_array_2d(),
                    camera_pos: camera_pos.to_array(),
                    _pad0: 0.0,
                    time,
                    num_lights: lights.len() as u32,
                    _pad1: [0.0; 2],
                    _pad2: [0.0; 3],
                    _pad3: 0.0,
                    _pad4: [0.0; 12],
                };
                queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));

                if let Some(mesh) = self.meshes.get(&state.mesh_id.unwrap_or(0)) {
                    pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
                    pass.draw_indexed(0..mesh.index_count as u32, 0, 0..1);
                }
            }
        }
    }
}
