use cuii3d_common::render_types::{PbrMaterial, PbrVertex};
use glam::Vec3;

pub fn default_pbr_material() -> PbrMaterial {
    PbrMaterial {
        albedo: Vec3::new(0.8, 0.8, 0.8).into(),
        metallic: 0.0,
        roughness: 0.5,
        emissive: Vec3::ZERO.into(),
        ao: 1.0,
    }
}

pub fn create_pbr_vertex(position: Vec3, normal: Vec3, uv: (f32, f32)) -> PbrVertex {
    PbrVertex {
        position: [position.x, position.y, position.z],
        normal: [normal.x, normal.y, normal.z],
        uv: [uv.0, uv.1],
    }
}
