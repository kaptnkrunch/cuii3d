//! Rendering-related types shared across the engine.


/// PBR Material properties
#[derive(Debug, Clone)]
pub struct PbrMaterial {
    /// Base color/albedo (RGB)
    pub albedo: [f32; 3],
    /// Metallic factor (0.0 = dielectric, 1.0 = metallic)
    pub metallic: f32,
    /// Roughness factor (0.0 = smooth, 1.0 = rough)
    pub roughness: f32,
    /// Emissive color (RGB) - for self-illumination
    pub emissive: [f32; 3],
    /// Ambient occlusion (optional)
    pub ao: f32,
}

/// Vertex data for PBR rendering
#[derive(Debug, Clone, Copy)]
pub struct PbrVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}
