//! Shared SDF types used by render and physics systems.

/// Layer categorization for SDF primitives to separate world geometry from items/effects.

pub struct MapSdfScene {
    pub primitives: Vec<SdfPrimitive>,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SdfLayer {
    World,
    Item,
    Effect,
}

/// Primitive type tag.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfKind {
    Sphere = 0,
    Cube = 1,
    RoundCube = 2,
    Capsule = 3,
    Torus = 4,
    Cylinder = 5,
    Ellipsoid = 6,
}

/// CSG operation applied between this primitive and the accumulated scene SDF.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfOp {
    Union = 0,
    SmoothUnion = 1, // param = smooth radius
    Subtract = 2,
    Intersect = 3,
}

#[derive(Debug, Clone, Copy)]
pub struct SdfPrimitive {
    pub kind: SdfPrimitiveKind,
    pub op: SdfOp,
    pub center: [f32; 4],
    pub params: [f32; 4],
    pub material: [f32; 3],
    pub animated: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum SdfPrimitiveKind {
    Sphere { center: [f32; 3], radius: f32 },
    Cube { center: [f32; 3], half_extents: [f32; 3] },
    RoundCube { center: [f32; 3], half_extents: [f32; 3], radius: f32 },
    Plane { normal: [f32; 3], distance: f32 },
    Cylinder { center: [f32; 3], radius: f32, height: f32 },
    Torus { center: [f32; 3], radii: [f32; 2] },
    Capsule { a: [f32; 3], b: [f32; 3], radius: f32 },
    Ellipsoid { center: [f32; 3], radii: [f32; 3] },
}

#[derive(Debug, Clone, Copy)]
pub struct SdfPrimitiveDef {
    pub kind: SdfPrimitiveKind,
    pub op: SdfOp,
    pub center: [f32; 4],
    pub params: [f32; 4],
    pub emissive: [f32; 3],
    pub material: [f32; 3],
    pub animated: bool,
}

impl SdfPrimitiveDef {
    pub fn sphere(center: [f32; 3], radius: f32, emissive: [f32; 3]) -> Self {
        Self {
            kind: SdfPrimitiveKind::Sphere { center, radius },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [0.0; 4],
            emissive,
            material: [0.5; 3],
            animated: false,
        }
    }

    pub fn cylinder(center: [f32; 3], radius: f32, height: f32, emissive: [f32; 3]) -> Self {
        Self {
            kind: SdfPrimitiveKind::Cylinder { center, radius, height },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [height, 0.0, 0.0, 0.0],
            emissive,
            material: [0.5; 3],
            animated: false,
        }
    }

    pub fn round_box(center: [f32; 3], half_extents: [f32; 3], radius: f32, emissive: [f32; 3]) -> Self {
        Self {
            kind: SdfPrimitiveKind::RoundCube { center, half_extents, radius },
            op: SdfOp::Union,
            center: [center[0], center[1], center[2], radius],
            params: [half_extents[0], half_extents[1], half_extents[2], 0.0],
            emissive,
            material: [0.5; 3],
            animated: false,
        }
    }

    pub fn capsule(a: [f32; 3], b: [f32; 3], radius: f32, emissive: [f32; 3]) -> Self {
        Self {
            kind: SdfPrimitiveKind::Capsule { a, b, radius },
            op: SdfOp::Union,
            center: [a[0], a[1], a[2], radius],
            params: [b[0], b[1], b[2], 0.0],
            emissive,
            material: [0.5; 3],
            animated: false,
        }
    }

    pub fn with_op(mut self, op: SdfOp) -> Self {
        self.op = op;
        self
    }
}

