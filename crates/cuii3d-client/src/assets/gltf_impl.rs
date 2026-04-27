//! glTF 2.0 loader implementation
//!
//! Parses .gltf and .glb files into GltfScene data structures.
//! Uses the `gltf` crate for JSON parsing and buffer access.

use glam::Mat4;
use gltf::{mesh::Mode, Gltf};
use std::fs;
use std::path::Path;

use super::gltf_loader::*;

/// Error types for glTF loading
#[derive(Debug, thiserror::Error)]
pub enum GltfError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("glTF parse error: {0}")]
    Parse(#[from] gltf::Error),

    #[error("Unsupported primitive mode: {0:?}")]
    UnsupportedMode(Mode),

    #[error("Missing vertex positions")]
    MissingPositions,

    #[error("Image load error: {0}")]
    Image(String),
}

/// Load a glTF scene from a file path
///
/// Supports both .gltf (JSON + external .bin) and .glb (binary) formats.
/// Does NOT automatically load textures - use `load_gltf_with_textures` for that.
pub fn load_gltf<P: AsRef<Path>>(path: P) -> Result<GltfScene, GltfError> {
    let path = path.as_ref();
    let file = fs::File::open(path)?;
    let gltf = Gltf::from_reader(file)?;
    load_gltf_from_gltf(&gltf, path)
}

