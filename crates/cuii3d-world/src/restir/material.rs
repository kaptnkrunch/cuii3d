//! Material definitions and registry.
//!
//! Materials in ReSTIR PT use a Disney-style principled BSDF model
//! with single-lobe evaluation for shift mapping compatibility.

use cuii3d_math::restir::vec::Vec3;
use cuii3d_math::restir::bsdf::BsdfLobe;
use hashbrown::HashMap;

/// Opaque handle to a material in the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(transparent)]
pub struct MaterialHandle(pub u32);

/// Material definition using a simplified Disney principled model.
///
/// ReSTIR PT evaluates one BSDF lobe at a time. The material stores
/// parameters for all lobes, and the renderer selects which lobe to
/// sample based on the path's random numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// Base color / albedo.
    pub base_color: Vec3,
    /// Metallic factor (0 = dielectric, 1 = metal).
    pub metallic: f32,
    /// Roughness parameter (0 = perfect mirror, 1 = diffuse).
    pub roughness: f32,
    /// Specular tint (colored specular for dielectrics).
    pub specular_tint: f32,
    /// Index of refraction for transmission.
    pub ior: f32,
    /// Transmission / opacity (0 = opaque, 1 = fully transparent).
    pub transmission: f32,
    /// Emissive color (for area lights).
    pub emission: Vec3,
    /// Emissive intensity.
    pub emission_intensity: f32,
}

impl Material {
    /// Creates a default diffuse material.
    pub fn diffuse(albedo: Vec3) -> Self {
        Self {
            base_color: albedo,
            metallic: 0.0,
            roughness: 1.0,
            specular_tint: 0.0,
            ior: 1.5,
            transmission: 0.0,
            emission: Vec3::ZERO,
            emission_intensity: 0.0,
        }
    }

    /// Creates a default metallic material.
    pub fn metal(albedo: Vec3, roughness: f32) -> Self {
        Self {
            base_color: albedo,
            metallic: 1.0,
            roughness,
            specular_tint: 0.0,
            ior: 1.5,
            transmission: 0.0,
            emission: Vec3::ZERO,
            emission_intensity: 0.0,
        }
    }

    /// Creates an emissive material.
    pub fn emissive(color: Vec3, intensity: f32) -> Self {
        Self {
            base_color: Vec3::ZERO,
            metallic: 0.0,
            roughness: 1.0,
            specular_tint: 0.0,
            ior: 1.5,
            transmission: 0.0,
            emission: color,
            emission_intensity: intensity,
        }
    }

    /// Returns true if this material emits light.
    pub fn is_emissive(&self) -> bool {
        self.emission_intensity > 0.0 && self.emission != Vec3::ZERO
    }

    /// Selects a BSDF lobe based on the material properties and a random value.
    ///
    /// This implements the single-lobe selection required by ReSTIR PT.
    /// The random value `u` determines which lobe is sampled.
    pub fn select_lobe(&self, u: f32, _wi: Vec3) -> BsdfLobe {
        let t = self.transmission;
        let m = self.metallic;

        if u < t {
            BsdfLobe::Transmission { roughness: self.roughness, ior: self.ior }
        } else if u < t + m {
            BsdfLobe::Glossy { roughness: self.roughness }
        } else if self.roughness < 0.01 {
            BsdfLobe::Specular
        } else {
            BsdfLobe::Diffuse
        }
    }

    /// Returns the probability of selecting each lobe.
    pub fn lobe_probabilities(&self) -> [f32; 4] {
        let t = self.transmission;
        let m = self.metallic;
        let s = if self.roughness < 0.01 { 1.0 - t - m } else { 0.0 };
        let d = 1.0 - t - m - s;
        [t, m, s, d]
    }
}

/// Registry mapping handles to material definitions.
#[derive(Debug, Clone, Default)]
pub struct MaterialRegistry {
    materials: HashMap<u32, Material>,
    next_id: u32,
}

impl MaterialRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a material and returns a handle.
    pub fn register(&mut self, material: Material) -> MaterialHandle {
        let id = self.next_id;
        self.next_id += 1;
        self.materials.insert(id, material);
        MaterialHandle(id)
    }

    /// Looks up a material by handle.
    pub fn get(&self, handle: MaterialHandle) -> Option<&Material> {
        self.materials.get(&handle.0)
    }
}
