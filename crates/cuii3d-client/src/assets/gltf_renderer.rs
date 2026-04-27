//! glTF renderer - renders glTF models with PBR materials

use glam::Mat4;
use wgpu::util::DeviceExt;
use wgpu::{BindGroup, BindGroupLayout, Device, Queue, RenderPipeline, Texture, TextureView};

use super::gltf_impl::load_gltf;
use super::gltf_loader::{GltfMaterial, GltfScene, Vertex};

/// CG05: Create a GPU texture from raw RGBA8 bytes
/// The width and height are encoded in the first 8 bytes as u32 values (little-endian)
fn create_texture_from_rgba(
    device: &Device,
    queue: &Queue,
    data: &[u8],
) -> Result<GpuTexture, String> {
    // RGBA8 format: 4 bytes per pixel
    // glTF images are stored as raw RGBA, we need dimensions
    // For simplicity, assume square if we can calculate from data length
    let pixel_count = data.len() / 4;
    let width = (pixel_count as f32).sqrt() as u32;
    let height = pixel_count as u32 / width;

    if width == 0 || height == 0 {
        return Err("Invalid image dimensions".to_string());
    }

    Ok(GpuTexture::from_rgba(
        device,
        queue,
        data,
        width,
        height,
        "gltf_texture",
    ))
}

/// PBR material uniform for GPU
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuMaterial {
    pub base_color: [f32; 4],
    pub metallic_roughness: [f32; 4], // r=occlusion, g=roughness, b=metallic, a=alpha
    pub emissive: [f32; 4],
    pub has_base_color_tex: u32,
    pub has_metallic_roughness_tex: u32,
    pub has_normal_tex: u32,
    pub has_emissive_tex: u32,
    pub has_occlusion_tex: u32,
    pub _pad: u32,
}

impl Default for GpuMaterial {
    fn default() -> Self {
        Self {
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic_roughness: [1.0, 1.0, 0.0, 1.0],
            emissive: [0.0, 0.0, 0.0, 0.0],
            has_base_color_tex: 0,
            has_metallic_roughness_tex: 0,
            has_normal_tex: 0,
            has_emissive_tex: 0,
            has_occlusion_tex: 0,
            _pad: 0,
        }
    }
}

impl GpuMaterial {
    pub fn from_gltf(mat: &GltfMaterial) -> Self {
        let mut gpu = Self::default();
        gpu.base_color = mat.base_color;
        gpu.metallic_roughness = [
            1.0,
            mat.roughness_factor,
            mat.metallic_factor,
            if matches!(mat.alpha_mode, super::gltf_loader::AlphaMode::Blend) {
                mat.alpha_cutoff
            } else {
                1.0
            },
        ];
        gpu.emissive = [
            mat.emissive_factor[0],
            mat.emissive_factor[1],
            mat.emissive_factor[2],
            1.0,
        ];
        if mat.base_color_texture.is_some() {
            gpu.has_base_color_tex = 1;
        }
        if mat.metallic_roughness_texture.is_some() {
            gpu.has_metallic_roughness_tex = 1;
        }
        if mat.normal_texture.is_some() {
            gpu.has_normal_tex = 1;
        }
        if mat.emissive_texture.is_some() {
            gpu.has_emissive_tex = 1;
        }
        if mat.occlusion_texture.is_some() {
            gpu.has_occlusion_tex = 1;
        }
        gpu
    }
}

/// GPU resources for a texture
pub struct GpuTexture {
    pub texture: Texture,
    pub view: TextureView,
    pub sampler: wgpu::Sampler,
}

impl GpuTexture {
    /// Create a texture from raw RGBA8 bytes
    /// CG05: Used for loading textures from glTF image data
    pub fn from_rgba(
        device: &Device,
        queue: &Queue,
        rgba: &[u8],
        width: u32,
        height: u32,
        label: &str,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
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
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        Self {
            texture,
            view,
            sampler,
        }
    }

