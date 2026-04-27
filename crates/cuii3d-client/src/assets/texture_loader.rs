//! Texture loading from glTF image references

use cuii3d_assets::mlp_decoder::MlpDecoder;
use cuii3d_assets::ntc::NtcLoader;
use std::path::Path;
use std::sync::Arc;
use wgpu::{util::DeviceExt, TextureView};

/// Holds raw texture data and metadata.
///
/// Contains the pixel bytes, dimensions, and format of a loaded texture.
///
/// # Examples
///
/// ```rust
/// let texture = load_texture("path/to/img.png").unwrap();
/// println!("Width: {}, Height: {}", texture.width, texture.height);
/// ```
///
/// # Errors
///
/// This type does not perform any fallible operations.
///
/// # Panics
///
/// This type does not panic.
///
/// # Safety
///
/// This type is safe to use.
#[derive(Debug)]
pub struct LoadedTexture {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
}

/// Supported internal texture formats.
///
/// Specifies the pixel layout of the texture data.
///
/// # Examples
///
/// ```rust
/// let format = TextureFormat::Rgba8;
/// ```
///
/// # Errors
///
/// This type does not perform any fallible operations.
///
/// # Panics
///
/// This type does not panic.
///
/// # Safety
///
/// This type is safe to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    Rgba8,
    Rgb8,
    Rgba16Float,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct MlpUniforms {
    width: u32,
    height: u32,
    input_channels: u32,
    output_channels: u32,
    hidden_dim: u32,
    layer_count: u32,
    use_stochastic: u32,
    _padding: u32,
}

/// Decodes an NTC bundle into a GPU texture.
///
/// Loads latent tensors and MLP weights from an NTC bundle, executes the MLP decoder on the GPU,
/// and uploads the result to a `wgpu::Texture` in `Rgba32Float` format.
///
/// # Examples
///
/// ```rust
/// let texture = load_ntc_material(&device, &queue, &mut loader, "material.ntc").unwrap();
/// ```
///
/// # Errors
///
/// Returns an error if the NTC bundle cannot be loaded or if GPU resource creation fails.
///
/// # Panics
///
/// This function does not panic.
///
/// # Safety
///
/// This function is safe.
pub fn load_ntc_material(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    loader: &mut NtcLoader,
    path: &str,
) -> Result<Arc<TextureView>, Box<dyn std::error::Error>> {
    if let Some(texture) = loader.get_gpu_texture(path) {
        return Ok(Arc::new(texture.create_view(&wgpu::TextureViewDescriptor::default())));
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

    let decoder = MlpDecoder::new(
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

    let view = Arc::new(texture.create_view(&wgpu::TextureViewDescriptor::default()));
    loader.insert_gpu_texture(path.to_string(), Arc::new(texture));

    Ok(view)
}

/// Loads a texture from a file path.
///
/// Opens an image from the specified path and converts it to RGBA8 format.
///
/// # Examples
///
/// ```rust
/// let texture = load_texture("assets/tex.png").unwrap();
/// ```
///
/// # Errors
///
/// Returns `image::ImageError` if the file cannot be opened or decoded.
///
/// # Panics
///
/// This function does not panic.
///
/// # Safety
///
/// This function is safe.
pub fn load_texture<P: AsRef<Path>>(path: P) -> Result<LoadedTexture, image::ImageError> {
    let img = image::open(path)?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();

    Ok(LoadedTexture {
        data: rgba.into_raw(),
        width,
        height,
        format: TextureFormat::Rgba8,
    })
}

/// Loads a texture from raw bytes.
///
/// Decodes an image from a byte slice and converts it to RGBA8 format.
///
/// # Examples
///
/// ```rust
/// let texture = load_texture_from_bytes(&bytes).unwrap();
/// ```
///
/// # Errors
///
/// Returns `image::ImageError` if the bytes cannot be decoded.
///
/// # Panics
///
/// This function does not panic.
///
/// # Safety
///
/// This function is safe.
pub fn load_texture_from_bytes(bytes: &[u8]) -> Result<LoadedTexture, image::ImageError> {
    let img = image::load_from_memory(bytes)?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();

    Ok(LoadedTexture {
        data: rgba.into_raw(),
        width,
        height,
        format: TextureFormat::Rgba8,
    })
}

/// Loads an HDR texture in RGBA16Float format.
///
/// Decodes Radiance (.hdr) or OpenEXR files, converting f32 samples to f16 half-precision
/// bytes for direct upload to `wgpu::TextureFormat::Rgba16Float`.
///
/// # Examples
///
/// ```rust
/// let texture = load_hdr_texture("env.hdr").unwrap();
/// ```
///
/// # Errors
///
/// Returns `image::ImageError` if the file cannot be opened or decoded.
///
/// # Panics
///
/// This function does not panic.
///
/// # Safety
///
/// This function is safe.
pub fn load_hdr_texture<P: AsRef<Path>>(path: P) -> Result<LoadedTexture, image::ImageError> {
    let img = image::open(path)?;
    // to_rgba32f() gives [f32; 4] per pixel regardless of source depth
    let rgba32 = img.to_rgba32f();
    let (width, height) = rgba32.dimensions();

    // Convert f32 → f16 (2 bytes each), 4 channels = 8 bytes/pixel
    let mut f16_bytes: Vec<u8> = Vec::with_capacity((width * height * 8) as usize);
    for pixel in rgba32.pixels() {
        for &channel in &pixel.0 {
            let h = f32_to_f16(channel);
            f16_bytes.extend_from_slice(&h.to_le_bytes());
        }
    }

    Ok(LoadedTexture {
        data: f16_bytes,
        width,
        height,
        format: TextureFormat::Rgba16Float,
    })
}

/// Convert a 32-bit float to a 16-bit half-precision float (IEEE 754-2008).
/// Handles ±inf, NaN, subnormals, and zero correctly.
fn f32_to_f16(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = (bits >> 16) & 0x8000;
    let exponent = ((bits >> 23) & 0xFF) as i32;
    let mantissa = bits & 0x007F_FFFF;

    if exponent == 0xFF {
        // NaN or Inf
        return (sign | 0x7C00 | if mantissa != 0 { 0x0200 } else { 0 }) as u16;
    }

    let exp16 = exponent - 127 + 15;

    if exp16 >= 31 {
        // Overflow → Inf
        return (sign | 0x7C00) as u16;
    }

    if exp16 <= 0 {
        // Underflow → subnormal or zero
        if exp16 < -10 {
            return sign as u16;
        }
        let m = (mantissa | 0x0080_0000) >> (1 - exp16);
        return (sign | (m >> 13)) as u16;
    }

    (sign | ((exp16 as u32) << 10) | (mantissa >> 13)) as u16
}
// Rust guideline compliant 2026-02-21