/// P07: Reuse parsed Gltf object to avoid double-parsing
pub fn load_gltf_from_gltf<P: AsRef<Path>>(gltf: &Gltf, path: P) -> Result<GltfScene, GltfError> {
    let path = path.as_ref();

    // B18/CG05: Pre-load all buffer blobs so the reader closure can access them.
    // The gltf crate's `Source::Bin` refers to the embedded GLB binary chunk;
    // `Source::Uri` points to external .bin files. Both must be resolved here
    // or every `reader()` call returns None and all vertex data is lost.
    let parent = path.parent().unwrap_or(Path::new("."));
    let mut buffer_data: Vec<Vec<u8>> = Vec::new();
    for buffer in gltf.buffers() {
        let data = match buffer.source() {
            gltf::buffer::Source::Bin => {
                // Embedded GLB blob — re-open the file to extract it
                let bytes = fs::read(path)?;
                // GLB layout: 12-byte header, JSON chunk, then optional BIN chunk
                // Find the BIN chunk (type 0x004E4942)
                extract_glb_bin_chunk(&bytes)
                    .ok_or_else(|| GltfError::Parse(gltf::Error::MissingBlob))?
            }
            gltf::buffer::Source::Uri(uri) => {
                if let Some(base64_data) = uri
                    .strip_prefix("data:application/octet-stream;base64,")
                    .or_else(|| uri.strip_prefix("data:application/gltf-buffer;base64,"))
                {
                    use std::io::Read;
                    let mut decoder = base64_decoder(base64_data.as_bytes());
                    let mut buf = Vec::new();
                    decoder
                        .read_to_end(&mut buf)
                        .map_err(|e| GltfError::Io(e))?;
                    buf
                } else {
                    let bin_path = parent.join(uri);
                    fs::read(&bin_path)?
                }
            }
        };
        buffer_data.push(data);
    }

    let mut scene = GltfScene::new();

    // Load materials
    for material in gltf.materials() {
        scene.materials.push(parse_material(&material));
    }

    // If no materials defined, add a default one
    if scene.materials.is_empty() {
        scene.materials.push(GltfMaterial::default());
    }

    // Load meshes and primitives
    for mesh in gltf.meshes() {
        let mut primitives = Vec::new();

        for primitive in mesh.primitives() {
            // Only support triangle-based primitives for now
            let mode = primitive.mode();
            if !matches!(mode, Mode::Triangles | Mode::TriangleStrip) {
                log::warn!("Skipping primitive with unsupported mode: {:?}", mode);
                continue;
            }

            let reader =
                primitive.reader(|buffer| buffer_data.get(buffer.index()).map(|v| v.as_slice()));

            // Extract vertex positions (required)
            let positions: Vec<[f32; 3]> = reader
                .read_positions()
                .ok_or(GltfError::MissingPositions)?
                .map(|p| [p[0], p[1], p[2]])
                .collect();

            let vertex_count = positions.len();

            // Extract normals (optional, default to [0,1,0])
            let normals: Vec<[f32; 3]> = reader
                .read_normals()
                .map(|n| n.map(|n| [n[0], n[1], n[2]]).collect())
                .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; vertex_count]);

            // Extract tangents (optional, default to [1,0,0,1])
            let tangents: Vec<[f32; 4]> = reader
                .read_tangents()
                .map(|t| t.map(|t| [t[0], t[1], t[2], t[3]]).collect())
                .unwrap_or_else(|| vec![[1.0, 0.0, 0.0, 1.0]; vertex_count]);

            // Extract UVs (optional, default to [0,0])
            let uvs: Vec<[f32; 2]> = reader
                .read_tex_coords(0)
                .map(|uv| uv.into_f32().map(|uv| [uv[0], uv[1]]).collect())
                .unwrap_or_else(|| vec![[0.0, 0.0]; vertex_count]);

            // Extract vertex colors (optional, default to white)
            let colors: Vec<[f32; 4]> = reader
                .read_colors(0)
                .map(|c| {
                    c.into_rgba_f32()
                        .map(|c| [c[0], c[1], c[2], c[3]])
                        .collect()
                })
                .unwrap_or_else(|| vec![[1.0, 1.0, 1.0, 1.0]; vertex_count]);

            // Build vertex array
            let vertices: Vec<Vertex> = (0..vertex_count)
                .map(|i| Vertex {
                    position: positions[i],
                    normal: normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]),
                    tangent: tangents.get(i).copied().unwrap_or([1.0, 0.0, 0.0, 1.0]),
                    uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
                    color: colors.get(i).copied().unwrap_or([1.0, 1.0, 1.0, 1.0]),
                })
                .collect();

            // Extract indices (optional, generate if missing)
            let indices: Vec<u32> = reader
                .read_indices()
                .map(|i| i.into_u32().collect())
                .unwrap_or_else(|| (0..vertex_count as u32).collect());

            let material_index = primitive.material().index().map(|m| m as u32);

            primitives.push(GltfPrimitive {
                vertices,
                indices,
                material_index,
                mode: match mode {
                    Mode::Triangles => PrimitiveMode::Triangles,
                    Mode::TriangleStrip => PrimitiveMode::TriangleStrip,
                    _ => PrimitiveMode::Triangles,
                },
            });
        }

        if !primitives.is_empty() {
            scene.meshes.push(GltfMesh {
                name: mesh.name().unwrap_or("unnamed").to_string(),
                primitives,
                node_index: None,
            });
        }
    }

    // CG06: Load KHR_lights_punctual lights
    if let Some(lights_iter) = gltf.lights() {
        for light in lights_iter {
            scene.lights.push(parse_gltf_light(&light));
        }
    }

    // Build node hierarchy
    for node in gltf.nodes() {
        let transform = node.transform().matrix();
        let mesh_index = node.mesh().map(|m| m.index() as u32);

        // CG06: Check for light extension on node
        let light_index = node.light().map(|l| l.index() as u32);

        scene.nodes.push(GltfNode {
            name: node.name().unwrap_or("unnamed").to_string(),
            mesh_index,
            children: node.children().map(|c| c.index() as u32).collect(),
            parent: None, // Will be filled in post-process
            transform: Mat4::from_cols_array_2d(&transform),
            camera_index: node.camera().map(|c| c.index() as u32),
            light_index,
        });
    }

    // Fill in parent references
    let children_refs: Vec<(usize, Vec<u32>)> = scene
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (i, node.children.clone()))
        .collect();

    for (i, children) in children_refs {
        for &child_idx in &children {
            if let Some(child) = scene.nodes.get_mut(child_idx as usize) {
                child.parent = Some(i as u32);
            }
        }
    }

    // Set default scene
    if let Some(default_scene) = gltf.default_scene() {
        scene.default_scene = default_scene.index() as u32;
    }

    log::info!(
        "Loaded glTF: {} meshes, {} materials, {} nodes, {} vertices, {} indices",
        scene.meshes.len(),
        scene.materials.len(),
        scene.nodes.len(),
        scene.total_vertices(),
        scene.total_indices()
    );

    Ok(scene)
}

