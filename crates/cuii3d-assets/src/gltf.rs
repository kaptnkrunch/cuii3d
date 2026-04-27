//!
//! glTF Model Loader for RustEngine
//!
//! Supports glTF 2.0 format (.gltf and .glb files).
//! Parses meshes with positions, normals, and UVs.
//! Extracts PBR metallic-roughness materials.
//!
//! ## Usage
//!
//! ```rust
//! use rustengine::assets::gltf::load_gltf;
//!
//! let scene = load_gltf("assets/model.gltf").unwrap();
//! for mesh in &scene.meshes {
//!     println!("Mesh: {} ({} vertices)", mesh.name, mesh.data.vertex_count());
//! }
//! ```

use std::path::Path;
use thiserror::Error;

use crate::mesh_loader::{MeshData, Vertex};
// use cuii3d_render::materials::pbr::PbrMaterial;


#[derive(Error, Debug)]
pub enum GltfError {
    #[error("Failed to load glTF file: {0}")]
    LoadError(String),

    #[error("Failed to parse glTF: {0}")]
    ParseError(String),

    #[error("Missing buffer data for accessor")]
    MissingBuffer,

    #[error("Unsupported accessor format: {0:?}")]
    UnsupportedFormat(gltf::accessor::DataType),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// A single mesh extracted from a glTF file
#[derive(Debug, Clone)]
pub struct GltfMesh {
    pub name: String,
    pub data: MeshData,
    pub material_index: Option<usize>,
}

/// PBR material extracted from glTF
#[derive(Debug, Clone)]
pub struct GltfPbrMaterial {
    pub name: String,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive_factor: [f32; 3],
    pub base_color_texture: Option<String>,
    pub metallic_roughness_texture: Option<String>,
    pub normal_texture: Option<String>,
    pub occlusion_texture: Option<String>,
    pub emissive_texture: Option<String>,
    pub double_sided: bool,
    pub alpha_cutoff: f32,
    pub alpha_mode: AlphaMode,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlphaMode {
    Opaque,
    Mask,
    Blend,
}

impl Default for GltfPbrMaterial {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic: 1.0,
            roughness: 1.0,
            emissive_factor: [0.0, 0.0, 0.0],
            base_color_texture: None,
            metallic_roughness_texture: None,
            normal_texture: None,
            occlusion_texture: None,
            emissive_texture: None,
            double_sided: false,
            alpha_cutoff: 0.5,
            alpha_mode: AlphaMode::Opaque,
        }
    }
}

impl GltfPbrMaterial {
    // Convert to internal PbrMaterial format (placeholder - render crate not yet available)
    // pub fn to_pbr_material(&self) -> PbrMaterial {
    //     PbrMaterial {
    //         albedo: Vec3::new(self.base_color[0], self.base_color[1], self.base_color[2]),
    //         metallic: self.metallic,
    //         roughness: self.roughness,
    //         emissive: Vec3::new(
    //             self.emissive_factor[0],
    //             self.emissive_factor[1],
    //             self.emissive_factor[2],
    //         ),
    //         ao: 1.0,
    //     }
    // }
}

/// Complete glTF scene data
#[derive(Debug, Clone, Default)]
pub struct GltfScene {
    pub meshes: Vec<GltfMesh>,
    pub materials: Vec<GltfPbrMaterial>,
}

impl GltfScene {
    pub fn new() -> Self {
        GltfScene {
            meshes: Vec::new(),
            materials: Vec::new(),
        }
    }

    pub fn total_vertices(&self) -> usize {
        self.meshes.iter().map(|m| m.data.vertex_count()).sum()
    }

    pub fn total_indices(&self) -> usize {
        self.meshes.iter().map(|m| m.data.index_count()).sum()
    }
}

/// Load a glTF file (.gltf or .glb)
pub fn load_gltf<P: AsRef<Path>>(path: P) -> Result<GltfScene, GltfError> {
    let path = path.as_ref();
    let (doc, buffers, _images) = gltf::import(path)
        .map_err(|e| GltfError::LoadError(format!("{}: {}", path.display(), e)))?;

    let mut scene = GltfScene::new();

    // Parse materials first
    for material in doc.materials() {
        scene.materials.push(parse_material(&material));
    }

    // Parse meshes
    for mesh in doc.meshes() {
        let mesh_name = mesh
            .name()
            .unwrap_or(&format!("mesh_{}", mesh.index()))
            .to_string();

        for primitive in mesh.primitives() {
            let material_index = primitive.material().index();

            let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|d| &d.0[..]));

            let positions: Vec<[f32; 3]> = reader
                .read_positions()
                .map(|iter| iter.collect())
                .unwrap_or_default();

            let normals: Vec<[f32; 3]> = reader
                .read_normals()
                .map(|iter| iter.collect())
                .unwrap_or_default();

            let uvs: Vec<[f32; 2]> = reader
                .read_tex_coords(0)
                .map(|tc| tc.into_f32().collect())
                .unwrap_or_default();

            let indices: Vec<u32> = reader
                .read_indices()
                .map(|idx| idx.into_u32().collect())
                .unwrap_or_default();

            if positions.is_empty() {
                continue;
            }

            let mut vertices = Vec::with_capacity(positions.len());
            for i in 0..positions.len() {
                let normal = if i < normals.len() {
                    normals[i]
                } else {
                    [0.0, 1.0, 0.0]
                };

                let uv = if i < uvs.len() { uvs[i] } else { [0.0, 0.0] };

                vertices.push(Vertex::new(positions[i], normal, uv));
            }

            let mesh_data = MeshData { vertices, indices };

            scene.meshes.push(GltfMesh {
                name: mesh_name.clone(),
                data: mesh_data,
                material_index,
            });
        }
    }

    // If no normals were provided, calculate them
    for gltf_mesh in &mut scene.meshes {
        if normals_missing(&gltf_mesh.data.vertices) {
            calculate_normals(&mut gltf_mesh.data.vertices, &gltf_mesh.data.indices);
        }
    }

    Ok(scene)
}

