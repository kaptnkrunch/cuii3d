//!
//! Mesh Loader for RustEngine
//!
//! Provides OBJ/STL loading and procedural geometry generation.
//! Uses bytemuck for GPU-compatible vertex structures.
//!
//! ## OBJ Format Support
//!
//! - Vertex positions (`v` command)
//! - UV coordinates (`vt` command)  
//! - Vertex normals (`vn` command)
//! - Face definitions (`f` command) with indexed faces
//! - Negative indices (relative indexing)
//! - Triangular and polygonal faces (converted to triangles)
//!
//! ## GPU Vertex Format
//!
//! ```
//! struct Vertex {
//!     position: [f32; 3],  // 12 bytes
//!     normal: [f32; 3],    // 12 bytes
//!     uv: [f32; 2],        // 8 bytes
//! } // Total: 32 bytes (8 floats)
//! ```

use bytemuck::{Pod, Zeroable};
use std::io::{BufRead, Read};
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MeshError {
    #[error("Failed to open file: {0}")]
    FileOpen(String),

    #[error("Failed to parse OBJ: {0}")]
    ObjParse(String),

    #[error("Failed to parse STL: {0}")]
    StlParse(String),

    #[error("Invalid index: {0}")]
    InvalidIndex(String),

    #[error("Failed to parse MTL: {0}")]
    MtlParse(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// GPU-compatible vertex structure
/// Uses bytemuck for safe transmutation to/from bytes
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

unsafe impl Zeroable for Vertex {}
unsafe impl Pod for Vertex {}

impl Vertex {
    /// Create a new vertex with position, normal, and UV
    pub fn new(
        position: impl Into<[f32; 3]>,
        normal: impl Into<[f32; 3]>,
        uv: impl Into<[f32; 2]>,
    ) -> Self {
        Vertex {
            position: position.into(),
            normal: normal.into(),
            uv: uv.into(),
        }
    }

    /// Create vertex with position only (normal and uv default to zero)
    pub fn from_position(pos: [f32; 3]) -> Self {
        Vertex {
            position: pos,
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 0.0],
        }
    }
}

/// Raw vertex data parsed from OBJ before indexing
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
struct RawVertex {
    position: Option<[f32; 3]>,
    normal: Option<[f32; 3]>,
    uv: Option<[f32; 2]>,
}

/// Parsed face vertex (references to position, UV, normal indices)
#[derive(Debug, Clone)]
struct FaceVertex {
    position_idx: Option<i32>,
    uv_idx: Option<i32>,
    normal_idx: Option<i32>,
}

/// Mesh data ready for GPU upload
#[derive(Debug, Clone, Default)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    /// Create new empty mesh data
    pub fn new() -> Self {
        MeshData {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// Get vertex count
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// Get index count
    pub fn index_count(&self) -> usize {
        self.indices.len()
    }

    /// Check if mesh has valid data
    pub fn is_valid(&self) -> bool {
        !self.vertices.is_empty()
    }

    /// Calculate bounding box
    pub fn bounding_box(&self) -> Option<[[f32; 3]; 2]> {
        if self.vertices.is_empty() {
            return None;
        }

        let mut min = [f32::MAX, f32::MAX, f32::MAX];
        let mut max = [f32::MIN, f32::MIN, f32::MIN];

        for v in &self.vertices {
            for i in 0..3 {
                min[i] = min[i].min(v.position[i]);
                max[i] = max[i].max(v.position[i]);
            }
        }

        Some([min, max])
    }

    /// Convert to bytes for GPU upload
    pub fn to_bytes(&self) -> Vec<u8> {
        self.vertices
            .iter()
            .flat_map(|v| bytemuck::bytes_of(v).to_vec())
            .collect()
    }

    /// Get index bytes
    pub fn index_bytes(&self) -> Vec<u8> {
        bytemuck::cast_slice(&self.indices).to_vec()
    }
}

/// Load an OBJ file from a path
pub fn load_obj_file<P: AsRef<Path>>(path: P) -> Result<MeshData, MeshError> {
    let path = path.as_ref();
    let file = std::fs::File::open(path)
        .map_err(|e| MeshError::FileOpen(format!("{}: {}", path.display(), e)))?;

    let mut reader = std::io::BufReader::new(file);
    load_obj(&mut reader)
}

/// Load OBJ from a buffer
pub fn load_obj<R: BufRead>(reader: &mut R) -> Result<MeshData, MeshError> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut faces: Vec<Vec<FaceVertex>> = Vec::new();

    // Parse OBJ file
    for line in reader.lines() {
        let line = line?;
        let line = line.trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            // Vertex position
            "v" => {
                if parts.len() >= 4 {
                    let pos = [
                        parts[1].parse().unwrap_or(0.0),
                        parts[2].parse().unwrap_or(0.0),
                        parts[3].parse().unwrap_or(0.0),
                    ];
                    positions.push(pos);
                }
            }
            // Texture coordinate (UV)
            "vt" => {
                if parts.len() >= 3 {
                    let uv = [
                        parts[1].parse().unwrap_or(0.0),
                        parts[2].parse().unwrap_or(0.0),
                    ];
                    uvs.push(uv);
                }
            }
            // Vertex normal
            "vn" => {
                if parts.len() >= 4 {
                    let normal = [
                        parts[1].parse().unwrap_or(0.0),
                        parts[2].parse().unwrap_or(0.0),
                        parts[3].parse().unwrap_or(0.0),
                    ];
                    // Normalize the normal
                     let len = {
                         let sum: f32 = normal[0] * normal[0]
                                 + normal[1] * normal[1]
                                 + normal[2] * normal[2];
                         sum.sqrt()
                     };
                    if len > 0.0 {
                        normals.push([normal[0] / len, normal[1] / len, normal[2] / len]);
                    } else {
                        normals.push([0.0, 1.0, 0.0]);
                    }
                }
            }
            // Face
            "f" => {
                let mut face = Vec::new();
                for vert in parts[1..].iter() {
                    let face_vert = parse_face_vertex(vert)?;
                    face.push(face_vert);
                }
                if !face.is_empty() {
                    faces.push(face);
                }
            }
            // Skip other commands (mtllib, usemtl, g, s, etc.)
            _ => {}
        }
    }

    // Check if we have any data
    if positions.is_empty() {
        return Ok(MeshData::default());
    }

    // Convert faces to indexed mesh
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Track unique vertices to optimize
    let mut vertex_map: std::collections::HashMap<(i32, i32, i32), u32> =
        std::collections::HashMap::new();

    for face in faces {
        // Convert polygon to triangles (fan triangulation)
        for i in 1..face.len() - 1 {
            let indices_to_process = [&face[0], &face[i], &face[i + 1]];

            for face_vert in indices_to_process {
                // Resolve negative indices
                let pos_idx = resolve_index(face_vert.position_idx, positions.len() as i32);
                let uv_idx = resolve_index(face_vert.uv_idx, uvs.len() as i32);
                let norm_idx = resolve_index(face_vert.normal_idx, normals.len() as i32);

                // Check if we've seen this vertex before
                let key = (
                    pos_idx.unwrap_or(-1),
                    uv_idx.unwrap_or(-1),
                    norm_idx.unwrap_or(-1),
                );

                if let Some(&existing_idx) = vertex_map.get(&key) {
                    indices.push(existing_idx);
                } else {
                    // Create new vertex
                    let position = pos_idx
                        .and_then(|i| positions.get(i as usize))
                        .copied()
                        .unwrap_or([0.0, 0.0, 0.0]);

                    let uv = uv_idx
                        .and_then(|i| uvs.get(i as usize))
                        .copied()
                        .unwrap_or([0.0, 0.0]);

                    let normal = norm_idx
                        .and_then(|i| normals.get(i as usize))
                        .copied()
                        .unwrap_or([0.0, 1.0, 0.0]);

                    let vertex = Vertex::new(position, normal, uv);
                    let idx = vertices.len() as u32;
                    vertices.push(vertex);
                    vertex_map.insert(key, idx);
                    indices.push(idx);
                }
            }
        }
    }

    // If no normals were provided in the OBJ, calculate them
    if normals.is_empty() {
        calculate_normals(&mut vertices, &indices);
    }

    Ok(MeshData { vertices, indices })
}