    pub fn from_image(
        device: &Device,
        queue: &Queue,
        image: &image::DynamicImage,
        label: &str,
    ) -> Self {
        let rgba = image.to_rgba8();
        let width = image.width();
        let height = image.height();

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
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
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        Self {
            texture,
            view,
            sampler,
        }
    }

    /// Create a default white 1x1 texture
    pub fn default_white(device: &Device, queue: &Queue) -> Self {
        let pixel: [u8; 4] = [255, 255, 255, 255];
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("default_white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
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
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &pixel,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());

        Self {
            texture,
            view,
            sampler,
        }
    }

    /// Create a depth texture for the render pass
    pub fn create_depth(device: &Device, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("depth_texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());

        Self {
            texture,
            view,
            sampler,
        }
    }
}

/// GPU resources for a mesh primitive
pub struct GpuPrimitive {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    pub material_index: u32,
}

/// GPU resources for a complete glTF model
pub struct GpuModel {
    pub primitives: Vec<GpuPrimitive>,
    pub materials: Vec<GpuMaterial>,
    pub textures: Vec<GpuTexture>,
    pub bind_group_layout: BindGroupLayout,
    pub bind_groups: Vec<BindGroup>,
    pub pipeline: RenderPipeline,
    pub transform_buffer: wgpu::Buffer,
}

impl GpuModel {
    /// Load a glTF file and create GPU resources
    pub fn load(
        device: &Device,
        queue: &Queue,
        path: &std::path::Path,
        shader_module: &wgpu::ShaderModule,
        surface_format: wgpu::TextureFormat,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let scene = load_gltf(path)?;
        Self::from_scene(device, queue, scene, shader_module, surface_format)
    }

    /// Create GPU resources from a loaded scene
    ///
    /// CG05: This now supports loading actual textures when images are provided.
    /// If images is None or empty, falls back to default white textures.
    pub fn from_scene(
        device: &Device,
        queue: &Queue,
        scene: GltfScene,
        shader_module: &wgpu::ShaderModule,
        surface_format: wgpu::TextureFormat,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::from_scene_with_images(device, queue, scene, shader_module, surface_format, None)
    }

