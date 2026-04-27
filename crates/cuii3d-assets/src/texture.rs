//! Texture loading and sampling for RustEngine
//!
//! Provides functionality to load PNG/JPG textures from disk,
//! create wgpu textures with mipmaps, and implement texture samplers.

use image::DynamicImage;
use std::path::Path;
use std::sync::Arc;
use wgpu::{util::DeviceExt, Device, Extent3d, Queue, Sampler, Texture, TextureAspect, TextureFormat, TextureView};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    Nearest,
    Linear,
    Trilinear,
}

impl FilterMode {
    pub fn to_wgpu_min(&self) -> wgpu::FilterMode {
        match self {
            FilterMode::Nearest => wgpu::FilterMode::Nearest,
            FilterMode::Linear | FilterMode::Trilinear => wgpu::FilterMode::Linear,
        }
    }

    pub fn to_wgpu_mag(&self) -> wgpu::FilterMode {
        match self {
            FilterMode::Nearest => wgpu::FilterMode::Nearest,
            FilterMode::Linear | FilterMode::Trilinear => wgpu::FilterMode::Linear,
        }
    }

    pub fn mipmap_enabled(&self) -> bool {
        matches!(self, FilterMode::Trilinear)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressMode {
    Repeat,
    Clamp,
    Mirror,
}

impl AddressMode {
    pub fn to_wgpu(&self) -> wgpu::AddressMode {
        match self {
            AddressMode::Repeat => wgpu::AddressMode::Repeat,
            AddressMode::Clamp => wgpu::AddressMode::ClampToEdge,
            AddressMode::Mirror => wgpu::AddressMode::MirrorRepeat,
        }
    }
}

pub struct TextureInfo {
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub mip_level_count: u32,
}

pub struct LoadedTexture {
    pub texture: Texture,
    pub view: TextureView,
    pub sampler: Sampler,
    pub info: TextureInfo,
}

impl From<LoadedTexture> for Arc<Texture> {
    fn from(lt: LoadedTexture) -> Self {
        Arc::new(lt.texture)
    }
}

pub struct TextureSamplerConfig {
    pub filter: FilterMode,
    pub address_mode: AddressMode,
    pub anisotropy: u16,
}

impl Default for TextureSamplerConfig {
    fn default() -> Self {
        Self {
            filter: FilterMode::Linear,
            address_mode: AddressMode::Repeat,
            anisotropy: 16,
        }
    }
}

pub fn load_image_from_file<P: AsRef<Path>>(path: P) -> Result<DynamicImage, TextureError> {
    image::open(path).map_err(|e| TextureError::ImageLoadError(e.to_string()))
}

pub fn load_image_from_bytes(data: &[u8]) -> Result<DynamicImage, TextureError> {
    image::load_from_memory(data).map_err(|e| TextureError::ImageLoadError(e.to_string()))
}

fn calculate_mip_level_count(width: u32, height: u32) -> u32 {
    let max_dim = width.max(height);
    (max_dim.ilog2() + 1).max(1)
}

pub fn create_texture(
    device: &Device,
    queue: &Queue,
    image: &DynamicImage,
    generate_mipmaps: bool,
) -> Result<Texture, TextureError> {
    let width = image.width();
    let height = image.height();
    let rgba = image.to_rgba8();

    let mip_level_count = if generate_mipmaps {
        calculate_mip_level_count(width, height)
    } else {
        1
    };

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Texture"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        rgba.as_raw(),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4 * width),
            rows_per_image: Some(height),
        },
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );

    if generate_mipmaps && mip_level_count > 1 {
        generate_mipmaps_on_gpu(device, queue, &texture, width, height, mip_level_count);
    }

    Ok(texture)
}