/// Parse a face vertex string like "1/2/3" or "1//3" or "1/2" or "1"
fn parse_face_vertex(s: &str) -> Result<FaceVertex, MeshError> {
    let parts: Vec<&str> = s.split('/').collect();

    let position_idx = parts.first().and_then(|s| s.parse().ok());

    let uv_idx = if parts.len() >= 2 && !parts[1].is_empty() {
        parts[1].parse().ok()
    } else {
        None
    };

    let normal_idx = if parts.len() >= 3 && !parts[2].is_empty() {
        parts[2].parse().ok()
    } else {
        None
    };

    Ok(FaceVertex {
        position_idx,
        uv_idx,
        normal_idx,
    })
}

/// Resolve a potentially negative index to a valid positive index
fn resolve_index(idx: Option<i32>, count: i32) -> Option<i32> {
    idx.map(|i: i32| {
        if i < 0 {
            count + i // Negative index wraps from end
        } else {
            i - 1 // OBJ indices are 1-based
        }
    })
}

/// Calculate smooth vertex normals from indexed geometry
fn calculate_normals(vertices: &mut [Vertex], indices: &[u32]) {
    // Reset all normals to zero
    for v in vertices.iter_mut() {
        v.normal = [0.0, 0.0, 0.0];
    }

    // Accumulate face normals to vertices
    for triangle in indices.chunks(3) {
        if triangle.len() < 3 {
            continue;
        }

        let i0 = triangle[0] as usize;
        let i1 = triangle[1] as usize;
        let i2 = triangle[2] as usize;

        let p0 = vertices
            .get(i0)
            .map(|v| v.position)
            .unwrap_or([0.0, 0.0, 0.0]);
        let p1 = vertices
            .get(i1)
            .map(|v| v.position)
            .unwrap_or([0.0, 0.0, 0.0]);
        let p2 = vertices
            .get(i2)
            .map(|v| v.position)
            .unwrap_or([0.0, 0.0, 0.0]);

        // Calculate face normal using cross product
        let edge1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let edge2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];

        let mut normal = [
            edge1[1] * edge2[2] - edge1[2] * edge2[1],
            edge1[2] * edge2[0] - edge1[0] * edge2[2],
            edge1[0] * edge2[1] - edge1[1] * edge2[0],
        ];

        // Normalize
        let len: f32 =
            (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        if len > 0.0 {
            normal = [normal[0] / len, normal[1] / len, normal[2] / len];
        }

        // Add to each vertex
        for idx in triangle {
            if let Some(v) = vertices.get_mut(*idx as usize) {
                v.normal[0] += normal[0];
                v.normal[1] += normal[1];
                v.normal[2] += normal[2];
            }
        }
    }

    // Normalize all vertex normals
    for v in vertices.iter_mut() {
        let len: f32 =
            (v.normal[0] * v.normal[0] + v.normal[1] * v.normal[1] + v.normal[2] * v.normal[2])
                .sqrt();
        if len > 0.0 {
            v.normal = [v.normal[0] / len, v.normal[1] / len, v.normal[2] / len];
        }
    }
}