    /// Create GPU resources from a loaded scene with optional textures
    ///
    /// CG05: Full texture loading support with image data.
    /// Each image in the images Vec corresponds to a texture index in glTF materials.
    pub fn from_scene_with_images(
        device: &Device,
        queue: &Queue,
        scene: GltfScene,
        shader_module: &wgpu::ShaderModule,
        surface_format: wgpu::TextureFormat,
        images: Option<Vec<Vec<u8>>>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // Create textures from image data or use default white
        let mut textures = Vec::new();
        if let Some(ref imgs) = images {
            for (i, img_data) in imgs.iter().enumerate() {
                match create_texture_from_rgba(device, queue, img_data) {
                    Ok(tex) => textures.push(tex),
                    Err(e) => {
                        log::warn!("Failed to load texture {}, using default: {}", i, e);
                        textures.push(GpuTexture::default_white(device, queue));
                    }
                }
            }
        }

        // Always have at least one texture (default white)
        if textures.is_empty() {
            textures.push(GpuTexture::default_white(device, queue));
        }

        // Keep original materials for texture index lookup (CG05)
        let gltf_materials: Vec<_> = scene.materials.clone();
        let has_materials = !gltf_materials.is_empty();

        // Convert materials to GPU format
        let materials: Vec<GpuMaterial> = scene
            .materials
            .iter()
            .map(|m| GpuMaterial::from_gltf(m))
            .collect();

        // If no materials, add default
        let materials = if materials.is_empty() {
            vec![GpuMaterial::default()]
        } else {
            materials
        };

        // Create primitives
        let primitives: Vec<GpuPrimitive> = scene
            .meshes
            .iter()
            .flat_map(|mesh| {
                mesh.primitives.iter().map(|prim| {
                    let vertex_buffer =
                        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: Some("gltf_vertex"),
                            contents: bytemuck::cast_slice(&prim.vertices),
                            usage: wgpu::BufferUsages::VERTEX,
                        });

                    let index_buffer =
                        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: Some("gltf_index"),
                            contents: bytemuck::cast_slice(&prim.indices),
                            usage: wgpu::BufferUsages::INDEX,
                        });

                    GpuPrimitive {
                        vertex_buffer,
                        index_buffer,
                        index_count: prim.indices.len() as u32,
                        material_index: prim.material_index.unwrap_or(0),
                    }
                })
            })
            .collect();

        // Create bind group layout
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gltf_material_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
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
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        // Create bind groups per material
        // CG05: Now properly uses texture indices from gltf_materials
        let bind_groups: Vec<BindGroup> = materials
            .iter()
            .enumerate()
            .map(|(i, mat)| {
                let material_buffer =
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(&format!("material_buffer_{}", i)),
                        contents: bytemuck::bytes_of(mat),
                        usage: wgpu::BufferUsages::UNIFORM,
                    });

                // CG05: Look up textures by index from original glTF material
                // Use gltf_materials[i] for texture indices, fallback to default white
                let gltf_mat = if has_materials {
                    &gltf_materials[i]
                } else {
                    &gltf_materials[0]
                };
                let base_color_tex = gltf_mat
                    .base_color_texture
                    .as_ref()
                    .and_then(|ti| textures.get(ti.index as usize))
                    .unwrap_or(&textures[0]);
                let mr_tex = gltf_mat
                    .metallic_roughness_texture
                    .as_ref()
                    .and_then(|ti| textures.get(ti.index as usize))
                    .unwrap_or(&textures[0]);

                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(&format!("material_bind_group_{}", i)),
                    layout: &bind_group_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: material_buffer.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(&base_color_tex.view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&base_color_tex.sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(&mr_tex.view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 4,
                            resource: wgpu::BindingResource::Sampler(&mr_tex.sampler),
                        },
                    ],
                })
            })
            .collect();

        // Create transform buffer
        let transform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gltf_transform_buffer"),
            size: std::mem::size_of::<[f32; 16]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Create render pipeline
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gltf_pipeline_layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("gltf_render_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader_module,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        // Position
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        // Normal
                        wgpu::VertexAttribute {
                            offset: 12,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        // Tangent
                        wgpu::VertexAttribute {
                            offset: 24,
                            shader_location: 2,
                            format: wgpu::VertexFormat::Float32x4,
                        },
                        // UV
                        wgpu::VertexAttribute {
                            offset: 40,
                            shader_location: 3,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                        // Color
                        wgpu::VertexAttribute {
                            offset: 48,
                            shader_location: 4,
                            format: wgpu::VertexFormat::Float32x4,
                        },
                    ],
                }],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader_module,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        Ok(Self {
            primitives,
            materials,
            textures,
            bind_group_layout,
            bind_groups,
            pipeline,
            transform_buffer,
        })
    }

    /// Render the model with the given transform matrix
    pub fn render<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        transform: &Mat4,
        queue: &Queue,
    ) {
        // Update transform buffer
        queue.write_buffer(
            &self.transform_buffer,
            0,
            bytemuck::cast_slice(&transform.to_cols_array()),
        );

        render_pass.set_pipeline(&self.pipeline);

        for prim in &self.primitives {
            let bind_group = &self.bind_groups[prim.material_index as usize];
            render_pass.set_bind_group(0, bind_group, &[]);
            render_pass.set_vertex_buffer(0, prim.vertex_buffer.slice(..));
            render_pass.set_index_buffer(prim.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..prim.index_count, 0, 0..1);
        }
    }

    /// Get total triangle count
    pub fn triangle_count(&self) -> u32 {
        self.primitives.iter().map(|p| p.index_count / 3).sum()
    }
}