/// Load a glTF scene with textures
///
/// This loads the glTF file and decodes all referenced images.
/// Returns the scene along with raw image data (RGBA8).
pub fn load_gltf_with_textures<P: AsRef<Path>>(
    path: P,
) -> Result<(GltfScene, Vec<Vec<u8>>), GltfError> {
    let path = path.as_ref();
    let parent = path.parent().unwrap_or(Path::new(""));

    // P07: Parse glTF only once and reuse the object
    let file = fs::File::open(path)?;
    let gltf = Gltf::from_reader(file)?;
    let scene = load_gltf_from_gltf(&gltf, path)?;

    // Load images
    let mut images = Vec::new();
    for image in gltf.images() {
        match image.source() {
            gltf::image::Source::Uri { uri, .. } => {
                if let Some(data_uri) = uri.strip_prefix("data:") {
                    // Handle base64 embedded images
                    if let Some(comma_pos) = data_uri.find(',') {
                        let base64_data = &data_uri[comma_pos + 1..];
                        let decoded = base64::Engine::decode(
                            &base64::engine::general_purpose::STANDARD,
                            base64_data,
                        )
                        .map_err(|e| GltfError::Image(e.to_string()))?;
                        let img = image::load_from_memory(&decoded)
                            .map_err(|e| GltfError::Image(e.to_string()))?;
                        images.push(img.to_rgba8().into_raw());
                    }
                } else {
                    // External image file
                    let img_path = parent.join(uri);
                    let img =
                        image::open(&img_path).map_err(|e| GltfError::Image(e.to_string()))?;
                    images.push(img.to_rgba8().into_raw());
                }
            }
            gltf::image::Source::View { view, .. } => {
                // Image from buffer view
                let buffer = view.buffer();
                let data = match buffer.source() {
                    gltf::buffer::Source::Uri(uri) => {
                        if let Some(data_uri) = uri.strip_prefix("data:") {
                            if let Some(comma_pos) = data_uri.find(',') {
                                let base64_data = &data_uri[comma_pos + 1..];
                                base64::Engine::decode(
                                    &base64::engine::general_purpose::STANDARD,
                                    base64_data,
                                )
                                .map_err(|e| GltfError::Image(e.to_string()))?
                            } else {
                                Vec::new()
                            }
                        } else {
                            let buf_path = parent.join(uri);
                            fs::read(&buf_path).map_err(|e| GltfError::Image(e.to_string()))?
                        }
                    }
                    gltf::buffer::Source::Bin => {
                        // Buffer data is loaded by gltf import feature
                        Vec::new()
                    }
                };

                let start = view.offset();
                let length = view.length();
                let img_data = &data[start..start + length];

                let img = image::load_from_memory(img_data)
                    .map_err(|e| GltfError::Image(e.to_string()))?;
                images.push(img.to_rgba8().into_raw());
            }
        }
    }

    Ok((scene, images))
}

/// Parse a glTF material into our GltfMaterial struct
fn parse_material(material: &gltf::Material) -> GltfMaterial {
    let pbr = material.pbr_metallic_roughness();

    let base_color_texture = pbr.base_color_texture().map(|info| TextureInfo {
        index: info.texture().index() as u32,
        tex_coord: info.tex_coord() as u32,
        scale: 1.0,
    });

    let metallic_roughness_texture = pbr.metallic_roughness_texture().map(|info| TextureInfo {
        index: info.texture().index() as u32,
        tex_coord: info.tex_coord() as u32,
        scale: 1.0,
    });

    let normal_texture = material.normal_texture().map(|info| NormalTextureInfo {
        index: info.texture().index() as u32,
        tex_coord: info.tex_coord() as u32,
        scale: info.scale(),
    });

    let occlusion_texture = material.occlusion_texture().map(|info| TextureInfo {
        index: info.texture().index() as u32,
        tex_coord: info.tex_coord() as u32,
        scale: 1.0,
    });

    let emissive_texture = material.emissive_texture().map(|info| TextureInfo {
        index: info.texture().index() as u32,
        tex_coord: info.tex_coord() as u32,
        scale: 1.0,
    });

    let alpha_mode = match material.alpha_mode() {
        gltf::material::AlphaMode::Opaque => AlphaMode::Opaque,
        gltf::material::AlphaMode::Mask => AlphaMode::Mask(material.alpha_cutoff().unwrap_or(0.5)),
        gltf::material::AlphaMode::Blend => AlphaMode::Blend,
    };

    GltfMaterial {
        name: material.name().unwrap_or("unnamed").to_string(),
        base_color: pbr.base_color_factor(),
        metallic_factor: pbr.metallic_factor(),
        roughness_factor: pbr.roughness_factor(),
        emissive_factor: material.emissive_factor(),
        alpha_mode,
        double_sided: material.double_sided(),
        alpha_cutoff: material.alpha_cutoff().unwrap_or(0.5),
        base_color_texture,
        metallic_roughness_texture,
        normal_texture,
        occlusion_texture,
        emissive_texture,
    }
}

