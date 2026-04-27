//! Path reservoirs for ReSTIR PT.
//!
//! Each pixel maintains a reservoir storing a single path sample,
//! its unbiased contribution weight, and confidence weight.
//! The reservoir also stores the reconnection vertex and random seed
//! to facilitate shift mappings in temporal/spatial reuse.

use cuii3d_common::restir::reservoir::{Reservoir, ConfidenceWeight};
use cuii3d_common::restir::types::PixelCoord;
use cuii3d_common::restir::sample::TechniqueTag;
use crate::restir::path::Path;
use cuii3d_math::restir::vec::Vec3;

/// A reservoir specialized for storing light paths.
///
/// In addition to the base reservoir fields, a `PathReservoir` stores:
/// - The random seed used to generate the path (for replay shifts)
/// - The reconnection vertex index (for hybrid shift)
/// - The incident radiance and direction at the reconnection vertex
/// - The path length and technique tag
#[derive(Debug, Clone, PartialEq)]
pub struct PathReservoir {
    /// The underlying reservoir storing the selected path.
    pub reservoir: Reservoir<PathSample>,
    /// Random seed for path replay.
    pub random_seed: u64,
    /// Reconnection vertex index (if precomputed).
    pub reconnection_index: Option<usize>,
    /// Frame index when this reservoir was created/updated.
    pub frame_index: u32,
}

impl PathReservoir {
    /// Creates an empty path reservoir.
    pub fn empty() -> Self {
        Self {
            reservoir: Reservoir::empty(),
            random_seed: 0,
            reconnection_index: None,
            frame_index: 0,
        }
    }

    /// Creates a path reservoir with an initial sample.
    pub fn with_sample(sample: PathSample, weight: f32, seed: u64, frame: u32) -> Self {
        let reconnection_index = sample.reconnection_index;
        Self {
            reservoir: Reservoir::with_sample(sample, weight),
            random_seed: seed,
            reconnection_index,
            frame_index: frame,
        }
    }

    /// Returns the selected path sample, if any.
    pub fn sample(&self) -> Option<&PathSample> {
        self.reservoir.sample()
    }

    /// Returns the confidence weight.
    pub fn confidence(&self) -> ConfidenceWeight {
        self.reservoir.confidence()
    }

    /// Clears the reservoir.
    pub fn clear(&mut self) {
        self.reservoir.clear();
        self.reconnection_index = None;
    }
}

/// A lightweight path sample stored in a reservoir.
///
/// Instead of storing the full path, we store the minimal data needed
/// to reconstruct or shift the path:
/// - Random seed (for replay)
/// - Reconnection vertex data
/// - Path length and technique
/// - Cached target PDF and throughput
#[derive(Debug, Clone, PartialEq)]
pub struct PathSample {
    /// The full path (in a GPU implementation, this would be compressed).
    pub path: Path,
    /// Target PDF `p̂(x̄)` for this path.
    pub target_pdf: f32,
    /// Unbiased contribution weight `W_x̄`.
    pub contribution_weight: f32,
    /// Precomputed reconnection vertex index.
    pub reconnection_index: Option<usize>,
    /// Incident radiance at the reconnection vertex (for shift evaluation).
    pub reconnection_radiance: Vec3,
    /// Incident direction at the reconnection vertex.
    pub reconnection_wi: Vec3,
    /// Path length.
    pub path_length: u32,
    /// Sampling technique.
    pub technique: TechniqueTag,
}

impl PathSample {
    /// Creates a new path sample.
    pub fn new(path: Path, target_pdf: f32) -> Self {
        let reconnection_index = path.reconnection_index;
        let path_length = path.path_length;
        let technique = path.technique;
        Self {
            path,
            target_pdf,
            contribution_weight: 0.0, // computed later
            reconnection_index,
            reconnection_radiance: Vec3::ZERO,
            reconnection_wi: Vec3::ZERO,
            path_length,
            technique,
        }
    }
}

/// A 2D grid of path reservoirs, one per pixel.
#[derive(Debug, Clone)]
pub struct ReservoirGrid {
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Per-pixel reservoirs.
    pub reservoirs: Vec<PathReservoir>,
}

impl ReservoirGrid {
    /// Creates a new reservoir grid with the given dimensions.
    pub fn new(width: u32, height: u32) -> Self {
        let count = (width * height) as usize;
        Self {
            width,
            height,
            reservoirs: (0..count).map(|_| PathReservoir::empty()).collect(),
        }
    }

    /// Returns the reservoir at a pixel coordinate.
    pub fn get(&self, coord: PixelCoord) -> Option<&PathReservoir> {
        let idx = coord.to_index(self.width);
        self.reservoirs.get(idx)
    }

    /// Returns a mutable reference to the reservoir at a pixel coordinate.
    pub fn get_mut(&mut self, coord: PixelCoord) -> Option<&mut PathReservoir> {
        let idx = coord.to_index(self.width);
        self.reservoirs.get_mut(idx)
    }

    /// Clears all reservoirs.
    pub fn clear(&mut self) {
        for r in &mut self.reservoirs {
            r.clear();
        }
    }

    /// Swaps the contents of two reservoir grids (for ping-pong buffering).
    pub fn swap(&mut self, other: &mut Self) {
        std::mem::swap(&mut self.reservoirs, &mut other.reservoirs);
    }
}
