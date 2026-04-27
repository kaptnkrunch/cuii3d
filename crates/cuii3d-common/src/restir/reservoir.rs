//! Reservoir data structures for streaming RIS/GRIS.
//!
//! A reservoir is the fundamental data structure in ReSTIR. It stores
//! a single selected sample, its unbiased contribution weight, and a
//! confidence weight (effective sample count).
//!
//! # Weighted Reservoir Sampling
//!
//! We use Chao's weighted reservoir sampling [Chao 1982] to maintain
//! a streaming reservoir: each incoming candidate is accepted with
//! probability `w_i / (sum_w + w_i)`, replacing the current sample.

/// Unique identifier for a reservoir, typically tied to a pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ReservoirId {
    /// Pixel coordinate owning this reservoir.
    pub pixel: crate::restir::types::PixelCoord,
    /// Path length / bounce index this reservoir represents.
    pub bounce: u32,
}

/// Confidence weight (effective sample count) for a reservoir.
///
/// This measures how many samples have been "compressed" into the
/// reservoir. It is used for MIS weighting and temporal capping.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct ConfidenceWeight(pub f32);

impl ConfidenceWeight {
    /// Creates a new confidence weight, clamped to non-negative.
    pub fn new(c: f32) -> Self {
        Self(c.max(0.0))
    }

    /// Caps the confidence weight at a maximum value.
    ///
    /// Used in temporal reuse to prevent unlimited confidence buildup
    /// and ensure sample turnover in dynamic scenes.
    pub fn cap(self, max: f32) -> Self {
        Self(self.0.min(max))
    }

    /// Adds another confidence weight (e.g., after resampling).
    pub fn add(self, other: ConfidenceWeight) -> Self {
        Self(self.0 + other.0)
    }
}

/// A reservoir storing a single sample selected via streaming RIS.
///
/// # Type Parameters
///
/// - `S`: The sample type (e.g., a path, light sample, etc.)
///
/// # Invariants
///
/// - `weight_sum` is the sum of all resampling weights seen so far.
/// - `sample` is `None` only in the initial empty state.
/// - `confidence` tracks the effective number of samples represented.
#[derive(Debug, Clone, PartialEq)]
pub struct Reservoir<S> {
    /// The currently selected sample.
    sample: Option<S>,
    /// Sum of all resampling weights `Σ w_i`.
    weight_sum: f32,
    /// Confidence weight (effective sample count).
    confidence: ConfidenceWeight,
    /// Number of candidates processed.
    num_candidates: u32,
}

impl<S> Reservoir<S> {
    /// Creates an empty reservoir.
    pub fn empty() -> Self {
        Self {
            sample: None,
            weight_sum: 0.0,
            confidence: ConfidenceWeight::new(0.0),
            num_candidates: 0,
        }
    }

    /// Creates a reservoir initialized with a single sample.
    ///
    /// This is the canonical sample in a GRIS pass, with confidence = 1.
    pub fn with_sample(sample: S, weight: f32) -> Self {
        Self {
            sample: Some(sample),
            weight_sum: weight,
            confidence: ConfidenceWeight::new(1.0),
            num_candidates: 1,
        }
    }

    /// Returns a reference to the selected sample, if any.
    pub fn sample(&self) -> Option<&S> {
        self.sample.as_ref()
    }

    /// Returns the sum of all resampling weights.
    pub fn weight_sum(&self) -> f32 {
        self.weight_sum
    }

    /// Returns the confidence weight.
    pub fn confidence(&self) -> ConfidenceWeight {
        self.confidence
    }

    /// Returns the number of candidates processed.
    pub fn num_candidates(&self) -> u32 {
        self.num_candidates
    }

    /// Updates the reservoir with a new candidate using weighted reservoir sampling.
    ///
    /// # Arguments
    ///
    /// * `candidate` - The new candidate sample.
    /// * `weight` - The resampling weight `w_i` for this candidate.
    /// * `rng` - A random number in `[0, 1)` for the acceptance test.
    ///
    /// # Returns
    ///
    /// `true` if the candidate was accepted (replaced the current sample).
    pub fn update(&mut self, candidate: S, weight: f32, rng: f32) -> bool {
        self.weight_sum += weight;
        self.num_candidates += 1;

        // Accept with probability weight / weight_sum
        let accept = if self.weight_sum > 0.0 {
            rng * self.weight_sum < weight
        } else {
            false
        };

        if accept {
            self.sample = Some(candidate);
        }

        accept
    }

    /// Merges another reservoir into this one.
    ///
    /// This is used in GRIS passes where multiple reservoirs contribute
    /// candidates. The other reservoir's sample is treated as a single
    /// candidate with weight equal to its `weight_sum`.
    ///
    /// # Arguments
    ///
    /// * `other` - The reservoir to merge.
    /// * `mis_weight` - MIS weight for the other reservoir's domain.
    /// * `rng` - Random number for the acceptance test.
    pub fn merge(&mut self, other: &Self, mis_weight: f32, rng: f32)
    where
        S: Clone,
    {
        if let Some(ref sample) = other.sample {
            let weight = other.weight_sum * mis_weight;
            let _ = self.update(sample.clone(), weight, rng);
            self.confidence = self.confidence.add(other.confidence);
        }
    }

    /// Computes the unbiased contribution weight for the selected sample.
    ///
    /// `W_Y = (1 / p̂(Y)) * Σ w_i`
    ///
    /// # Panics
    ///
    /// Panics if the reservoir is empty or `target_pdf` is zero.
    pub fn contribution_weight(&self, target_pdf: f32) -> f32 {
        assert!(self.sample.is_some(), "Cannot compute weight for empty reservoir");
        assert!(target_pdf > 0.0, "Target PDF must be positive");
        self.weight_sum / target_pdf
    }

    /// Resets the reservoir to empty state.
    pub fn clear(&mut self) {
        self.sample = None;
        self.weight_sum = 0.0;
        self.confidence = ConfidenceWeight::new(0.0);
        self.num_candidates = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reservoir_update() {
        let mut r = Reservoir::empty();
        assert!(r.sample().is_none());

        // First sample always accepted when weight_sum == weight
        let accepted = r.update(42, 1.0, 0.0);
        assert!(accepted);
        assert_eq!(r.sample(), Some(&42));
        assert_eq!(r.weight_sum(), 1.0);
    }

    #[test]
    fn test_reservoir_merge() {
        let mut r1 = Reservoir::with_sample("a", 1.0);
        let r2 = Reservoir::with_sample("b", 2.0);

        r1.merge(&r2, 1.0, 0.0); // rng=0 guarantees acceptance if weight is high enough
        assert_eq!(r1.weight_sum(), 3.0);
        assert_eq!(r1.confidence().0, 2.0);
    }
}
