//! Sample representations for ReSTIR path tracing.
//!
//! This module defines the core sample types: candidates, paths,
//! and their associated weights and technique tags.

/// Identifies the sampling technique used to generate a path vertex.
///
/// ReSTIR PT splits the path space integral between BSDF sampling
/// and next event estimation (NEE). This tag is required for
/// correct multiple importance sampling (MIS) weighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TechniqueTag {
    /// Vertex sampled via BSDF continuation ray.
    Bsdf = 0,
    /// Vertex sampled via next event estimation (light sampling).
    Nee = 1,
}

/// A candidate sample drawn from some source distribution.
///
/// In the initial RIS pass, many candidates are generated per pixel
/// and one is selected via weighted reservoir sampling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CandidateSample {
    /// Target PDF value `p̂(x)`.
    pub target_pdf: f32,
    /// Source PDF value `p(x)`.
    pub source_pdf: f32,
    /// Unbiased contribution weight from prior resampling passes.
    pub contribution_weight: f32,
    /// Technique tag for MIS weighting.
    pub technique: TechniqueTag,
}

/// A resampling weight with associated metadata.
///
/// Used during GRIS passes to accumulate weights and compute
/// the output contribution weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SampleWeight {
    /// The raw resampling weight `w_i`.
    pub value: f32,
    /// MIS weight `m_i(y_i)` for domain coverage normalization.
    pub mis_weight: f32,
    /// Jacobian determinant `|∂T_i / ∂X_i|`.
    pub jacobian: f32,
}

impl SampleWeight {
    /// Computes the combined GRIS weight: `m_i(y_i) * p̂(y_i) * W_Xi * |∂T/∂X|`.
    pub fn gris_weight(&self, target_pdf: f32, contribution_weight: f32) -> f32 {
        self.mis_weight * target_pdf * contribution_weight * self.jacobian
    }
}