/// CG06: Parse a KHR_lights_punctual light from gltf crate Light
fn parse_gltf_light(light: &gltf::khr_lights_punctual::Light) -> GltfLight {
    let name = light.name().unwrap_or("unnamed").to_string();

    let (light_type, spot_outer_cone, spot_inner_cone) = match light.kind() {
        gltf::khr_lights_punctual::Kind::Directional => (GltfLightType::Directional, None, None),
        gltf::khr_lights_punctual::Kind::Point => (GltfLightType::Point, None, None),
        gltf::khr_lights_punctual::Kind::Spot {
            inner_cone_angle,
            outer_cone_angle,
        } => (
            GltfLightType::Spot,
            Some(outer_cone_angle),
            Some(inner_cone_angle),
        ),
    };

    let color = light.color();
    let intensity = light.intensity();
    let range = light.range();

    GltfLight {
        name,
        light_type,
        color,
        intensity,
        range,
        spot_outer_cone,
        spot_inner_cone,
    }
}

// ─── GLB binary chunk extraction ────────────────────────────────────────────

/// Extract the BIN chunk payload from a GLB file byte slice.
///
/// GLB format (little-endian):
///   [0..4]   magic 0x46546C67 ("glTF")
///   [4..8]   version (must be 2)
///   [8..12]  total length
///   Chunks follow: [length u32][type u32][data...]
///   Chunk type 0x4E4F534A = JSON, 0x004E4942 = BIN
fn extract_glb_bin_chunk(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 12 {
        return None;
    }
    // Verify magic
    if &bytes[0..4] != b"glTF" {
        return None;
    }
    let mut offset = 12usize;
    while offset + 8 <= bytes.len() {
        let chunk_len = u32::from_le_bytes(bytes[offset..offset + 4].try_into().ok()?) as usize;
        let chunk_type = u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().ok()?);
        offset += 8;
        if offset + chunk_len > bytes.len() {
            break;
        }
        if chunk_type == 0x004E4942 {
            // BIN chunk
            return Some(bytes[offset..offset + chunk_len].to_vec());
        }
        offset += chunk_len;
    }
    None
}

/// Minimal base64 decoder (no external dep) — processes standard base64 alphabet.
/// Returns a `Vec<u8>` reader-compatible via cursor. For large assets this is
/// fine; real streaming would use the `base64` crate.
fn base64_decoder(input: &[u8]) -> std::io::Cursor<Vec<u8>> {
    const TABLE: [u8; 256] = {
        let mut t = [255u8; 256];
        let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut i = 0usize;
        while i < chars.len() {
            t[chars[i] as usize] = i as u8;
            i += 1;
        }
        t
    };

    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = [0u8; 4];
    let mut buf_i = 0usize;

    for &b in input {
        if b == b'=' || b == b'\n' || b == b'\r' {
            continue;
        }
        let val = TABLE[b as usize];
        if val == 255 {
            continue;
        }
        buf[buf_i] = val;
        buf_i += 1;
        if buf_i == 4 {
            out.push((buf[0] << 2) | (buf[1] >> 4));
            out.push((buf[1] << 4) | (buf[2] >> 2));
            out.push((buf[2] << 6) | buf[3]);
            buf_i = 0;
        }
    }
    if buf_i >= 2 {
        out.push((buf[0] << 2) | (buf[1] >> 4));
    }
    if buf_i >= 3 {
        out.push((buf[1] << 4) | (buf[2] >> 2));
    }

    std::io::Cursor::new(out)
}
