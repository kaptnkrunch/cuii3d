//! Duplication maps for correlation reduction (Section 5).
//!
//! ReSTIR's spatiotemporal reuse introduces correlation artifacts because
//! the same sample gets reused across many pixels. Duplication maps track
//! how many times each sample has been reused, allowing adaptive confidence
//! cap reduction to decorrelate samples.
//!
//! ## Algorithm
//!
//! 1. Each pixel stores a duplication count for its reservoir sample.
//! 2. During spatial reuse, if a sample is selected from a neighbor,
//!    the duplication count is incremented.
//! 3. The confidence cap `c_cap` is reduced proportionally to duplication:
//!    `c_cap' = c_cap / (1 + duplication)`.
//! 4. This forces faster sample turnover in highly correlated regions.

use cuii3d_common::restir::types::PixelCoord;

/// Per-pixel duplication tracking.
///
/// Stores how many times the sample at this pixel has been copied
/// to neighboring pixels during spatial reuse.
#[derive(Debug, Clone, PartialEq)]
pub struct DuplicationMap {
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Duplication count per pixel.
    pub counts: Vec<u32>,
    /// Generation/frame counter for stale data detection.
    pub generation: Vec<u32>,
    /// Current frame number.
    pub current_frame: u32,
}

impl DuplicationMap {
    /// Creates a new duplication map.
    pub fn new(width: u32, height: u32) -> Self {
        let count = (width * height) as usize;
        Self {
            width,
            height,
            counts: vec![0; count],
            generation: vec![0; count],
            current_frame: 0,
        }
    }

    /// Advances to the next frame, clearing stale entries.
    pub fn next_frame(&mut self) {
        self.current_frame += 1;
    }

    /// Returns the duplication count for a pixel.
    pub fn get(&self, coord: PixelCoord) -> u32 {
        let idx = coord.to_index(self.width);
        if self.generation.get(idx).copied().unwrap_or(0) == self.current_frame {
            self.counts.get(idx).copied().unwrap_or(0)
        } else {
            0
        }
    }

    /// Increments the duplication count for a pixel.
    pub fn increment(&mut self, coord: PixelCoord) {
        let idx = coord.to_index(self.width);
        if self.generation.get(idx).copied().unwrap_or(0) != self.current_frame {
            self.generation[idx] = self.current_frame;
            self.counts[idx] = 0;
        }
        self.counts[idx] += 1;
    }

    /// Computes the adaptive confidence cap for a pixel.
    ///
    /// The cap is reduced as duplication increases:
    /// `c_cap' = c_cap / (1 + duplication * scale)`
    ///
    /// # Arguments
    ///
    /// * `base_cap` - The base confidence cap.
    /// * `coord` - The pixel coordinate.
    /// * `scale` - Reduction scale factor (default 0.5).
    pub fn adaptive_cap(&self, base_cap: f32, coord: PixelCoord, scale: f32) -> f32 {
        let dup = self.get(coord);
        base_cap / (1.0 + dup as f32 * scale)
    }

    /// Clears all duplication counts.
    pub fn clear(&mut self) {
        self.counts.fill(0);
        self.generation.fill(0);
        self.current_frame = 0;
    }
}

/// Tracks duplication during spatial reuse passes.
///
/// This is a higher-level wrapper that integrates with the spatial
/// reuse pipeline to automatically track sample propagation.
pub struct DuplicationTracker {
    /// The duplication map for the current frame.
    pub map: DuplicationMap,
    /// Whether to enable duplication-aware capping.
    pub enabled: bool,
    /// Scale factor for cap reduction.
    pub reduction_scale: f32,
}

impl DuplicationTracker {
    /// Creates a new duplication tracker.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            map: DuplicationMap::new(width, height),
            enabled: true,
            reduction_scale: 0.5,
        }
    }

    /// Begins a new frame.
    pub fn begin_frame(&mut self) {
        self.map.next_frame();
    }

    /// Records that a sample from `source` was duplicated to `target`.
    pub fn record_duplication(&mut self, source: PixelCoord, _target: PixelCoord) {
        if self.enabled {
            self.map.increment(source);
        }
    }

    /// Returns the adaptive confidence cap for a source pixel.
    pub fn get_cap(&self, base_cap: f32, source: PixelCoord) -> f32 {
        if self.enabled {
            self.map.adaptive_cap(base_cap, source, self.reduction_scale)
        } else {
            base_cap
        }
    }
}
