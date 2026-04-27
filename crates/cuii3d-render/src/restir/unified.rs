//! Unified direct and indirect illumination (Section 6).
//!
//! The original ReSTIR PT skipped direct illumination (DI) paths and
//! assumed a separate DI sampling method. This unification brings
//! both direct and global illumination into the same reservoir
//! framework, improving quality and simplifying the pipeline.
//!
//! ## Benefits
//!
//! - **Simpler pipeline**: One reservoir per pixel handles all light transport.
//! - **Better quality**: DI and GI samples compete in the same RIS pass,
//!   naturally allocating samples where they matter most.
//! - **Reduced overhead**: No separate DI buffer or compositing step.
//!
//! ## Implementation
//!
//! Each path sample is tagged with its `TechniqueTag` (NEE or BSDF).
//! The target PDF `p̂(x̄)` includes both direct and indirect contributions.
//! MIS weights split the path space between techniques correctly.

use cuii3d_common::restir::sample::TechniqueTag;
use crate::restir::path::Path;
use crate::restir::reservoir::{PathReservoir, PathSample};
use cuii3d_math::restir::vec::Vec3;

/// A unified reservoir that handles both direct and indirect illumination.
///
/// This replaces separate DI and GI reservoirs with a single reservoir
/// per pixel. The path sample stores the technique tag so that MIS
/// weighting can correctly account for the sampling strategy.
#[derive(Debug, Clone, PartialEq)]
pub struct UnifiedReservoir {
    /// The underlying path reservoir.
    pub reservoir: PathReservoir,
    /// Separate weight for direct illumination contribution.
    pub direct_weight: f32,
    /// Separate weight for indirect illumination contribution.
    pub indirect_weight: f32,
}

impl UnifiedReservoir {
    /// Creates an empty unified reservoir.
    pub fn empty() -> Self {
        Self {
            reservoir: PathReservoir::empty(),
            direct_weight: 0.0,
            indirect_weight: 0.0,
        }
    }

    /// Returns the total estimated radiance (direct + indirect).
    pub fn estimated_radiance(&self) -> Vec3 {
        if let Some(sample) = self.reservoir.sample() {
            let contrib = sample.path.vertices.last()
                .map(|v| v.accumulated_throughput)
                .unwrap_or(Vec3::ZERO);
            contrib * self.reservoir.reservoir.contribution_weight(sample.target_pdf)
        } else {
            Vec3::ZERO
        }
    }

    /// Returns the dominant technique (DI or GI) based on weights.
    pub fn dominant_technique(&self) -> Option<TechniqueTag> {
        if self.direct_weight > self.indirect_weight {
            Some(TechniqueTag::Nee)
        } else if self.indirect_weight > 0.0 {
            Some(TechniqueTag::Bsdf)
        } else {
            None
        }
    }
}

/// Unified reuse combining temporal and spatial passes.
///
/// This is a higher-level abstraction that manages both DI and GI
/// samples in a single framework.
#[derive(Debug, Clone, PartialEq)]
pub struct UnifiedReuse {
    /// Whether unified reuse is enabled.
    pub enabled: bool,
    /// MIS weight for direct illumination.
    pub di_mis_weight: f32,
    /// MIS weight for indirect illumination.
    pub gi_mis_weight: f32,
}

impl UnifiedReuse {
    /// Creates unified reuse with balanced MIS weights.
    pub fn new() -> Self {
        Self {
            enabled: true,
            di_mis_weight: 0.5,
            gi_mis_weight: 0.5,
        }
    }

    /// Computes the combined target PDF for a path.
    ///
    /// In unified mode, the target PDF includes both direct and
    /// indirect contributions:
    /// `p̂(x̄) = ω_di * p̂_di(x̄) + ω_gi * p̂_gi(x̄)`
    pub fn combined_target_pdf(&self, _path: &Path, direct_contrib: Vec3, indirect_contrib: Vec3) -> f32 {
        if !self.enabled {
            return indirect_contrib.length();
        }

        let di_pdf = direct_contrib.length() * self.di_mis_weight;
        let gi_pdf = indirect_contrib.length() * self.gi_mis_weight;
        di_pdf + gi_pdf
    }

    /// Splits a unified sample into direct and indirect components.
    ///
    /// Used during shading to apply the correct estimator.
    pub fn split_contribution(&self, sample: &PathSample) -> (Vec3, Vec3) {
        match sample.technique {
            TechniqueTag::Nee => {
                // Direct illumination sample
                let radiance = sample.reconnection_radiance;
                (radiance, Vec3::ZERO)
            }
            TechniqueTag::Bsdf => {
                // Indirect illumination sample
                let radiance = sample.path.vertices.last()
                    .map(|v| v.accumulated_throughput)
                    .unwrap_or(Vec3::ZERO);
                (Vec3::ZERO, radiance)
            }
        }
    }
}

impl Default for UnifiedReuse {
    fn default() -> Self {
        Self::new()
    }
}