// ============================================================
// MTL MATERIAL LIBRARY LOADING
// ============================================================

/// Material properties loaded from MTL file
#[derive(Debug, Clone, Default)]
pub struct Material {
    pub name: String,
    pub ambient: [f32; 3],
    pub diffuse: [f32; 3],
    pub specular: [f32; 3],
    pub emissive: [f32; 3],
    pub shininess: f32,
    pub opacity: f32,
    pub ambient_texture: Option<String>,
    pub diffuse_texture: Option<String>,
    pub specular_texture: Option<String>,
    pub bump_texture: Option<String>,
}

impl Material {
    pub fn new(name: &str) -> Self {
        Material {
            name: name.to_string(),
            ambient: [0.2, 0.2, 0.2],
            diffuse: [0.8, 0.8, 0.8],
            specular: [1.0, 1.0, 1.0],
            emissive: [0.0, 0.0, 0.0],
            shininess: 32.0,
            opacity: 1.0,
            ambient_texture: None,
            diffuse_texture: None,
            specular_texture: None,
            bump_texture: None,
        }
    }
}

/// MTL file data containing materials
#[derive(Debug, Clone, Default)]
pub struct MtlData {
    pub materials: Vec<Material>,
}

impl MtlData {
    pub fn new() -> Self {
        MtlData {
            materials: Vec::new(),
        }
    }
}

/// Load an MTL material library file
pub fn load_mtl_file<P: AsRef<Path>>(path: P) -> Result<MtlData, MeshError> {
    let path = path.as_ref();
    let file = std::fs::File::open(path)
        .map_err(|e| MeshError::FileOpen(format!("{}: {}", path.display(), e)))?;

    let mut reader = std::io::BufReader::new(file);
    load_mtl(&mut reader)
}