fn generate_mipmaps_on_gpu(
    _device: &Device,
    queue: &Queue,
    texture: &Texture,
    width: u32,
    height: u32,
    mip_level_count: u32,
) {
    let mut current_width = width;
    let mut current_height = height;
    let mut mip_data = image::RgbaImage::new(width, height);

    for mip_level in 1..mip_level_count {
        let _prev_width = current_width;
        let _prev_height = current_height;

        current_width = (current_width / 2).max(1);
        current_height = (current_height / 2).max(1);

        let mip_image = image::imageops::resize(
            &mip_data,
            current_width,
            current_height,
            image::imageops::FilterType::Lanczos3,
        );

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: wgpu::Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            mip_image.as_raw(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * current_width),
                rows_per_image: Some(current_height),
            },
            Extent3d {
                width: current_width,
                height: current_height,
                depth_or_array_layers: 1,
            },
        );

        mip_data = mip_image;
    }
}

pub fn create_texture_view(texture: &Texture) -> TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("Texture View"),
        format: Some(TextureFormat::Rgba8UnormSrgb),
        dimension: Some(wgpu::TextureViewDimension::D2),
        aspect: TextureAspect::All,
        base_mip_level: 0,
        mip_level_count: None,
        base_array_layer: 0,
        array_layer_count: None,
        usage: Some(wgpu::TextureUsages::TEXTURE_BINDING),
    })
}

pub fn create_sampler(device: &Device, config: &TextureSamplerConfig) -> Sampler {
    let mipmap_filter = match config.filter {
        FilterMode::Nearest => wgpu::MipmapFilterMode::Nearest,
        FilterMode::Linear => wgpu::MipmapFilterMode::Linear,
        FilterMode::Trilinear => wgpu::MipmapFilterMode::Linear,
    };

    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("Texture Sampler"),
        address_mode_u: config.address_mode.to_wgpu(),
        address_mode_v: config.address_mode.to_wgpu(),
        address_mode_w: config.address_mode.to_wgpu(),
        mag_filter: config.filter.to_wgpu_mag(),
        min_filter: config.filter.to_wgpu_min(),
        mipmap_filter,
        lod_min_clamp: 0.0,
        lod_max_clamp: 100.0,
        anisotropy_clamp: config.anisotropy,
        border_color: None,
        compare: None,
    })
}

pub fn load_texture_with_limit(
    device: &Device,
    queue: &Queue,
    path: &str,
    sampler_config: Option<TextureSamplerConfig>,
    max_dim: Option<u32>,
) -> Result<LoadedTexture, TextureError> {
    let mut image = load_image_from_file(path)?;

    if let Some(limit) = max_dim {
        let (w, h) = (image.width(), image.height());
        if w > limit || h > limit {
            let scale = limit as f32 / w.max(h) as f32;
            image = image.resize(
                (w as f32 * scale) as u32,
                (h as f32 * scale) as u32,
                image::imageops::FilterType::Lanczos3,
            );
        }
    }

    let info = TextureInfo {
        width: image.width(),
        height: image.height(),
        format: TextureFormat::Rgba8UnormSrgb,
        mip_level_count: calculate_mip_level_count(image.width(), image.height()),
    };

    let config = sampler_config.unwrap_or_default();
    let generate_mipmaps = config.filter.mipmap_enabled();

    let texture = create_texture(device, queue, &image, generate_mipmaps)?;
    let view = create_texture_view(&texture);
    let sampler = create_sampler(device, &config);

    Ok(LoadedTexture {
        texture,
        view,
        sampler,
        info,
    })
}

pub fn load_texture(
    device: &Device,
    queue: &Queue,
    path: &str,
    sampler_config: Option<TextureSamplerConfig>,
) -> Result<LoadedTexture, TextureError> {
    load_texture_with_limit(device, queue, path, sampler_config, None)
}

