//! glTF 2.0 scene and mesh data structures

use glam::Mat4;

/// Complete glTF scene with meshes, materials, nodes, and lights
pub struct GltfScene {
    pub meshes: Vec<GltfMesh>,
    pub materials: Vec<GltfMaterial>,
    pub nodes: Vec<GltfNode>,
    pub lights: Vec<GltfLight>, // CG06: KHR_lights_punctual
    pub default_scene: u32,
}

/// A mesh with one or more primitives
pub struct GltfMesh {
    pub name: String,
    pub primitives: Vec<GltfPrimitive>,
    pub node_index: Option<u32>,
}

/// A single renderable primitive within a mesh
pub struct GltfPrimitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material_index: Option<u32>,
    pub mode: PrimitiveMode,
}

/// Vertex format for glTF meshes
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 4],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

/// Primitive rendering mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveMode {
    Triangles,
    Lines,
    Points,
    TriangleStrip,
    LineStrip,
}

/// PBR material from glTF
#[derive(Debug, Clone)]
pub struct GltfMaterial {
    pub name: String,
    pub base_color: [f32; 4],
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub emissive_factor: [f32; 3],
    pub alpha_mode: AlphaMode,
    pub double_sided: bool,
    pub alpha_cutoff: f32,
    // Texture references
    pub base_color_texture: Option<TextureInfo>,
    pub metallic_roughness_texture: Option<TextureInfo>,
    pub normal_texture: Option<NormalTextureInfo>,
    pub occlusion_texture: Option<TextureInfo>,
    pub emissive_texture: Option<TextureInfo>,
}

/// Texture sampling information
#[derive(Debug, Clone)]
pub struct TextureInfo {
    pub index: u32,
    pub tex_coord: u32,
    pub scale: f32,
}

/// Normal texture with additional scale parameter
#[derive(Debug, Clone)]
pub struct NormalTextureInfo {
    pub index: u32,
    pub tex_coord: u32,
    pub scale: f32,
}

/// Alpha blending mode
#[derive(Debug, Clone, PartialEq)]
pub enum AlphaMode {
    Opaque,
    Blend,
    Mask(f32),
}

/// CG06: Light types for KHR_lights_punctual extension
#[derive(Debug, Clone, PartialEq)]
pub enum GltfLightType {
    Directional,
    Point,
    Spot,
}

impl Default for GltfLightType {
    fn default() -> Self {
        GltfLightType::Point
    }
}

#[derive(Debug, Clone)]
pub struct GltfLight {
    pub name: String,
    pub light_type: GltfLightType,
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: Option<f32>,
    pub spot_outer_cone: Option<f32>,
    pub spot_inner_cone: Option<f32>,
}

impl Default for GltfLight {
    fn default() -> Self {
        Self {
            name: String::from("default"),
            light_type: GltfLightType::Point,
            color: [1.0, 1.0, 1.0],
            intensity: 1.0,
            range: None,
            spot_outer_cone: None,
            spot_inner_cone: None,
        }
    }
}

/// Node in the scene graph hierarchy
#[derive(Debug, Clone)]
pub struct GltfNode {
    pub name: String,
    pub mesh_index: Option<u32>,
    pub children: Vec<u32>,
    pub parent: Option<u32>,
    pub transform: Mat4,
    pub camera_index: Option<u32>,
    pub light_index: Option<u32>,
}

impl GltfScene {
    pub fn new() -> Self {
        Self {
            meshes: Vec::new(),
            materials: Vec::new(),
            nodes: Vec::new(),
            lights: Vec::new(),
            default_scene: 0,
        }
    }

    /// Total vertex count across all meshes
    pub fn total_vertices(&self) -> usize {
        self.meshes
            .iter()
            .map(|m| m.primitives.iter().map(|p| p.vertices.len()).sum::<usize>())
            .sum()
    }

    /// Total index count across all meshes
    pub fn total_indices(&self) -> usize {
        self.meshes
            .iter()
            .map(|m| m.primitives.iter().map(|p| p.indices.len()).sum::<usize>())
            .sum()
    }

    /// Get root nodes (nodes without parents)
    pub fn root_nodes(&self) -> Vec<&GltfNode> {
        self.nodes.iter().filter(|n| n.parent.is_none()).collect()
    }
}

impl Default for GltfScene {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for GltfMaterial {
    fn default() -> Self {
        Self {
            name: String::from("default"),
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic_factor: 0.0,
            roughness_factor: 1.0,
            emissive_factor: [0.0, 0.0, 0.0],
            alpha_mode: AlphaMode::Opaque,
            double_sided: false,
            alpha_cutoff: 0.5,
            base_color_texture: None,
            metallic_roughness_texture: None,
            normal_texture: None,
            occlusion_texture: None,
            emissive_texture: None,
        }
    }
}
