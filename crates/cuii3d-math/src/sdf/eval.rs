//! SDF evaluation logic.

use glam::{Vec3, Vec4, Vec3Swizzles};
use cuii3d_common::sdf_types::{SdfPrimitive, SdfPrimitiveKind, SdfOp};

/// Evaluate a single SDF primitive given its data.
pub fn eval_primitive(prim: SdfPrimitive, q: Vec3) -> f32 {
    let q_rel = q - Vec3::new(prim.center[0], prim.center[1], prim.center[2]);
    match prim.kind {

        SdfPrimitiveKind::Sphere { radius, .. } => q_rel.length() - radius,
        SdfPrimitiveKind::Cube { half_extents, .. } => {
            let h = Vec3::from_slice(&half_extents);
            let d = q_rel.abs() - h;
            d.max(Vec3::ZERO).length() + d.max_element().min(0.0)
        }
        SdfPrimitiveKind::RoundCube { half_extents, radius, .. } => {
            let h = Vec3::from_slice(&half_extents);
            let d = q_rel.abs() - h;
            (d.max(Vec3::ZERO).length() + d.max_element().min(0.0)) - radius
        }
        SdfPrimitiveKind::Plane { normal, distance } => {
            q_rel.dot(Vec3::from_slice(&normal)) - distance
        }
        SdfPrimitiveKind::Capsule { a, b, radius, .. } => {
            let ba = Vec3::from_slice(&a) - Vec3::from_slice(&b);
            let pa = q_rel;
            let h = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
            (pa - ba * h).length() - radius
        }
        SdfPrimitiveKind::Torus { radii, .. } => {
            let major = radii[0];
            let minor = radii[1];

            let p = Vec3::new(
                q_rel.x.hypot(q_rel.y) - major,
                q_rel.z.abs() - minor,
                0.0,
            );
            p.length() - prim.center[3]
        }
        SdfPrimitiveKind::Cylinder { radius, height, .. } => {
            let d = q_rel.xy().length() - radius;
            let d2 = d.abs() - radius;
            let dz = q_rel.z.abs() - height * 0.5;
            let inside = (d < 0.0) && (dz < 0.0);
            if inside {
                d.hypot(dz)
            } else {
                d2.max(dz).max(0.0)
            }
        }
        SdfPrimitiveKind::Ellipsoid { radii, .. } => {
            let r = Vec3::from_slice(&radii);
             (q_rel / r).length() - prim.center[3]
        }
    }
}