/// Load MTL from a buffer
pub fn load_mtl<R: BufRead>(reader: &mut R) -> Result<MtlData, MeshError> {
    let mut mtl_data = MtlData::new();
    let mut current_material: Option<Material> = None;

    for line in reader.lines() {
        let line = line?;
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "newmtl" => {
                if let Some(mat) = current_material.take() {
                    mtl_data.materials.push(mat);
                }
                let name = parts.get(1).unwrap_or(&"default").to_string();
                current_material = Some(Material::new(&name));
            }
            "Ka" => {
                if let Some(ref mut mat) = current_material {
                    if parts.len() >= 4 {
                        mat.ambient = [
                            parts[1].parse().unwrap_or(0.2),
                            parts[2].parse().unwrap_or(0.2),
                            parts[3].parse().unwrap_or(0.2),
                        ];
                    }
                }
            }
            "Kd" => {
                if let Some(ref mut mat) = current_material {
                    if parts.len() >= 4 {
                        mat.diffuse = [
                            parts[1].parse().unwrap_or(0.8),
                            parts[2].parse().unwrap_or(0.8),
                            parts[3].parse().unwrap_or(0.8),
                        ];
                    }
                }
            }
            "Ks" => {
                if let Some(ref mut mat) = current_material {
                    if parts.len() >= 4 {
                        mat.specular = [
                            parts[1].parse().unwrap_or(1.0),
                            parts[2].parse().unwrap_or(1.0),
                            parts[3].parse().unwrap_or(1.0),
                        ];
                    }
                }
            }
            "Ke" => {
                if let Some(ref mut mat) = current_material {
                    if parts.len() >= 4 {
                        mat.emissive = [
                            parts[1].parse().unwrap_or(0.0),
                            parts[2].parse().unwrap_or(0.0),
                            parts[3].parse().unwrap_or(0.0),
                        ];
                    }
                }
            }
            "Ns" => {
                if let Some(ref mut mat) = current_material {
                    mat.shininess = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(32.0);
                }
            }
            "d" | "Tr" => {
                if let Some(ref mut mat) = current_material {
                    mat.opacity = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
                }
            }
            "map_Ka" => {
                if let Some(ref mut mat) = current_material {
                    mat.ambient_texture = parts.get(1).map(|s| s.to_string());
                }
            }
            "map_Kd" => {
                if let Some(ref mut mat) = current_material {
                    mat.diffuse_texture = parts.get(1).map(|s| s.to_string());
                }
            }
            "map_Ks" => {
                if let Some(ref mut mat) = current_material {
                    mat.specular_texture = parts.get(1).map(|s| s.to_string());
                }
            }
            "map_Bump" | "bump" => {
                if let Some(ref mut mat) = current_material {
                    mat.bump_texture = parts.get(1).map(|s| s.to_string());
                }
            }
            _ => {}
        }
    }

    if let Some(mat) = current_material {
        mtl_data.materials.push(mat);
    }

    Ok(mtl_data)
}

/// Load both OBJ and optional MTL files
pub fn load_obj_with_mtl<P: AsRef<Path>>(
    obj_path: P,
) -> Result<(MeshData, Option<MtlData>), MeshError> {
    let obj_path = obj_path.as_ref();
    let mesh_data = load_obj_file(obj_path)?;

    let mtl_path = obj_path.with_extension("mtl");
    let mtl_data = if mtl_path.exists() {
        Some(load_mtl_file(&mtl_path)?)
    } else {
        None
    };

    Ok((mesh_data, mtl_data))
}

/// Load an STL file (ASCII or binary)
pub fn load_stl_file<P: AsRef<Path>>(path: P) -> Result<MeshData, MeshError> {
    let path = path.as_ref();
    let mut file = std::fs::File::open(path)
        .map_err(|e| MeshError::FileOpen(format!("{}: {}", path.display(), e)))?;

    // Try to detect format and load
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;

    // Check for ASCII STL (starts with "solid")
    if buffer.len() >= 5 {
        let header = String::from_utf8_lossy(&buffer[..5]);
        if header == "solid" {
            // Could be ASCII, try to parse
            let mut reader = std::io::Cursor::new(&buffer);
            return load_stl_ascii(&mut reader);
        }
    }

    // Assume binary STL
    load_stl_binary(&buffer)
}

/// Load STL from a buffer
pub fn load_stl<R: Read>(reader: &mut R) -> Result<MeshData, MeshError> {
    let mut buffer = Vec::new();
    reader.read_to_end(&mut buffer)?;
    load_stl_binary(&buffer)
}

