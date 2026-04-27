//! Probability density function (PDF) types and conversions.
//!
//! ReSTIR requires careful book-keeping of PDFs in different measures:
//! solid angle, area, and directional. This module provides type-safe
//! wrappers to prevent mixing PDF measures.

use crate::restir::vec::Vec3;
use crate::restir::geometry::HitInfo;

/// A PDF value in an unspecified measure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PdfValue(pub f32);

/// PDF with respect to solid angle.
///
/// Used for BSDF sampling and light sampling directions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidAnglePdf(pub f32);

/// PDF with respect to surface area.
///
/// Used for sampling points on light sources.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaPdf(pub f32);

/// PDF with respect to direction (cosine-weighted hemisphere).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectionalPdf(pub f32);

/// Trait for types that can evaluate a PDF.
pub trait Pdf {
    /// Evaluates the PDF for a given outgoing direction.
    fn evaluate(&self, wi: Vec3, wo: Vec3, normal: Vec3) -> PdfValue;
}

/// Converts an area PDF to a solid angle PDF using the geometry term.
///
/// `p_ω(x' → x) = p_A(x') * |x - x'|^2 / |cos θ'|`
pub fn area_to_solid_angle(area_pdf: AreaPdf, hit: &HitInfo, light_point: Vec3) -> SolidAnglePdf {
    let dist_sq = (hit.point - light_point).length_squared();
    let cos_theta = ((light_point - hit.point).normalize_or(Vec3::Z))
        .dot(hit.normal)
        .abs()
        .max(1e-6);
    SolidAnglePdf(area_pdf.0 * dist_sq / cos_theta)
}

/// Converts a solid angle PDF to an area PDF.
pub fn solid_angle_to_area(solid_angle_pdf: SolidAnglePdf, hit: &HitInfo, light_point: Vec3) -> AreaPdf {
    let dist_sq = (hit.point - light_point).length_squared();
    let cos_theta = ((light_point - hit.point).normalize_or(Vec3::Z))
        .dot(hit.normal)
        .abs()
        .max(1e-6);
    AreaPdf(solid_angle_pdf.0 * cos_theta / dist_sq)
}
