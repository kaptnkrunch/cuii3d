//! SDF primitive construction utilities.
use glam::Vec3;
use cuii3d_common::sdf_types::{SdfPrimitiveDef, SdfPrimitiveKind, SdfOp};

pub fn create_sphere(center: Vec3, radius: f32, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::Sphere { center: center.into(), radius },
        op: SdfOp::Union,
        center: [center.x, center.y, center.z, radius],
        params: [0.0, 0.0, 0.0, 0.0],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn create_smooth_sphere(center: Vec3, radius: f32, blend_k: f32, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::Sphere { center: center.into(), radius },
        op: SdfOp::SmoothUnion,
        center: [center.x, center.y, center.z, blend_k],
        params: [radius, 0.0, 0.0, 0.0],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn create_box(center: Vec3, half: Vec3, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::Cube { center: center.into(), half_extents: half.into() },
        op: SdfOp::Union,
        center: [center.x, center.y, center.z, 0.0],
        params: [half.x, half.y, half.z, 0.0],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn create_round_box(center: Vec3, half: Vec3, r: f32, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::RoundCube { center: center.into(), half_extents: half.into(), radius: r },
        op: SdfOp::Union,
        center: [center.x, center.y, center.z, 0.0],
        params: [half.x, half.y, half.z, r],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn create_capsule(a: Vec3, b: Vec3, radius: f32, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::Capsule { a: a.into(), b: b.into(), radius },
        op: SdfOp::Union,
        center: [a.x, a.y, a.z, radius],
        params: [b.x - a.x, b.y - a.y, b.z - a.z, 0.0],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn create_torus(center: Vec3, major_r: f32, minor_r: f32, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::Torus { center: center.into(), radii: [major_r, minor_r] },
        op: SdfOp::Union,
        center: [center.x, center.y, center.z, 0.0],
        params: [major_r, minor_r, 0.0, 0.0],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn create_cylinder(center: Vec3, radius: f32, half_h: f32, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::Cylinder { center: center.into(), radius, height: half_h * 2.0 },
        op: SdfOp::Union,
        center: [center.x, center.y, center.z, radius],
        params: [radius, half_h, 0.0, 0.0],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn create_ellipsoid(center: Vec3, radii: Vec3, emissive: Vec3) -> SdfPrimitiveDef {
    SdfPrimitiveDef {
        kind: SdfPrimitiveKind::Ellipsoid { center: center.into(), radii: radii.into() },
        op: SdfOp::Union,
        center: [center.x, center.y, center.z, 0.0],
        params: [radii.x, radii.y, radii.z, 0.0],
        emissive: emissive.into(),
        material: [1.0; 3],
        animated: false,
    }
}

pub fn set_animated(mut primitive: SdfPrimitiveDef) -> SdfPrimitiveDef {
    primitive.animated = true;
    primitive
}

pub fn set_op(mut primitive: SdfPrimitiveDef, op: SdfOp) -> SdfPrimitiveDef {
    primitive.op = op;
    primitive
}


pub fn set_roughness(mut primitive: SdfPrimitiveDef, r: f32) -> SdfPrimitiveDef {
    primitive.material[0] = r;
    primitive
}
