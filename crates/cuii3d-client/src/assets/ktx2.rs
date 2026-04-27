//! KTX2 texture compression support
//!
//! Loads KTX2/Basis compressed textures for reduced memory usage.
//! KTX2 is the Khronos standard for GPU texture compression.

use std::collections::HashMap;

/// KTX2 texture data with proper mip level handling
#[derive(Debug)]
pub struct Ktx2Texture {
    pub levels: HashMap<u32, MipLevelData>,
    pub width: u32,
    pub height: u32,
    pub layers: u32,
    pub faces: u32,
    pub format: Ktx2Format,
}

/// Data for a single mip level
#[derive(Debug)]
pub struct MipLevelData {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// KTX2 texture format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ktx2Format {
    // ASTC formats
    Astc4x4Unorm,
    Astc5x5Unorm,
    Astc6x6Unorm,
    Astc8x8Unorm,
    Astc10x10Unorm,
    Astc12x12Unorm,
    // BC formats
    Bc1Unorm,
    Bc2Unorm,
    Bc3Unorm,
    Bc4Unorm,
    Bc5Unorm,
    Bc7Unorm,
    // ETC2 formats
    Etc2Rgb8Unorm,
    Etc2Rgb8a1Unorm,
    Etc2Rgba8Unorm,
    // Uncompressed
    Rgba8Unorm,
}

impl Ktx2Format {
    /// Convert to wgpu texture format
    pub fn to_wgpu_format(&self) -> Option<wgpu::TextureFormat> {
        match self {
            Ktx2Format::Bc1Unorm => Some(wgpu::TextureFormat::Bc1RgbaUnormSrgb),
            Ktx2Format::Bc2Unorm => Some(wgpu::TextureFormat::Bc2RgbaUnormSrgb),
            Ktx2Format::Bc3Unorm => Some(wgpu::TextureFormat::Bc3RgbaUnormSrgb),
            Ktx2Format::Bc4Unorm => Some(wgpu::TextureFormat::Bc4RUnorm),
            Ktx2Format::Bc5Unorm => Some(wgpu::TextureFormat::Bc5RgUnorm),
            Ktx2Format::Bc7Unorm => Some(wgpu::TextureFormat::Bc7RgbaUnormSrgb),
            Ktx2Format::Rgba8Unorm => Some(wgpu::TextureFormat::Rgba8UnormSrgb),
            // ASTC and ETC2 not directly supported by wgpu 0.20
            _ => None,
        }
    }
}

/// KTX2 file header magic bytes
const KTX2_MAGIC: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

/// Check if data is a valid KTX2 file
pub fn is_ktx2(data: &[u8]) -> bool {
    data.len() >= 12 && data[0..12] == KTX2_MAGIC
}

/// Calculate compressed block size for a given format
fn compressed_block_size(format: Ktx2Format) -> u32 {
    match format {
        Ktx2Format::Bc1Unorm | Ktx2Format::Bc4Unorm => 8, // 8 bytes per 4x4 block
        Ktx2Format::Bc2Unorm
        | Ktx2Format::Bc3Unorm
        | Ktx2Format::Bc5Unorm
        | Ktx2Format::Bc7Unorm => 16,
        Ktx2Format::Rgba8Unorm => 4, // 4 bytes per pixel
        _ => 16,                     // Default to BC7 size
    }
}

/// Calculate bytes per row for compressed formats (aligned to block size)
fn compressed_bytes_per_row(format: Ktx2Format, width: u32) -> u32 {
    let block_size = compressed_block_size(format);
    if format == Ktx2Format::Rgba8Unorm {
        width * block_size
    } else {
        ((width + 3) / 4) * block_size
    }
}

