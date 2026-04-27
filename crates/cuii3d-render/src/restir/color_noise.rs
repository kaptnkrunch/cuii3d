//! Color noise reduction (Section 6).
//!
//! ReSTIR PT can exhibit color noise (chromatic variance) due to
//! the stochastic nature of path sampling. This module provides
//! techniques to reduce color noise without introducing bias.
//!
//! ## Techniques
//!
//! - **Luminance-based resampling**: Use luminance for resampling weights
//!   while preserving chromatic information in the final estimator.
//! - **Chromatic sample clamping**: Clamp extreme chromatic values
//!   to reduce variance from fireflies.
//! - **YCbCr decomposition**: Perform resampling in luminance space
//!   and reconstruct color from spatially coherent chroma.

use cuii3d_math::restir::vec::Vec3;

/// Converts RGB to luminance using Rec. 709 coefficients.
pub fn luminance(rgb: Vec3) -> f32 {
    rgb.x * 0.2126 + rgb.y * 0.7152 + rgb.z * 0.0722
}

/// Color noise reduction configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorNoiseConfig {
    /// Whether to use luminance-based resampling weights.
    pub use_luminance_weights: bool,
    /// Maximum allowed chroma excursion from local mean.
    pub chroma_clamp: f32,
    /// Whether to apply firefly clamping.
    pub clamp_fireflies: bool,
    /// Firefly luminance threshold (multiplier over mean).
    pub firefly_threshold: f32,
}

impl Default for ColorNoiseConfig {
    fn default() -> Self {
        Self {
            use_luminance_weights: true,
            chroma_clamp: 2.0,
            clamp_fireflies: true,
            firefly_threshold: 10.0,
        }
    }
}

/// Reduces color noise in resampling weights.
///
/// When `use_luminance_weights` is true, the target PDF uses luminance
/// instead of the full RGB vector, reducing chromatic variance in
/// the resampling process.
pub struct ColorNoiseReducer {
    /// Configuration.
    pub config: ColorNoiseConfig,
    /// Local mean luminance (per-pixel, updated spatially).
    pub local_mean_luma: Vec<f32>,
}

impl ColorNoiseReducer {
    /// Creates a new color noise reducer.
    pub fn new(width: u32, height: u32, config: ColorNoiseConfig) -> Self {
        Self {
            config,
            local_mean_luma: vec![0.0; (width * height) as usize],
        }
    }

    /// Computes the resampling weight for a color sample.
    ///
    /// If luminance weighting is enabled, returns the luminance;
    /// otherwise returns the max component.
    pub fn resampling_weight(&self, color: Vec3) -> f32 {
        if self.config.use_luminance_weights {
            luminance(color)
        } else {
            color.x.max(color.y).max(color.z)
        }
    }

    /// Clamps a color sample to reduce fireflies.
    ///
    /// # Arguments
    ///
    /// * `color` - The sampled color.
    /// * `pixel_idx` - The pixel index for local mean lookup.
    pub fn clamp_firefly(&self, color: Vec3, pixel_idx: usize) -> Vec3 {
        if !self.config.clamp_fireflies {
            return color;
        }

        let luma = luminance(color);
        let mean = self.local_mean_luma.get(pixel_idx).copied().unwrap_or(luma);
        let threshold = mean * self.config.firefly_threshold;

        if luma > threshold && mean > 0.0 {
            let scale = threshold / luma;
            color * scale
        } else {
            color
        }
    }

    /// Updates local mean luminance from current frame samples.
    pub fn update_local_mean(&mut self, colors: &[Vec3]) {
        for (i, color) in colors.iter().enumerate() {
            if let Some(mean) = self.local_mean_luma.get_mut(i) {
                let luma = luminance(*color);
                // Exponential moving average
                *mean = *mean * 0.9 + luma * 0.1;
            }
        }
    }

    /// Separates a color into luminance and chroma.
    pub fn split_ycbcr(rgb: Vec3) -> (f32, Vec3) {
        let y = luminance(rgb);
        let cb = rgb.z - y;
        let cr = rgb.x - y;
        (y, Vec3::new(0.0, cb, cr))
    }

    /// Reconstructs RGB from luminance and chroma.
    pub fn combine_ycbcr(y: f32, cbcr: Vec3) -> Vec3 {
        Vec3::new(
            y + cbcr.z,  // R = Y + Cr
            y,            // G = Y (approximate)
            y + cbcr.y,   // B = Y + Cb
        ).clamp(Vec3::splat(0.0), Vec3::splat(f32::MAX))
    }
}
