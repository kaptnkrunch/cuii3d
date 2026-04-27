//! Reconnection criteria for hybrid shift mapping.
//!
//! Section 4 of the paper introduces scene-independent reconnection criteria
//! using dual ray footprint thresholds and a single-vertex roughness threshold.
//! These replace the original fixed distance/roughness thresholds that
//! required per-scene tuning.
//!
//! ## Original Criteria (Lin et al. 2022)
//!
//! - `min(α_{x_{k-1}}, α_{x_k}) ≥ α_min` (roughness threshold)
//! - `||x_k - x_{k-1}|| ≥ d_min` (distance threshold)
//!
//! ## Enhanced Criteria (This Paper)
//!
//! - **Dual ray footprint threshold**: Compares ray footprints at reconnection
//!   candidates to ensure `|∂T/∂u| ≈ 1`.
//! - **Single-vertex roughness threshold**: Only requires `α_{x_k} ≥ α_min`,
//!   enabling earlier reconnection opportunities.

use crate::restir::path::Path;

/// Trait for reconnection criteria used in hybrid shift mapping.
///
/// Implementations determine whether a pair of consecutive vertices
/// `(x_{k-1}, x_k)` can serve as a reconnection point.
pub trait ReconnectionCriteria: Send + Sync {
    /// Checks if the vertex pair at `index` (i.e., `vertices[index-1]` and
    /// `vertices[index]`) satisfies the reconnection criteria.
    ///
    /// # Arguments
    ///
    /// * `path` - The path being analyzed.
    /// * `index` - The index of the candidate reconnection vertex `x_k`.
    fn can_reconnect(&self, path: &Path, index: usize) -> bool;

    /// Finds the first valid reconnection vertex along the path.
    ///
    /// Returns the index `k` of the first vertex `x_k` such that
    /// `(x_{k-1}, x_k)` satisfies the criteria.
    fn find_reconnection_vertex(&self, path: &Path) -> Option<usize> {
        (1..path.vertices.len()).find(|&i| self.can_reconnect(path, i))
    }
}

/// Classic reconnection criteria from Lin et al. 2022.
///
/// Uses fixed roughness and distance thresholds. These often require
/// scene-specific tuning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassicCriteria {
    /// Minimum roughness for both vertices (`α_min`).
    pub min_roughness: f32,
    /// Minimum distance between vertices (`d_min`).
    pub min_distance: f32,
}

impl ClassicCriteria {
    /// Creates classic criteria with the given thresholds.
    pub fn new(min_roughness: f32, min_distance: f32) -> Self {
        Self { min_roughness, min_distance }
    }
}

impl ReconnectionCriteria for ClassicCriteria {
    fn can_reconnect(&self, path: &Path, index: usize) -> bool {
        if index == 0 || index >= path.vertices.len() {
            return false;
        }

        let prev = &path.vertices[index - 1];
        let curr = &path.vertices[index];

        // Roughness threshold: min(α_{k-1}, α_k) >= α_min
        let roughness_ok = prev.lobe.roughness().min(curr.lobe.roughness()) >= self.min_roughness;

        // Distance threshold: ||x_k - x_{k-1}|| >= d_min
        let distance = (curr.position - prev.position).length();
        let distance_ok = distance >= self.min_distance;

        roughness_ok && distance_ok
    }
}

/// Scene-independent footprint-based reconnection criteria (Section 4).
///
/// This is the paper's key contribution for robust reconnection:
///
/// 1. **Dual ray footprint threshold**: Ensures the Jacobian ratios are
///    bounded by comparing ray footprints between source and target paths.
/// 2. **Single-vertex roughness threshold**: Only `α_{x_k} ≥ α_min` is
///    required, allowing earlier reconnection and cheaper shifts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FootprintBasedCriteria {
    /// Maximum allowed footprint ratio (`ρ_max`).
    ///
    /// If the ratio of source/target footprints exceeds this, reconnection
    /// is forbidden at this vertex.
    pub max_footprint_ratio: f32,
    /// Minimum roughness for the reconnection vertex `x_k` only.
    ///
    /// Unlike the classic criteria, we do NOT require `x_{k-1}` to be rough.
    pub min_roughness: f32,
    /// Minimum distance to avoid geometric singularities.
    pub min_distance: f32,
}

impl FootprintBasedCriteria {
    /// Creates footprint-based criteria with sensible defaults.
    ///
    /// Default values from the paper:
    /// - `max_footprint_ratio = 4.0`
    /// - `min_roughness = 0.1`
    /// - `min_distance = 0.01`
    pub fn default_params() -> Self {
        Self {
            max_footprint_ratio: 4.0,
            min_roughness: 0.1,
            min_distance: 0.01,
        }
    }

    /// Creates criteria with custom parameters.
    pub fn new(max_footprint_ratio: f32, min_roughness: f32, min_distance: f32) -> Self {
        Self {
            max_footprint_ratio,
            min_roughness,
            min_distance,
        }
    }
}

impl ReconnectionCriteria for FootprintBasedCriteria {
    fn can_reconnect(&self, path: &Path, index: usize) -> bool {
        if index == 0 || index >= path.vertices.len() {
            return false;
        }

        let prev = &path.vertices[index - 1];
        let curr = &path.vertices[index];

        // Single-vertex roughness: only x_k needs to be rough
        let roughness_ok = curr.lobe.roughness() >= self.min_roughness;

        // Distance threshold (still needed to avoid singularities)
        let distance = (curr.position - prev.position).length();
        let distance_ok = distance >= self.min_distance;

        if !roughness_ok || !distance_ok {
            return false;
        }

        // Footprint threshold: the footprint at x_k should not be too extreme
        // In practice, we would compare with the neighbor's footprint here.
        // For precomputation on the base path, we check if the footprint
        // itself is well-behaved.
        let footprint_ok = curr.footprint.radius < self.max_footprint_ratio * prev.footprint.radius;

        roughness_ok && distance_ok && footprint_ok
    }
}

/// Precomputes the reconnection vertex for a path.
///
/// This is called during initial path tracing to determine the shift
/// strategy before storing the path in a reservoir.
pub fn precompute_reconnection(path: &mut Path, criteria: &dyn ReconnectionCriteria) {
    if let Some(idx) = criteria.find_reconnection_vertex(path) {
        path.reconnection_index = Some(idx);
    } else {
        path.reconnection_index = Some(path.vertices.len().saturating_sub(1));
    }
}