/// Parse a KTX2 file into texture data with proper mip level handling
pub fn parse_ktx2(data: &[u8]) -> Result<Ktx2Texture, String> {
    if !is_ktx2(data) {
        return Err("Invalid KTX2 magic".to_string());
    }

    // KTX2 header is 68 bytes after magic
    if data.len() < 68 {
        return Err("KTX2 data too short".to_string());
    }

    // Parse header fields (little-endian u32 values)
    let vk_format = u32::from_le_bytes([data[16], data[17], data[18], data[19]]);
    let _type_size = u32::from_le_bytes([data[20], data[21], data[22], data[23]]);
    let pixel_width = u32::from_le_bytes([data[24], data[25], data[26], data[27]]);
    let pixel_height = u32::from_le_bytes([data[28], data[29], data[30], data[31]]);
    let _pixel_depth = u32::from_le_bytes([data[32], data[33], data[34], data[35]]);
    let layer_count = u32::from_le_bytes([data[36], data[37], data[38], data[39]]);
    let face_count = u32::from_le_bytes([data[40], data[41], data[42], data[43]]);
    let level_count = u32::from_le_bytes([data[44], data[45], data[46], data[47]]);

    let format = vk_format_to_ktx2(vk_format);

    // Parse supercompression global data (if present, skip it)
    // KTX2 spec: after 68-byte header, may have supercompression global data
    let offset = 68;

    // Parse level indexes - each level has offset and size
    let mut levels = HashMap::new();
    let mut prev_offset = offset;

    for level in 0..level_count {
        let level_data_offset = offset + (level * 8) as usize;
        if level_data_offset + 8 > data.len() {
            return Err(format!("Invalid level {} data offset", level));
        }

        let level_offset = u64::from_le_bytes([
            data[level_data_offset],
            data[level_data_offset + 1],
            data[level_data_offset + 2],
            data[level_data_offset + 3],
            data[level_data_offset + 4],
            data[level_data_offset + 5],
            data[level_data_offset + 6],
            data[level_data_offset + 7],
        ]);

        // Calculate mip dimensions
        let mip_width = (pixel_width >> level).max(1);
        let mip_height = (pixel_height >> level).max(1);

        // Calculate size for this mip level (compressed)
        let bpr = compressed_bytes_per_row(format, mip_height);
        let mip_rows = ((mip_height + 3) / 4).max(1);
        let _mip_size =
            bpr * mip_rows * ((pixel_width >> level).max(1) / 4).max(1) * layer_count * face_count;

        let start = prev_offset;
        let end = (level_offset as usize).min(data.len());
        let level_data = if end > start {
            data[start..end].to_vec()
        } else {
            Vec::new()
        };

        levels.insert(
            level,
            MipLevelData {
                data: level_data,
                width: mip_width,
                height: mip_height,
            },
        );

        prev_offset = (level_offset as usize).min(data.len());
    }

    Ok(Ktx2Texture {
        levels,
        width: pixel_width,
        height: if pixel_height > 0 { pixel_height } else { 1 },
        layers: if layer_count > 0 { layer_count + 1 } else { 1 },
        faces: face_count,
        format,
    })
}

/// Convert Vulkan format to KTX2 format
fn vk_format_to_ktx2(vk_format: u32) -> Ktx2Format {
    match vk_format {
        139 => Ktx2Format::Bc1Unorm,  // VK_FORMAT_BC1_RGBA_UNORM_BLOCK
        141 => Ktx2Format::Bc2Unorm,  // VK_FORMAT_BC2_UNORM_BLOCK
        143 => Ktx2Format::Bc3Unorm,  // VK_FORMAT_BC3_UNORM_BLOCK
        145 => Ktx2Format::Bc4Unorm,  // VK_FORMAT_BC4_UNORM_BLOCK
        147 => Ktx2Format::Bc5Unorm,  // VK_FORMAT_BC5_UNORM_BLOCK
        151 => Ktx2Format::Bc7Unorm,  // VK_FORMAT_BC7_UNORM_BLOCK
        37 => Ktx2Format::Rgba8Unorm, // VK_FORMAT_R8G8B8A8_UNORM
        _ => Ktx2Format::Rgba8Unorm,  // Default fallback
    }
}

/// Create a wgpu texture from KTX2 data with proper mip level handling
pub fn create_wgpu_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ktx2: &Ktx2Texture,
    label: &str,
) -> Option<wgpu::Texture> {
    let format = ktx2.format.to_wgpu_format()?;
    let mip_level_count = ktx2.levels.len() as u32;

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: ktx2.width,
            height: ktx2.height,
            depth_or_array_layers: ktx2.layers * ktx2.faces,
        },
        mip_level_count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    // Write each mip level to the texture
    for (level, mip_data) in &ktx2.levels {
        let bytes_per_row = compressed_bytes_per_row(ktx2.format, mip_data.width);

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: *level,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &mip_data.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: mip_data.width,
                height: mip_data.height,
                depth_or_array_layers: ktx2.layers * ktx2.faces,
            },
        );
    }

    Some(texture)
}