pub fn create_placeholder_texture(
    device: &Device,
    queue: &Queue,
) -> Result<LoadedTexture, TextureError> {
    let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([128, 128, 128, 255]));
    let dynamic_image = DynamicImage::ImageRgba8(image);

    let texture = create_texture(device, queue, &dynamic_image, false)?;
    let view = create_texture_view(&texture);
    let sampler = create_sampler(device, &TextureSamplerConfig::default());

    Ok(LoadedTexture {
        texture,
        view,
        sampler,
        info: TextureInfo {
            width: 1,
            height: 1,
            format: TextureFormat::Rgba8UnormSrgb,
            mip_level_count: 1,
        },
    })
}

#[derive(Debug, thiserror::Error)]
pub enum TextureError {
    #[error("Failed to load image: {0}")]
    ImageLoadError(String),
    #[error("Texture dimension zero or too large")]
    InvalidDimension,
}

pub const ANISOTROPIC_16_SAMPLER: TextureSamplerConfig = TextureSamplerConfig {
    filter: FilterMode::Trilinear,
    address_mode: AddressMode::Repeat,
    anisotropy: 16,
};

pub const LINEAR_CLAMP_SAMPLER: TextureSamplerConfig = TextureSamplerConfig {
    filter: FilterMode::Linear,
    address_mode: AddressMode::Clamp,
    anisotropy: 1,
};

pub const NEAREST_SAMPLER: TextureSamplerConfig = TextureSamplerConfig {
    filter: FilterMode::Nearest,
    address_mode: AddressMode::Repeat,
    anisotropy: 1,
};

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct MlpUniforms {
    pub width: u32,
    pub height: u32,
    pub input_channels: u32,
    pub output_channels: u32,
    pub hidden_dim: u32,
    pub layer_count: u32,
    pub use_stochastic: u32,
    pub _padding: u32,
}

pub fn load_ntc_material(
    device: &Device,
    queue: &Queue,
    loader: &mut crate::ntc::NtcLoader,
    path: &str,
) -> Result<Arc<Texture>, Box<dyn std::error::Error>> {
    if let Some(texture) = loader.get_gpu_texture(path) {
        return Ok(texture);
    }

    let bundle = loader.load(path)?;

    let latent_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("ntc_latent_buffer"),
        contents: bytemuck::cast_slice(&bundle.latent_tensor),
        usage: wgpu::BufferUsages::STORAGE,
    });

    let weights_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("ntc_weights_buffer"),
        contents: bytemuck::cast_slice(&bundle.weights),
        usage: wgpu::BufferUsages::STORAGE,
    });

    let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ntc_output_buffer"),
        size: (bundle.output_size() * 4) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    let uniforms = MlpUniforms {
        width: bundle.width,
        height: bundle.height,
        input_channels: 16,
        output_channels: bundle.channels,
        hidden_dim: bundle.mlp_hidden_dim,
        layer_count: bundle.mlp_layers,
        use_stochastic: 0,
        _padding: 0,
    };

    let uniforms_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("ntc_uniforms_buffer"),
        contents: bytemuck::cast_slice(&[uniforms]),
        usage: wgpu::BufferUsages::UNIFORM,
    });

    let decoder = crate::mlp_decoder::MlpDecoder::new(
        device,
        &bundle,
        &latent_buffer,
        &weights_buffer,
        &output_buffer,
        &uniforms_buffer,
    );

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ntc_decoded_texture"),
        size: wgpu::Extent3d {
            width: bundle.width,
            height: bundle.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("ntc_decode_encoder"),
    });

    decoder.decode(&mut encoder, &bundle);

    encoder.copy_buffer_to_texture(
        wgpu::TexelCopyBufferInfo {
            buffer: &output_buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bundle.width * bundle.channels * 4),
                rows_per_image: Some(bundle.height),
            },
        },
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::Extent3d {
            width: bundle.width,
            height: bundle.height,
            depth_or_array_layers: 1,
        },
    );

    queue.submit(std::iter::once(encoder.finish()));

    let texture = Arc::new(texture);
    loader.insert_gpu_texture(path.to_string(), texture.clone());

    Ok(texture)
}
