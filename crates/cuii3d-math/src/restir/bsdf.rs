//! BSDF models and sampling for ReSTIR path tracing.
//!
//! ReSTIR PT evaluates a single BSDF lobe at each vertex to enable
//! separate shift mappings per lobe. This module provides the lobe
//! abstraction and common microfacet/lambertian models.

use crate::restir::vec::Vec3;
use crate::restir::pdf::{Pdf, PdfValue, SolidAnglePdf};
use crate::restir::sampling::sample_hemisphere_cosine;

/// Identifies a BSDF lobe type.
///
/// ReSTIR PT uses single-lobe evaluation to simplify shift mappings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BsdfLobe {
    /// Ideal diffuse (Lambertian) reflection.
    Diffuse,
    /// Glossy/specular reflection using microfacet model.
    Glossy {
        /// Surface roughness parameter (0 = mirror, 1 = diffuse).
        roughness: f32
    },
    /// Perfect specular reflection (delta distribution).
    Specular,
    /// Transmission/refraction.
    Transmission {
        /// Surface roughness for transmission lobe.
        roughness: f32,
        /// Index of refraction.
        ior: f32
    },
}

impl BsdfLobe {
    /// Returns the roughness parameter for this lobe, if applicable.
    pub fn roughness(&self) -> f32 {
        match self {
            BsdfLobe::Diffuse => 1.0,
            BsdfLobe::Glossy { roughness } => *roughness,
            BsdfLobe::Specular => 0.0,
            BsdfLobe::Transmission { roughness, .. } => *roughness,
        }
    }

    /// Returns true if this lobe is specular (delta or near-delta).
    pub fn is_specular(&self) -> bool {
        match self {
            BsdfLobe::Specular => true,
            BsdfLobe::Glossy { roughness } => *roughness < 1e-3,
            BsdfLobe::Transmission { roughness, .. } => *roughness < 1e-3,
            _ => false,
        }
    }

    /// Returns true if this lobe is diffuse or sufficiently rough.
    pub fn is_rough(&self, threshold: f32) -> bool {
        self.roughness() >= threshold
    }
}

/// A sampled BSDF direction with PDF and throughput.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BsdfSample {
    /// Outgoing direction `ω_o` in local shading frame.
    pub wo: Vec3,
    /// PDF with respect to solid angle.
    pub pdf: SolidAnglePdf,
    /// BSDF throughput `f(ω_i, ω_o) * |cos θ_o| / pdf`.
    pub throughput: Vec3,
    /// The lobe that was sampled.
    pub lobe: BsdfLobe,
}

/// Lambertian (diffuse) BSDF.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LambertianBsdf {
    /// Albedo / diffuse reflectance.
    pub albedo: Vec3,
}

impl LambertianBsdf {
    /// Creates a new Lambertian BSDF.
    pub fn new(albedo: Vec3) -> Self {
        Self { albedo }
    }

    /// Samples the BSDF using cosine-weighted hemisphere sampling.
    pub fn sample(&self, u1: f32, u2: f32) -> BsdfSample {
        let wo = sample_hemisphere_cosine(u1, u2);
        let pdf = SolidAnglePdf(wo.z.max(0.0) / std::f32::consts::PI);
        let throughput = self.albedo; // f * cos / pdf = (albedo/π) * cos / (cos/π) = albedo
        BsdfSample { wo, pdf, throughput, lobe: BsdfLobe::Diffuse }
    }
}

impl Pdf for LambertianBsdf {
    fn evaluate(&self, _wi: Vec3, wo: Vec3, _normal: Vec3) -> PdfValue {
        // In local frame, normal is (0,0,1)
        let cos_theta = wo.z.max(0.0);
        PdfValue(cos_theta / std::f32::consts::PI)
    }
}

/// Trowbridge-Reitz (GGX) microfacet BSDF.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicrofacetBsdf {
    /// Base color / albedo.
    pub albedo: Vec3,
    /// Roughness parameter `α` (0 = perfect mirror, 1 = very rough).
    pub roughness: f32,
    /// Metallic factor (0 = dielectric, 1 = metal).
    pub metallic: f32,
}

impl MicrofacetBsdf {
    /// Creates a new microfacet BSDF.
    pub fn new(albedo: Vec3, roughness: f32, metallic: f32) -> Self {
        Self { albedo, roughness: roughness.max(0.001), metallic: metallic.clamp(0.0, 1.0) }
    }

    /// GGX normal distribution function (NDF).
    fn ndf(&self, nh: f32) -> f32 {
        let a2 = self.roughness * self.roughness;
        let nh2 = nh * nh;
        let denom = nh2 * (a2 - 1.0) + 1.0;
        a2 / (std::f32::consts::PI * denom * denom)
    }

    /// Smith geometry term G1 for GGX.
    #[allow(dead_code)]
    fn g1(&self, nv: f32) -> f32 {
        let a2 = self.roughness * self.roughness;
        let denom = nv + (a2 + (1.0 - a2) * nv * nv).sqrt();
        2.0 * nv / denom
    }
}

impl Pdf for MicrofacetBsdf {
    fn evaluate(&self, wi: Vec3, wo: Vec3, _normal: Vec3) -> PdfValue {
        let wh = (wi + wo).normalize_or(Vec3::Z);
        let nh = wh.z.abs().max(1e-6);
        let ndf = self.ndf(nh);
        let pdf = ndf * nh / (4.0 * wo.dot(wh).abs().max(1e-6));
        PdfValue(pdf.max(0.0))
    }
}
