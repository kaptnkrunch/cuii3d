//! Custom ImGui renderer for wgpu 0.20 + imgui 0.12
//!
//! Renders imgui draw data using wgpu render passes.
//! Handles vertex/index buffer creation, texture atlas upload,
//! and draw call dispatch.

use imgui::{DrawCmd, DrawData, TextureId};
use std::collections::HashMap;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 2],
    uv: [f32; 2],
    col: [u8; 4],
}

const VERTEX_BUF_ATTR_DESCS: [wgpu::VertexBufferLayout; 1] = [wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<Vertex>() as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &[
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 0,
            shader_location: 0,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 4 * 2,
            shader_location: 1,
        },
         wgpu::VertexAttribute {
             format: wgpu::VertexFormat::Unorm8x4,
             offset: 4 * 4,
             shader_location: 2,
         },
    ],
}];

const SHADER_SRC: &str = "
struct Uniforms {
    scale: vec2<f32>,
    translate: vec2<f32>,
}
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var s: sampler;
@group(0) @binding(2) var t: texture_2d<f32>;

struct Varyings {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
}

@vertex
fn vs_main(
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
) -> Varyings {
    var out: Varyings;
    out.position = vec4<f32>(
        pos.x * uniforms.scale.x + uniforms.translate.x,
        pos.y * uniforms.scale.y + uniforms.translate.y,
        0.0,
        1.0,
    );
    out.uv = uv;
    out.color = color;
    return out;
}

@fragment
fn fs_main(in: Varyings) -> @location(0) vec4<f32> {
    return textureSample(t, s, in.uv) * in.color;
}
";

struct UserTexture {
    _texture: wgpu::Texture,
    _view: wgpu::TextureView,
    _sampler: wgpu::Sampler,
    bind_group: wgpu::BindGroup,
}

pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    _font_texture: wgpu::Texture,
    _font_texture_view: wgpu::TextureView,
    _font_sampler: wgpu::Sampler,
    uniforms_buffer: wgpu::Buffer,
    font_bind_group: wgpu::BindGroup,
    bind_group_layout: wgpu::BindGroupLayout,
    textures: HashMap<TextureId, UserTexture>,
    next_texture_id: usize,
    vtx_buffer: wgpu::Buffer,
    idx_buffer: wgpu::Buffer,
    vtx_buffer_size: u64,
    idx_buffer_size: u64,
}

