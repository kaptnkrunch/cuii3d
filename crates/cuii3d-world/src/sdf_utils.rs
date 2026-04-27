//! SDF primitive construction utilities.
use cuii3d_common::sdf_types::{SdfPrimitive, SdfPrimitiveKind, SdfOp, SdfPrimitiveDef};

pub struct SdfUtils;

impl SdfUtils {
    pub fn with_op(mut prim: SdfPrimitive, op: SdfOp) -> SdfPrimitive {
        prim.op = op;
        prim
    }

    pub fn sphere(center: [f32; 3], radius: f32, _emissive: [f32; 3]) -> SdfPrimitive {
        SdfPrimitive {
            kind: SdfPrimitiveKind::Sphere { center, radius },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [0.0, 0.0, 0.0, 0.0],
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn cube(center: [f32; 3], half_extents: [f32; 3], _emissive: [f32; 3]) -> SdfPrimitive {
        SdfPrimitive {
            kind: SdfPrimitiveKind::Cube { center, half_extents },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], 0.0],
            params: [half_extents[0], half_extents[1], half_extents[2], 0.0],
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn round_cube(center: [f32; 3], half_extents: [f32; 3], radius: f32, _emissive: [f32; 3]) -> SdfPrimitive {
        SdfPrimitive {
            kind: SdfPrimitiveKind::RoundCube { center, half_extents, radius },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [half_extents[0], half_extents[1], half_extents[2], 0.0],
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn cylinder(center: [f32; 3], radius: f32, height: f32, _emissive: [f32; 3]) -> SdfPrimitive {
        SdfPrimitive {
            kind: SdfPrimitiveKind::Cylinder { center, radius, height },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [height, 0.0, 0.0, 0.0],
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn capsule(a: [f32; 3], b: [f32; 3], radius: f32, _emissive: [f32; 3]) -> SdfPrimitive {
        SdfPrimitive {
            kind: SdfPrimitiveKind::Capsule { a, b, radius },
            op: SdfOp::Union,
            center: [a[0], a[1], a[2], radius],
            params: [b[0], b[1], b[2], 0.0],
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn sphere_def(center: [f32; 3], radius: f32, emissive: [f32; 3]) -> SdfPrimitiveDef {
        SdfPrimitiveDef {
            kind: SdfPrimitiveKind::Sphere { center, radius },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [0.0, 0.0, 0.0, 0.0],
            emissive,
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn cube_def(center: [f32; 3], half_extents: [f32; 3], emissive: [f32; 3]) -> SdfPrimitiveDef {
        SdfPrimitiveDef {
            kind: SdfPrimitiveKind::Cube { center, half_extents },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], 0.0],
            params: [half_extents[0], half_extents[1], half_extents[2], 0.0],
            emissive,
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn round_box_def(center: [f32; 3], half_extents: [f32; 3], radius: f32, emissive: [f32; 3]) -> SdfPrimitiveDef {
        SdfPrimitiveDef {
            kind: SdfPrimitiveKind::RoundCube { center, half_extents, radius },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [half_extents[0], half_extents[1], half_extents[2], 0.0],
            emissive,
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn cylinder_def(center: [f32; 3], radius: f32, height: f32, emissive: [f32; 3]) -> SdfPrimitiveDef {
        SdfPrimitiveDef {
            kind: SdfPrimitiveKind::Cylinder { center, radius, height },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [height, 0.0, 0.0, 0.0],
            emissive,
            material: [1.0; 3],
            animated: false,
        }
    }

    pub fn capsule_def(a: [f32; 3], b: [f32; 3], radius: f32, emissive: [f32; 3]) -> SdfPrimitiveDef {
        SdfPrimitiveDef {
            kind: SdfPrimitiveKind::Capsule { a, b, radius },
            op: SdfOp::Union,
            center: [a[0], a[1], a[2], radius],
            params: [b[0], b[1], b[2], 0.0],
            emissive,
            material: [1.0; 3],
            animated: false,
        }
    }
}
