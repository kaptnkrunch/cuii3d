//! Light source definitions for ReSTIR.
//!
//! ReSTIR PT handles both direct illumination (DI) and global illumination (GI).
//! Lights are used for next event estimation (NEE) and as emissive surfaces.

use cuii3d_math::restir::vec::Vec3;
use cuii3d_math::restir::geometry::{Triangle, Sphere};

/// Opaque handle to a light in the scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(transparent)]
pub struct LightHandle(pub u32);

/// Types of light sources supported.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightType {
    /// Point light with omnidirectional emission.
    Point {
        /// Position in world space.
        position: Vec3,
        /// Intensity (radiant flux).
        intensity: Vec3,
    },
    /// Directional light (e.g., sun).
    Directional {
        /// Direction toward the light.
        direction: Vec3,
        /// Irradiance at normal incidence.
        irradiance: Vec3,
    },
    /// Spherical area light.
    Sphere {
        /// Sphere geometry.
        shape: Sphere,
        /// Emissive color.
        emission: Vec3,
    },
    /// Triangular mesh light (emissive surface).
    Triangle {
        /// The emissive triangle.
        triangle: EmissiveTriangle,
    },
    /// Environment / infinite area light.
    Environment {
        /// Average environment radiance (simplified).
        average_radiance: Vec3,
    },
}

/// A light source in the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    /// The type of light.
    pub light_type: LightType,
    /// Whether the light casts shadows.
    pub casts_shadows: bool,
    /// Whether the light is included in ReSTIR DI.
    pub use_in_restir_di: bool,
}

impl Light {
    /// Creates a point light.
    pub fn point(position: Vec3, intensity: Vec3) -> Self {
        Self {
            light_type: LightType::Point { position, intensity },
            casts_shadows: true,
            use_in_restir_di: true,
        }
    }

    /// Creates a directional light.
    pub fn directional(direction: Vec3, irradiance: Vec3) -> Self {
        Self {
            light_type: LightType::Directional { direction: direction.normalize_or(Vec3::NEG_Z), irradiance },
            casts_shadows: true,
            use_in_restir_di: true,
        }
    }

    /// Evaluates the emitted radiance in a given direction.
    pub fn evaluate(&self, _point: Vec3, _direction: Vec3) -> Vec3 {
        match &self.light_type {
            LightType::Point { intensity, .. } => *intensity,
            LightType::Directional { irradiance, .. } => *irradiance,
            LightType::Sphere { emission, .. } => *emission,
            LightType::Triangle { triangle } => triangle.emission,
            LightType::Environment { average_radiance } => *average_radiance,
        }
    }
}

/// An emissive triangle for area lighting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmissiveTriangle {
    /// The underlying triangle geometry.
    pub triangle: Triangle,
    /// Emissive color.
    pub emission: Vec3,
    /// Emissive intensity.
    pub intensity: f32,
}

impl EmissiveTriangle {
    /// Creates an emissive triangle.
    pub fn new(triangle: Triangle, emission: Vec3, intensity: f32) -> Self {
        Self { triangle, emission, intensity }
    }

    /// Returns the total emitted power.
    pub fn power(&self) -> Vec3 {
        self.emission * self.intensity * self.triangle.area() * std::f32::consts::PI
    }
}
