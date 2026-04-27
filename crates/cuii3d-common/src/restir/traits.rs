//! Core traits defining the ReSTIR algorithmic contract.
//!
//! These traits abstract over the mathematical operations required
//! for resampled importance sampling, shift mappings, and unbiased
//! Monte Carlo estimation.

use crate::restir::error::Result;

/// A type that can participate in resampled importance sampling (RIS).
///
/// RIS draws candidates from a source distribution and selects one
/// proportional to resampling weights. This trait abstracts over
/// the candidate generation and weight computation.
pub trait Resamplable {
    /// The target probability density function (PDF) value.
    ///
    /// In ReSTIR, this is typically `p̂(x) ≈ f(x)`, the integrand
    /// without the visibility term or with approximations.
    fn target_pdf(&self) -> f32;

    /// The source PDF from which this candidate was sampled.
    fn source_pdf(&self) -> f32;

    /// Computes the resampling weight: `w = (1/M) * p̂(X) / p(X)`.
    fn resampling_weight(&self, m_inv: f32) -> f32 {
        let p = self.source_pdf();
        if p > 0.0 {
            m_inv * self.target_pdf() / p
        } else {
            0.0
        }
    }
}

/// A type that supports shift mapping between domains.
///
/// In GRIS (Generalized RIS), samples from different pixels/domains
/// are mapped to the target domain via bijective shift mappings `T`.
/// The Jacobian determinant `|∂T/∂X|` accounts for the change of measure.
pub trait ShiftMappable {
    /// The type representing a shifted sample in the target domain.
    type Shifted;

    /// Attempts to shift this sample into the target domain.
    ///
    /// Returns the shifted sample and the absolute value of the
    /// Jacobian determinant `|∂T/∂X|`.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the shift is invalid (e.g., invertibility check
    /// fails, occlusion detected, reconnection criteria not met).
    fn shift(&self, target_pixel: PixelCoord) -> Result<(Self::Shifted, f32)>;
}

/// Marker trait for unbiased Monte Carlo estimators.
///
/// An estimator satisfies `E[f(X) * W_X] = ∫ f(x) dx` where `W_X`
/// is the unbiased contribution weight.
pub trait UnbiasedEstimator {
    /// Evaluates the integrand `f(x)`.
    fn integrand(&self) -> f32;

    /// Returns the unbiased contribution weight `W_X`.
    fn contribution_weight(&self) -> f32;

    /// Computes the unbiased estimate: `f(X) * W_X`.
    fn estimate(&self) -> f32 {
        self.integrand() * self.contribution_weight()
    }
}

use crate::restir::types::PixelCoord;