impl Renderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        imgui_ctx: &mut imgui::Context,
        surface_format: wgpu::TextureFormat,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("imgui_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SRC.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("imgui_bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("imgui_pipeline_layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("imgui_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &VERTEX_BUF_ATTR_DESCS,
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::OneMinusDstAlpha,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Cw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let uniforms_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("imgui_uniforms"),
            size: std::mem::size_of::<[f32; 4]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let font_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("imgui_font_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });

        let (font_tex, font_view) = Self::upload_font_atlas(device, queue, imgui_ctx);

        let font_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("imgui_font_bind_group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&font_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&font_view),
                },
            ],
        });

        // Register font texture as TextureId(0)
        imgui_ctx.fonts().tex_id = TextureId::from(0);

        const VTX_BUFFER_SIZE: u64 = 1024 * 1024; // 1MB
        const IDX_BUFFER_SIZE: u64 = 512 * 1024; // 512KB

        let vtx_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("imgui_vtx_buffer"),
            size: VTX_BUFFER_SIZE,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let idx_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("imgui_idx_buffer"),
            size: IDX_BUFFER_SIZE,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            _font_texture: font_tex,
            _font_texture_view: font_view,
            _font_sampler: font_sampler,
            uniforms_buffer,
            font_bind_group,
            bind_group_layout,
            textures: HashMap::new(),
            next_texture_id: 1,
            vtx_buffer,
            idx_buffer,
            vtx_buffer_size: VTX_BUFFER_SIZE,
            idx_buffer_size: IDX_BUFFER_SIZE,
        }
    }

    fn upload_font_atlas(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        imgui_ctx: &mut imgui::Context,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let font_atlas = imgui_ctx.fonts();
        let font_texture = font_atlas.build_rgba32_texture();

        let width = font_texture.width;
        let height = font_texture.height;

        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("imgui_font_texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            font_texture.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                                            bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    }

    pub fn add_texture(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        data: &[u8],
    ) -> TextureId {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("imgui_user_texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("imgui_user_bind_group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniforms_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });

        let id = self.next_texture_id;
        self.next_texture_id += 1;
        self.textures.insert(
            TextureId::from(id),
            UserTexture {
                _texture: tex,
                _view: view,
                _sampler: sampler,
                bind_group,
            },
        );
        TextureId::from(id)
    }

    pub fn render<'a>(
        &'a mut self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        render_pass: &mut wgpu::RenderPass<'a>,
        draw_data: &DrawData,
    ) {
        let fb_width = draw_data.display_size[0] * draw_data.framebuffer_scale[0];
        let fb_height = draw_data.display_size[1] * draw_data.framebuffer_scale[1];
        if fb_width <= 0.0 || fb_height <= 0.0 {
            return;
        }

        let scale = [2.0 / fb_width, -2.0 / fb_height];
        let translate = [
            -1.0 - draw_data.display_pos[0] * scale[0],
            1.0 - draw_data.display_pos[1] * scale[1],
        ];

        queue.write_buffer(
            &self.uniforms_buffer,
            0,
            bytemuck::cast_slice(&[scale[0], scale[1], translate[0], translate[1]]),
        );

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_viewport(0.0, 0.0, fb_width as f32, fb_height as f32, 0.0, 1.0);

        // Collect all draw list data first to avoid borrow issues
        struct DrawListData {
            our_verts: Vec<Vertex>,
            indices: Vec<imgui::DrawIdx>,
            texture_id: TextureId,
            clip_rect: [f32; 4],
            _count: u32,
        }
        let mut all_draw_lists: Vec<DrawListData> = Vec::new();
        log::info!("[ImGui] Processing draw data, display_size=[{}, {}]", draw_data.display_size[0], draw_data.display_size[1]);

        for draw_list in draw_data.draw_lists() {
            let imgui_verts = draw_list.vtx_buffer();
            let indices = draw_list.idx_buffer().to_vec();

            let mut our_verts: Vec<Vertex> = Vec::with_capacity(imgui_verts.len());
            for v in imgui_verts {
                our_verts.push(Vertex {
                    pos: v.pos,
                    uv: v.uv,
                    col: v.col,
                });
            }

            let mut idx_offset = 0u32;

            for cmd in draw_list.commands() {
                match cmd {
                    DrawCmd::Elements { count, cmd_params } => {
                        if cmd_params.clip_rect[0] > cmd_params.clip_rect[2]
                            || cmd_params.clip_rect[1] > cmd_params.clip_rect[3]
                        {
                            continue;
                        }

                        all_draw_lists.push(DrawListData {
                            our_verts: our_verts.clone(),
                            indices: indices[idx_offset as usize..(idx_offset as usize + count)]
                                .to_vec(),
                            texture_id: cmd_params.texture_id,
                            clip_rect: cmd_params.clip_rect,
                            _count: count as u32,
                        });

                        idx_offset += count as u32;
                    }
                    DrawCmd::RawCallback { .. } => {}
                    DrawCmd::ResetRenderState => {}
                }
            }
        }

        if all_draw_lists.is_empty() {
            log::warn!("[ImGui] No draw lists were generated!");
        } else {
            log::info!("[ImGui] Rendering {} draw lists", all_draw_lists.len());
        }

        // Upload all vertex data to the pre-allocated buffer
        let mut vtx_offset_bytes = 0u64;
        let mut idx_offset_bytes = 0u64;

        for draw in &all_draw_lists {
            let vtx_size = std::mem::size_of::<Vertex>() as u64 * draw.our_verts.len() as u64;
            let idx_size = std::mem::size_of::<imgui::DrawIdx>() as u64 * draw.indices.len() as u64;
            let vtx_aligned = (vtx_size + 3) & !3;
            let idx_aligned = (idx_size + 3) & !3;

            if vtx_offset_bytes + vtx_size > self.vtx_buffer_size
                || idx_offset_bytes + idx_size > self.idx_buffer_size
            {
                log::warn!(
                    "[ImGui] Buffer overflow: vtx {}+{} > {}, idx {}+{} > {}",
                    vtx_offset_bytes,
                    vtx_size,
                    self.vtx_buffer_size,
                    idx_offset_bytes,
                    idx_size,
                    self.idx_buffer_size
                );
                break;
            }

            // wgpu requires COPY_BUFFER_ALIGNMENT (4 bytes) for write_buffer
            // Pad the data to 4-byte alignment if needed
            let vtx_data = bytemuck::cast_slice(&draw.our_verts);
            let idx_data = bytemuck::cast_slice(&draw.indices);

            if vtx_data.len() % 4 == 0 {
                queue.write_buffer(&self.vtx_buffer, vtx_offset_bytes, vtx_data);
            } else {
                let mut padded = vtx_data.to_vec();
                padded.resize((padded.len() + 3) & !3, 0u8);
                queue.write_buffer(&self.vtx_buffer, vtx_offset_bytes, &padded);
            }

            if idx_data.len() % 4 == 0 {
                queue.write_buffer(&self.idx_buffer, idx_offset_bytes, idx_data);
            } else {
                let mut padded = idx_data.to_vec();
                padded.resize((padded.len() + 3) & !3, 0u8);
                queue.write_buffer(&self.idx_buffer, idx_offset_bytes, &padded);
            }

            let _vtx_count = draw.our_verts.len() as u32;
            let idx_count = draw.indices.len() as u32;

            render_pass.set_vertex_buffer(
                0,
                self.vtx_buffer
                    .slice(vtx_offset_bytes..vtx_offset_bytes + vtx_size),
            );
            render_pass.set_index_buffer(
                self.idx_buffer
                    .slice(idx_offset_bytes..idx_offset_bytes + idx_size),
                if std::mem::size_of::<imgui::DrawIdx>() == 2 {
                    wgpu::IndexFormat::Uint16
                } else {
                    wgpu::IndexFormat::Uint32
                },
            );

            vtx_offset_bytes += vtx_aligned;
            idx_offset_bytes += idx_aligned;

            let clip_x =
                (draw.clip_rect[0] - draw_data.display_pos[0]) * draw_data.framebuffer_scale[0];
            let clip_y =
                (draw.clip_rect[1] - draw_data.display_pos[1]) * draw_data.framebuffer_scale[1];
            let clip_z =
                (draw.clip_rect[2] - draw_data.display_pos[0]) * draw_data.framebuffer_scale[0];
            let clip_w =
                (draw.clip_rect[3] - draw_data.display_pos[1]) * draw_data.framebuffer_scale[1];

            if clip_x < fb_width && clip_y < fb_height && clip_z >= 0.0 && clip_w >= 0.0 {
                render_pass.set_scissor_rect(
                    clip_x.max(0.0) as u32,
                    clip_y.max(0.0) as u32,
                    (clip_z - clip_x).max(1.0) as u32,
                    (clip_w - clip_y).max(1.0) as u32,
                );
            }

            let bind_group = if draw.texture_id == TextureId::from(0) {
                &self.font_bind_group
            } else if let Some(tex) = self.textures.get(&draw.texture_id) {
                &tex.bind_group
            } else {
                &self.font_bind_group
            };

            render_pass.set_bind_group(0, bind_group, &[]);
            render_pass.draw_indexed(0..idx_count, 0, 0..1);
        }

        render_pass.set_scissor_rect(0, 0, fb_width.max(1.0) as u32, fb_height.max(1.0) as u32);
    }
}
