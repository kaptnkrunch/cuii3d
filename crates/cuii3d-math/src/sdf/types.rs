//! SDF types shared between common and math crates.

use glam::Vec4;

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SdfKind {
    Sphere = 0,
    Cube = 1,
    RoundCube = 2,
    Capsule = 3,
    Torus = 4,
    Cylinder = 5,
    Ellipsoid = 6,
}

impl From<cuii3d_common::sdf_types::SdfKind> for SdfKind {
    fn from(kind: cuii3d_common::sdf_types::SdfKind) -> Self {
        match kind {
            cuii3d_common::sdf_types::SdfKind::Sphere => SdfKind::Sphere,
            cuii3d_common::sdf_types::SdfKind::Cube => SdfKind::Cube,
            cuii3d_common::sdf_types::SdfKind::RoundCube => SdfKind::RoundCube,
            cuii3d_common::sdf_types::SdfKind::Capsule => SdfKind::Capsule,
            cuii3d_common::sdf_types::SdfKind::Torus => SdfKind::Torus,
            cuii3d_common::sdf_types::SdfKind::Cylinder => SdfKind::Cylinder,
            cuii3d_common::sdf_types::SdfKind::Ellipsoid => SdfKind::Ellipsoid,
        }
    }
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SdfOp {
    Union = 0,
    SmoothUnion = 1,
    Subtract = 2,
    Intersect = 3,
}

impl From<cuii3d_common::sdf_types::SdfOp> for SdfOp {
    fn from(op: cuii3d_common::sdf_types::SdfOp) -> Self {
        match op {
            cuii3d_common::sdf_types::SdfOp::Union => SdfOp::Union,
            cuii3d_common::sdf_types::SdfOp::SmoothUnion => SdfOp::SmoothUnion,
            cuii3d_common::sdf_types::SdfOp::Subtract => SdfOp::Subtract,
            cuii3d_common::sdf_types::SdfOp::Intersect => SdfOp::Intersect,
        }
    }
}

/// Shared SDF primitive definition — matches `cuii3d_common::sdf_types::SdfPrimitiveDef`.
#[derive(Debug, Clone)]
pub struct SdfPrimitiveDef {
    pub kind: SdfKind,
    pub op: SdfOp,
    pub center: Vec4,
    pub params: Vec4,
}

impl Default for SdfPrimitiveDef {
    fn default() -> Self {
        Self {
            kind: SdfKind::Sphere,
            op: SdfOp::Union,
            center: Vec4::ZERO,
            params: Vec4::ZERO,
        }
    }
}