fn load_stl_binary(data: &[u8]) -> Result<MeshData, MeshError> {
    // Binary STL format:
    // 80 bytes header
    // 4 bytes (uint32) triangle count
    // For each triangle:
    //   12 bytes (3 x float32) normal
    //   12 bytes (3 x float32) vertex 1
    //   12 bytes (3 x float32) vertex 2
    //   12 bytes (3 x float32) vertex 3
    //   2 bytes attribute byte count

    if data.len() < 84 {
        return Err(MeshError::StlParse("File too small".to_string()));
    }

    let triangle_count = u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize;
    let expected_size = 84 + triangle_count * 50;

    if data.len() < expected_size {
        return Err(MeshError::StlParse(format!(
            "File size mismatch: expected {} bytes, got {}",
            expected_size,
            data.len()
        )));
    }

    let mut vertices: Vec<Vertex> = Vec::with_capacity(triangle_count * 3);
    let mut indices: Vec<u32> = Vec::with_capacity(triangle_count * 3);

    for i in 0..triangle_count {
        let offset = 84 + i * 50;

        // Read normal
        let normal = [
            f32::from_le_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]),
            f32::from_le_bytes([
                data[offset + 4],
                data[offset + 5],
                data[offset + 6],
                data[offset + 7],
            ]),
            f32::from_le_bytes([
                data[offset + 8],
                data[offset + 9],
                data[offset + 10],
                data[offset + 11],
            ]),
        ];

        // Read vertices
        let mut triangle_verts = [[0.0f32; 3]; 3];
        for (j, vert) in triangle_verts.iter_mut().enumerate() {
            let v_offset = offset + 12 + j * 12;
            *vert = [
                f32::from_le_bytes([
                    data[v_offset],
                    data[v_offset + 1],
                    data[v_offset + 2],
                    data[v_offset + 3],
                ]),
                f32::from_le_bytes([
                    data[v_offset + 4],
                    data[v_offset + 5],
                    data[v_offset + 6],
                    data[v_offset + 7],
                ]),
                f32::from_le_bytes([
                    data[v_offset + 8],
                    data[v_offset + 9],
                    data[v_offset + 10],
                    data[v_offset + 11],
                ]),
            ];
        }

        // Add vertices with the face normal
        let base_idx = vertices.len() as u32;
        for tv in &triangle_verts {
            vertices.push(Vertex::new(*tv, normal, [0.0, 0.0]));
        }

        // Add indices for this triangle
        indices.push(base_idx);
        indices.push(base_idx + 1);
        indices.push(base_idx + 2);
    }

    Ok(MeshData { vertices, indices })
}

fn load_stl_ascii<R: BufRead>(reader: &mut R) -> Result<MeshData, MeshError> {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut current_normal = [0.0f32; 3];
    let mut face_verts: Vec<[f32; 3]> = Vec::new();

    for line in reader.lines() {
        let line = line?.trim().to_lowercase();

        if line.starts_with("facet normal") {
            // Parse normal
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 5 {
                current_normal = [
                    parts[2].parse().unwrap_or(0.0),
                    parts[3].parse().unwrap_or(0.0),
                    parts[4].parse().unwrap_or(0.0),
                ];
            }
        } else if line.starts_with("vertex") {
            // Parse vertex position
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let pos = [
                    parts[1].parse().unwrap_or(0.0),
                    parts[2].parse().unwrap_or(0.0),
                    parts[3].parse().unwrap_or(0.0),
                ];
                face_verts.push(pos);
            }
        } else if line.starts_with("endfacet") {
            // Create triangle from face vertices
            if face_verts.len() >= 3 {
                let base_idx = vertices.len() as u32;
                for vert in face_verts.iter().take(3) {
                    vertices.push(Vertex::new(*vert, current_normal, [0.0, 0.0]));
                }
                indices.push(base_idx);
                indices.push(base_idx + 1);
                indices.push(base_idx + 2);
            }
            face_verts.clear();
        }
    }

    Ok(MeshData { vertices, indices })
}

// ============================================================
// PROCEDURAL GEOMETRY GENERATION
// ============================================================

/// Generate a unit cube
pub fn generate_cube(size: f32) -> MeshData {
    generate_cube_extent(size, size, size)
}