/// Check if all normals are default (0,1,0) indicating they weren't loaded
fn normals_missing(vertices: &[Vertex]) -> bool {
    vertices.iter().all(|v| {
        (v.normal[0] - 0.0).abs() < f32::EPSILON
            && (v.normal[1] - 1.0).abs() < f32::EPSILON
            && (v.normal[2] - 0.0).abs() < f32::EPSILON
    })
}

/// Calculate smooth vertex normals from indexed geometry
fn calculate_normals(vertices: &mut [Vertex], indices: &[u32]) {
    for v in vertices.iter_mut() {
        v.normal = [0.0, 0.0, 0.0];
    }

    for triangle in indices.chunks(3) {
        if triangle.len() < 3 {
            continue;
        }

        let i0 = triangle[0] as usize;
        let i1 = triangle[1] as usize;
        let i2 = triangle[2] as usize;

        let p0 = vertices[i0].position;
        let p1 = vertices[i1].position;
        let p2 = vertices[i2].position;

        let edge1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let edge2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];

        let normal = [
            edge1[1] * edge2[2] - edge1[2] * edge2[1],
            edge1[2] * edge2[0] - edge1[0] * edge2[2],
            edge1[0] * edge2[1] - edge1[1] * edge2[0],
        ];

        let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        let normal = if len > 0.0 {
            [normal[0] / len, normal[1] / len, normal[2] / len]
        } else {
            [0.0, 1.0, 0.0]
        };

        for &idx in triangle {
            if let Some(v) = vertices.get_mut(idx as usize) {
                v.normal[0] += normal[0];
                v.normal[1] += normal[1];
                v.normal[2] += normal[2];
            }
        }
    }

    for v in vertices.iter_mut() {
        let len =
            (v.normal[0] * v.normal[0] + v.normal[1] * v.normal[1] + v.normal[2] * v.normal[2])
                .sqrt();
        if len > 0.0 {
            v.normal[0] /= len;
            v.normal[1] /= len;
            v.normal[2] /= len;
        }
    }
}

/// Parse glTF material to internal format
fn parse_material(material: &gltf::Material) -> GltfPbrMaterial {
    let pbr = material.pbr_metallic_roughness();

    let base_color = pbr.base_color_factor();
    let metallic = pbr.metallic_factor();
    let roughness = pbr.roughness_factor();

    let base_color_texture = pbr
        .base_color_texture()
        .and_then(|info| get_texture_name(&info.texture()));

    let metallic_roughness_texture = pbr
        .metallic_roughness_texture()
        .and_then(|info| get_texture_name(&info.texture()));

    let normal_texture = material
        .normal_texture()
        .and_then(|info| get_texture_name(&info.texture()));

    let occlusion_texture = material
        .occlusion_texture()
        .and_then(|info| get_texture_name(&info.texture()));

    let emissive_texture = material
        .emissive_texture()
        .and_then(|info| get_texture_name(&info.texture()));

    let emissive_factor = material.emissive_factor();

    let alpha_mode = match material.alpha_mode() {
        gltf::material::AlphaMode::Opaque => AlphaMode::Opaque,
        gltf::material::AlphaMode::Mask => AlphaMode::Mask,
        gltf::material::AlphaMode::Blend => AlphaMode::Blend,
    };

    GltfPbrMaterial {
        name: material.name().unwrap_or("unnamed").to_string(),
        base_color,
        metallic,
        roughness,
        emissive_factor,
        base_color_texture,
        metallic_roughness_texture,
        normal_texture,
        occlusion_texture,
        emissive_texture,
        double_sided: material.double_sided(),
        alpha_cutoff: material.alpha_cutoff().unwrap_or(0.5),
        alpha_mode,
    }
}

/// Get texture image filename from glTF texture
fn get_texture_name(texture: &gltf::Texture) -> Option<String> {
    match texture.source().source() {
        gltf::image::Source::Uri { uri, .. } => Some(uri.to_string()),
        _ => None,
    }
}

/// Load glTF and return first mesh only (convenience function)
pub fn load_gltf_first_mesh<P: AsRef<Path>>(path: P) -> Result<MeshData, GltfError> {
    let scene = load_gltf(path)?;
    scene
        .meshes
        .into_iter()
        .next()
        .map(|m| m.data)
        .ok_or_else(|| GltfError::ParseError("No meshes found in glTF file".to_string()))
}

/// Load glTF and merge all meshes into a single MeshData
pub fn load_gltf_merged<P: AsRef<Path>>(path: P) -> Result<MeshData, GltfError> {
    let scene = load_gltf(path)?;

    let total_verts: usize = scene.meshes.iter().map(|m| m.data.vertices.len()).sum();
    let total_indices: usize = scene.meshes.iter().map(|m| m.data.indices.len()).sum();

    let mut vertices = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_indices);

    for mesh in scene.meshes {
        let offset = vertices.len() as u32;
        vertices.extend(mesh.data.vertices);
        indices.extend(mesh.data.indices.iter().map(|&i| i + offset));
    }

    Ok(MeshData { vertices, indices })
}
