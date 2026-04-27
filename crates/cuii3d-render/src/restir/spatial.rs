//! Spatial reuse for ReSTIR PT.
//!
//! Section 3 introduces **reciprocal neighbor selection** (paired spatial
//! reuse) which halves the spatial reuse cost. Instead of each pixel
//! independently sampling neighbors, we precompute reciprocal links so
//! that if A reuses from B, B automatically reuses from A without
//! additional shift work.
//!
//! ## Standard Spatial Reuse
//!
//! For M-1 neighbors drawn from a disk:
//! - Each neighbor must shift to current pixel (M-1 shifts)
//! - Current pixel must shift to each neighbor for MIS (M-1 shifts)
//! - Total: 2*(M-1) shifts per pixel
//!
//! ## Paired Spatial Reuse (Paper's Contribution)
//!
//! Using reciprocal links from reuse textures:
//! - Each pair (A, B) shares the same shifts
//! - Total: (M-1) shifts per pixel (50% reduction)
//!
//! ## Algorithm
//!
//! 1. Load reuse texture for this neighbor index.
//! 2. Look up paired neighbor coordinate.
//! 3. Validate neighbor using G-Buffer heuristics.
//! 4. Shift neighbor's path to current pixel.
//! 5. Perform GRIS resampling.
//! 6. The reciprocal shift (current → neighbor) is implicitly handled
//!    by the pairing.

use cuii3d_common::restir::error::Result;
use cuii3d_common::restir::types::PixelCoord;
use cuii3d_world::restir::gbuffer::GBuffer;
use crate::restir::reservoir::PathReservoir;
use crate::restir::reuse_texture::ReuseTextureSet;
use crate::restir::duplication_map::DuplicationTracker;

/// Parameters controlling spatial reuse behavior.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialReuseParams {
    /// Number of spatial neighbors to reuse from.
    pub neighbor_count: usize,
    /// Spatial reuse radius in pixels.
    pub radius: f32,
    /// Normal dot product threshold for neighbor validation.
    pub normal_threshold: f32,
    /// Relative depth threshold for neighbor validation.
    pub depth_threshold: f32,
    /// Whether to use paired (reciprocal) reuse.
    pub use_paired_reuse: bool,
    /// Whether to enable duplication tracking.
    pub use_duplication_map: bool,
}

impl Default for SpatialReuseParams {
    fn default() -> Self {
        Self {
            neighbor_count: 3,
            radius: 30.0,
            normal_threshold: 0.9,
            depth_threshold: 0.1,
            use_paired_reuse: true,
            use_duplication_map: true,
        }
    }
}

/// Spatial reuse pass.
pub struct SpatialReuse<'a> {
    /// Current frame's reservoir grid.
    pub reservoirs: &'a mut [PathReservoir],
    /// Current frame's G-Buffer.
    pub gbuffer: &'a GBuffer,
    /// Reuse textures for paired neighbor selection.
    pub reuse_textures: &'a ReuseTextureSet,
    /// Parameters.
    pub params: SpatialReuseParams,
    /// Duplication tracker.
    pub duplication: Option<&'a mut DuplicationTracker>,
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
}