/// Generate a cube with custom dimensions
pub fn generate_cube_extent(width: f32, height: f32, depth: f32) -> MeshData {
    let w = width / 2.0;
    let h = height / 2.0;
    let d = depth / 2.0;

    // Define 6 faces, each with 4 vertices
    // Order: front, back, top, bottom, right, left
    let positions: [[[f32; 3]; 4]; 6] = [
        // Front (z+)
        [[-w, -h, d], [w, -h, d], [w, h, d], [-w, h, d]],
        // Back (z-)
        [[w, -h, -d], [-w, -h, -d], [-w, h, -d], [w, h, -d]],
        // Top (y+)
        [[-w, h, d], [w, h, d], [w, h, -d], [-w, h, -d]],
        // Bottom (y-)
        [[-w, -h, -d], [w, -h, -d], [w, -h, d], [-w, -h, d]],
        // Right (x+)
        [[w, -h, d], [w, -h, -d], [w, h, -d], [w, h, d]],
        // Left (x-)
        [[-w, -h, -d], [-w, -h, d], [-w, h, d], [-w, h, -d]],
    ];

    let normals: [[[f32; 3]; 4]; 6] = [
        // Front
        [
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
        // Back
        [
            [0.0, 0.0, -1.0],
            [0.0, 0.0, -1.0],
            [0.0, 0.0, -1.0],
            [0.0, 0.0, -1.0],
        ],
        // Top
        [
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        // Bottom
        [
            [0.0, -1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, -1.0, 0.0],
        ],
        // Right
        [
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        ],
        // Left
        [
            [-1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
        ],
    ];

    let uvs: [[[f32; 2]; 4]; 6] = [
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    ];

    let mut vertices: Vec<Vertex> = Vec::with_capacity(24);
    let mut indices: Vec<u32> = Vec::with_capacity(36);

    for face in 0..6 {
        let base = (face * 4) as u32;

        for v in 0..4 {
            vertices.push(Vertex::new(
                positions[face][v],
                normals[face][v],
                uvs[face][v],
            ));
        }

        // Two triangles per face
        indices.push(base);
        indices.push(base + 1);
        indices.push(base + 2);

        indices.push(base);
        indices.push(base + 2);
        indices.push(base + 3);
    }

    MeshData { vertices, indices }
}

/// Generate a plane on the XZ plane
pub fn generate_plane(width: f32, depth: f32) -> MeshData {
    generate_plane_subdivided(width, depth, 1, 1)
}

/// Generate a plane with subdivisions
pub fn generate_plane_subdivided(
    width: f32,
    depth: f32,
    width_segments: u32,
    depth_segments: u32,
) -> MeshData {
    let w = width / 2.0;
    let d = depth / 2.0;

    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Generate vertices
    for z in 0..=depth_segments {
        for x in 0..=width_segments {
            let u = x as f32 / width_segments as f32;
            let v = z as f32 / depth_segments as f32;

            let position = [-w + u * width, 0.0, -d + v * depth];

            let normal = [0.0, 1.0, 0.0];
            let uv = [u, v];

            vertices.push(Vertex::new(position, normal, uv));
        }
    }

    // Generate indices
    for z in 0..depth_segments {
        for x in 0..width_segments {
            let current = z * (width_segments + 1) + x;
            let next = current + width_segments + 1;

            indices.push(current);
            indices.push(next);
            indices.push(current + 1);

            indices.push(current + 1);
            indices.push(next);
            indices.push(next + 1);
        }
    }

    MeshData { vertices, indices }
}

/// Generate a cylinder
pub fn generate_cylinder(radius: f32, height: f32, segments: u32) -> MeshData {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let half_height = height / 2.0;
    let radial_segments = segments;

    // Generate side vertices
    for y in 0..=1 {
        let py = if y == 0 { -half_height } else { half_height };

        for i in 0..=radial_segments {
            let theta = 2.0 * std::f32::consts::PI * i as f32 / radial_segments as f32;
            let cos_theta = theta.cos();
            let sin_theta = theta.sin();

            let position = [radius * cos_theta, py, radius * sin_theta];

            let normal = [cos_theta, 0.0, sin_theta];
            let uv = [i as f32 / radial_segments as f32, y as f32];

            vertices.push(Vertex::new(position, normal, uv));
        }
    }

    // Side indices
    for i in 0..radial_segments {
        let current = i;
        let next = i + 1;

        indices.push(current);
        indices.push(next);
        indices.push(current + radial_segments + 1);

        indices.push(next);
        indices.push(next + radial_segments + 1);
        indices.push(current + radial_segments + 1);
    }

    // Add caps
    add_cylinder_cap(
        &mut vertices,
        &mut indices,
        radius,
        half_height,
        radial_segments,
        true,
    );
    add_cylinder_cap(
        &mut vertices,
        &mut indices,
        radius,
        -half_height,
        radial_segments,
        false,
    );

    MeshData { vertices, indices }
}

fn add_cylinder_cap(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    radius: f32,
    y: f32,
    segments: u32,
    top: bool,
) {
    let center_idx = vertices.len() as u32;

    // Center vertex
    let center_pos = [0.0, y, 0.0];
    let center_normal = if top {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, -1.0, 0.0]
    };
    vertices.push(Vertex::new(center_pos, center_normal, [0.5, 0.5]));

    // Rim vertices
    let start_idx = vertices.len() as u32;
    for i in 0..=segments {
        let theta = 2.0 * std::f32::consts::PI * i as f32 / segments as f32;
        let x = radius * theta.cos();
        let z = radius * theta.sin();

        let position = [x, y, z];

        let normal = if top {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, -1.0, 0.0]
        };

        let uv = [0.5 + 0.5 * theta.cos(), 0.5 + 0.5 * theta.sin()];

        vertices.push(Vertex::new(position, normal, uv));
    }

    // Cap indices
    if top {
        for i in 0..segments {
            indices.push(center_idx);
            indices.push(start_idx + i);
            indices.push(start_idx + i + 1);
        }
    } else {
        for i in 0..segments {
            indices.push(center_idx);
            indices.push(start_idx + i + 1);
            indices.push(start_idx + i);
        }
    }
}

/// Generate a torus (donut shape)
pub fn generate_torus(
    major_radius: f32,
    minor_radius: f32,
    major_segments: u32,
    minor_segments: u32,
) -> MeshData {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Generate vertices
    for j in 0..=major_segments {
        let u = j as f32 / major_segments as f32;
        let u_angle = u * 2.0 * std::f32::consts::PI;
        let cos_u = u_angle.cos();
        let sin_u = u_angle.sin();

        for i in 0..=minor_segments {
            let v = i as f32 / minor_segments as f32;
            let v_angle = v * 2.0 * std::f32::consts::PI;
            let cos_v = v_angle.cos();
            let sin_v = v_angle.sin();

            // Position
            let x = (major_radius + minor_radius * cos_v) * cos_u;
            let y = minor_radius * sin_v;
            let z = (major_radius + minor_radius * cos_v) * sin_u;

            // Normal
            let nx = cos_v * cos_u;
            let ny = sin_v;
            let nz = cos_v * sin_u;

            // UV
            let uv = [u, v];

            vertices.push(Vertex::new([x, y, z], [nx, ny, nz], uv));
        }
    }

    // Generate indices
    for j in 0..major_segments {
        for i in 0..minor_segments {
            let current = j * (minor_segments + 1) + i;
            let next = current + minor_segments + 1;

            indices.push(current);
            indices.push(next);
            indices.push(current + 1);

            indices.push(current + 1);
            indices.push(next);
            indices.push(next + 1);
        }
    }

    MeshData { vertices, indices }
}

/// Generate a sphere
pub fn generate_sphere(radius: f32, segments: u32, rings: u32) -> MeshData {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for ring in 0..=rings {
        let phi = std::f32::consts::PI * ring as f32 / rings as f32;
        let sin_phi = phi.sin();
        let cos_phi = phi.cos();

        for segment in 0..=segments {
            let theta = 2.0 * std::f32::consts::PI * segment as f32 / segments as f32;
            let sin_theta = theta.sin();
            let cos_theta = theta.cos();

            let x = cos_theta * sin_phi;
            let y = cos_phi;
            let z = sin_theta * sin_phi;

            let position = [radius * x, radius * y, radius * z];

            let normal = [x, y, z];

            let u = segment as f32 / segments as f32;
            let v = ring as f32 / rings as f32;
            let uv = [u, v];

            vertices.push(Vertex::new(position, normal, uv));
        }
    }

    // Generate indices
    for ring in 0..rings {
        for segment in 0..segments {
            let current = ring * (segments + 1) + segment;
            let next = current + segments + 1;

            indices.push(current);
            indices.push(next);
            indices.push(current + 1);

            indices.push(current + 1);
            indices.push(next);
            indices.push(next + 1);
        }
    }

    MeshData { vertices, indices }
}

/// Generate an icosphere (subdivided icosahedron for better sphere quality)
pub fn generate_icosphere(radius: f32, subdivisions: u32) -> MeshData {
    // Golden ratio
    let t = (1.0 + 5.0_f32.sqrt()) / 2.0;

    // Initial icosahedron vertices
    let mut vertices: Vec<[f32; 3]> = vec![
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ];

    // Normalize to unit sphere
    for v in vertices.iter_mut() {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        *v = [v[0] / len, v[1] / len, v[2] / len];
    }

    // Initial faces (20 triangles)
    let mut faces: Vec<[usize; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];

    // Subdivide
    for _ in 0..subdivisions {
        let mut new_faces: Vec<[usize; 3]> = Vec::new();
        let mut mid_cache: std::collections::HashMap<(usize, usize), usize> =
            std::collections::HashMap::new();

        for face in &faces {
            let mut mid = |a: usize, b: usize| -> usize {
                let key = if a < b { (a, b) } else { (b, a) };
                if let Some(&idx) = mid_cache.get(&key) {
                    return idx;
                }

                let va = vertices[a];
                let vb = vertices[b];
                let mid_point = [
                    (va[0] + vb[0]) / 2.0,
                    (va[1] + vb[1]) / 2.0,
                    (va[2] + vb[2]) / 2.0,
                ];

                // Normalize to project onto sphere surface
                let len = (mid_point[0] * mid_point[0]
                    + mid_point[1] * mid_point[1]
                    + mid_point[2] * mid_point[2])
                    .sqrt();
                let mid_normalized = [mid_point[0] / len, mid_point[1] / len, mid_point[2] / len];

                let idx = vertices.len();
                vertices.push(mid_normalized);
                mid_cache.insert(key, idx);
                idx
            };

            let a = face[0];
            let b = face[1];
            let c = face[2];

            let ab = mid(a, b);
            let bc = mid(b, c);
            let ca = mid(c, a);

            new_faces.push([a, ab, ca]);
            new_faces.push([b, bc, ab]);
            new_faces.push([c, ca, bc]);
            new_faces.push([ab, bc, ca]);
        }

        faces = new_faces;
    }

    // Scale to radius and create output vertices
    let mut out_vertices: Vec<Vertex> = Vec::with_capacity(vertices.len());
    let mut out_indices: Vec<u32> = Vec::with_capacity(faces.len() * 3);

    for v in &vertices {
        out_vertices.push(Vertex::new(
            [v[0] * radius, v[1] * radius, v[2] * radius],
            *v,
            [0.0, 0.0], // No UVs for icosphere
        ));
    }

    for face in &faces {
        out_indices.push(face[0] as u32);
        out_indices.push(face[1] as u32);
        out_indices.push(face[2] as u32);
    }

    MeshData {
        vertices: out_vertices,
        indices: out_indices,
    }
}

/// Generate a capsule (cylinder with hemispherical caps)
pub fn generate_capsule(radius: f32, height: f32, segments: u32) -> MeshData {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let half_height = height / 2.0;
    let radial_segments = segments;

    // Generate cylinder body
    for y in 0..=1 {
        let py = if y == 0 { -half_height } else { half_height };

        for i in 0..=radial_segments {
            let theta = 2.0 * std::f32::consts::PI * i as f32 / radial_segments as f32;
            let cos_theta = theta.cos();
            let sin_theta = theta.sin();

            let position = [radius * cos_theta, py, radius * sin_theta];

            let normal = [cos_theta, 0.0, sin_theta];
            let uv = [i as f32 / radial_segments as f32, y as f32];

            vertices.push(Vertex::new(position, normal, uv));
        }
    }

    // Cylinder body indices
    for i in 0..radial_segments {
        let current = i;
        let next = i + 1;

        indices.push(current);
        indices.push(next);
        indices.push(current + radial_segments + 1);

        indices.push(next);
        indices.push(next + radial_segments + 1);
        indices.push(current + radial_segments + 1);
    }

    // Top hemisphere
    for i in 0..=radial_segments {
        let theta = 2.0 * std::f32::consts::PI * i as f32 / radial_segments as f32;
        let cos_theta = theta.cos();
        let sin_theta = theta.sin();

        // Hemisphere center at (0, half_height, 0)
        let center_y = half_height;

        // Top half of hemisphere (y > 0)
        for j in 0..=radial_segments / 2 {
            let phi = std::f32::consts::PI / 2.0 * j as f32 / (radial_segments / 2) as f32;
            let y = center_y + radius * phi.sin();
            let r = radius * phi.cos();

            let position = [r * cos_theta, y, r * sin_theta];

            let ny = phi.sin();
            let nr = phi.cos();
            let normal = [nr * cos_theta, ny, nr * sin_theta];

            let uv = [
                i as f32 / radial_segments as f32,
                0.5 + 0.5 * j as f32 / (radial_segments / 2) as f32,
            ];

            vertices.push(Vertex::new(position, normal, uv));
        }
    }

    // Bottom hemisphere
    for i in 0..=radial_segments {
        let theta = 2.0 * std::f32::consts::PI * i as f32 / radial_segments as f32;
        let cos_theta = theta.cos();
        let sin_theta = theta.sin();

        let center_y = -half_height;

        for j in 0..=radial_segments / 2 {
            let phi = std::f32::consts::PI / 2.0 * j as f32 / (radial_segments / 2) as f32;
            let y = center_y - radius * phi.sin();
            let r = radius * phi.cos();

            let position = [r * cos_theta, y, r * sin_theta];

            let ny = -phi.sin();
            let nr = phi.cos();
            let normal = [nr * cos_theta, ny, nr * sin_theta];

            let uv = [
                i as f32 / radial_segments as f32,
                0.5 - 0.5 * j as f32 / (radial_segments / 2) as f32,
            ];

            vertices.push(Vertex::new(position, normal, uv));
        }
    }

    MeshData { vertices, indices }
}

// Backward compatibility alias
pub fn generate_cube_sphere(radius: f32, segments: u32, rings: u32) -> MeshData {
    generate_sphere(radius, segments, rings)
}
