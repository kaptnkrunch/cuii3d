pub mod scene;
pub mod packed;
pub mod eval;
pub use scene::*;

pub fn combine_sdf(d1: f32, op: cuii3d_common::sdf_types::SdfOp, d2: f32) -> f32 {
    match op {
        cuii3d_common::sdf_types::SdfOp::Union => d1.min(d2),
        cuii3d_common::sdf_types::SdfOp::Subtract => d1.max(-d2),
        cuii3d_common::sdf_types::SdfOp::Intersect => d1.max(d2),
        cuii3d_common::sdf_types::SdfOp::SmoothUnion => {
            let k = 0.1;
            let h = 0.5 + 0.5 * (d2 - d1) / k;
            let h = h.clamp(0.0, 1.0);
            (1.0 - h) * d1 + h * d2 - k * h * (1.0 - h)
        }
    }
}

pub fn calculate_torus_pulse(time: f32) -> f32 {
    1.0 + 0.2 * (time * 1.4).sin()
}

pub fn calculate_sphere_material(time: f32) -> [f32; 3] {
    let t = time * 0.8;
    [
        0.2 + 0.1 * t.sin(),
        0.9 + 0.05 * (t * 1.3).sin(),
        1.0,
    ]
}