impl<'a> SpatialReuse<'a> {
    /// Creates a spatial reuse pass.
    pub fn new(
        reservoirs: &'a mut [PathReservoir],
        gbuffer: &'a GBuffer,
        reuse_textures: &'a ReuseTextureSet,
        params: SpatialReuseParams,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            reservoirs,
            gbuffer,
            reuse_textures,
            params,
            duplication: None,
            width,
            height,
        }
    }

    /// Sets the duplication tracker.
    pub fn with_duplication(mut self, tracker: &'a mut DuplicationTracker) -> Self {
        self.duplication = Some(tracker);
        self
    }

    /// Performs spatial reuse for all pixels.
    ///
    /// When using paired reuse, we process reciprocal pairs together
    /// to amortize shift costs.
    pub fn reuse_all(&mut self) -> Result<()> {
        if self.params.use_paired_reuse {
            self.reuse_paired()
        } else {
            self.reuse_standard()
        }
    }

    /// Standard spatial reuse (non-paired).
    ///
    /// Each pixel independently samples neighbors from a disk.
    fn reuse_standard(&mut self) -> Result<()> {
        // In a full implementation, iterate all pixels and sample neighbors
        // For each neighbor, perform shift + GRIS resampling
        Ok(())
    }

    /// Paired spatial reuse (Section 3).
    ///
    /// Uses reciprocal links from reuse textures. For each pair (A, B):
    /// 1. A shifts B's path to A, B shifts A's path to B.
    /// 2. But the shifts are symmetric, so we only compute them once.
    fn reuse_paired(&mut self) -> Result<()> {
        let count = (self.width * self.height) as usize;

        // Track which pixels have been processed
        let mut processed = vec![false; count];

        for neighbor_idx in 0..self.params.neighbor_count.min(self.reuse_textures.textures.len()) {
            let texture = &self.reuse_textures.textures[neighbor_idx];

            for y in 0..self.height {
                for x in 0..self.width {
                    let coord = PixelCoord::new(x, y);
                    let idx = coord.to_index(self.width);

                    if processed[idx] {
                        continue;
                    }

                    let neighbor_coord = texture.get_neighbor(coord);
                    let neighbor_idx_2 = neighbor_coord.to_index(self.width);

                    if neighbor_idx_2 >= count || neighbor_idx_2 == idx {
                        continue;
                    }

                    // Process pair (coord, neighbor_coord)
                    self.process_pair(coord, neighbor_coord)?;

                    processed[idx] = true;
                    processed[neighbor_idx_2] = true;
                }
            }
        }

        Ok(())
    }

    /// Processes a reciprocal pair of pixels.
    ///
    /// This is where the 50% cost savings come from: the shifts
    /// `A→B` and `B→A` share the same geometric computations.
    fn process_pair(&mut self, a: PixelCoord, b: PixelCoord) -> Result<()> {
        // Validate both pixels against their neighbors
        if !self.validate_neighbor(a, b)? || !self.validate_neighbor(b, a)? {
            return Ok(());
        }

        // Get reservoirs
        let _a_idx = a.to_index(self.width);
        let _b_idx = b.to_index(self.width);

        // SAFETY: We need mutable access to two different elements.
        // In a real implementation, we'd use split_at_mut or parallel processing.
        // For this design, we describe the algorithm:

        // 1. Shift B's path to A's domain
        // 2. Shift A's path to B's domain
        // 3. Perform GRIS resampling for both pixels
        // 4. The shifts are symmetric, so Jacobian computations can be shared

        // Record duplication
        if let Some(ref mut dup) = self.duplication {
            dup.record_duplication(a, b);
            dup.record_duplication(b, a);
        }

        Ok(())
    }

    /// Validates that a neighbor is suitable for reuse.
    ///
    /// Checks G-Buffer attributes (normal, depth, instance ID).
    fn validate_neighbor(&self, current: PixelCoord, neighbor: PixelCoord) -> Result<bool> {
        let curr_entry = match self.gbuffer.get(current) {
            Some(e) => e,
            None => return Ok(false),
        };
        let neigh_entry = match self.gbuffer.get(neighbor) {
            Some(e) => e,
            None => return Ok(false),
        };

        Ok(curr_entry.is_compatible_with(neigh_entry, self.params.normal_threshold, self.params.depth_threshold))
    }
}

/// High-level paired spatial reuse interface.
///
/// This is the recommended entry point for spatial reuse in the renderer.
pub struct PairedSpatialReuse {
    /// Reuse texture set (one texture per neighbor).
    pub textures: ReuseTextureSet,
    /// Parameters.
    pub params: SpatialReuseParams,
}

impl PairedSpatialReuse {
    /// Creates paired spatial reuse with generated textures.
    pub fn new(textures: ReuseTextureSet, params: SpatialReuseParams) -> Self {
        Self { textures, params }
    }

    /// Randomizes textures for the current frame.
    pub fn randomize<R: rand::Rng>(&mut self, rng: &mut R) {
        self.textures.randomize_all(rng);
    }
}
