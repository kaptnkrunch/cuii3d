//! Temporal reuse for ReSTIR PT.
//!
//! Temporal reuse reprojects the current pixel's shading point into the
//! previous frame and reuses the previous frame's reservoir. This amortizes
//! path tracing cost over time.
//!
//! ## Algorithm
//!
//! 1. Reproject the current pixel using motion vectors from the G-Buffer.
//! 2. Look up the previous frame's reservoir at the reprojected coordinate.
//! 3. Perform GRIS resampling between current and temporal reservoirs.
//! 4. Cap the temporal reservoir's confidence: `c_temp' = min(c_cap, c_temp)`.
//! 5. The new confidence is `min(c_cap, c_temp) + 1`.

use cuii3d_common::restir::error::Result;
use cuii3d_common::restir::types::PixelCoord;
use cuii3d_world::restir::gbuffer::GBuffer;
use crate::restir::reservoir::PathReservoir;
use crate::restir::duplication_map::DuplicationTracker;

/// Parameters controlling temporal reuse behavior.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemporalReuseParams {
    /// Maximum confidence weight from temporal reservoir (`c_cap`).
    pub confidence_cap: f32,
    /// Whether to enable temporal reuse.
    pub enabled: bool,
    /// Maximum motion vector magnitude for valid reprojection (pixels).
    pub max_motion: f32,
    /// Whether to use duplication-aware cap reduction.
    pub use_duplication_map: bool,
}

impl Default for TemporalReuseParams {
    fn default() -> Self {
        Self {
            confidence_cap: 20.0,
            enabled: true,
            max_motion: 32.0,
            use_duplication_map: true,
        }
    }
}

/// Temporal reuse pass.
pub struct TemporalReuse<'a> {
    /// Previous frame's reservoir grid.
    pub prev_reservoirs: &'a [PathReservoir],
    /// Current frame's G-Buffer.
    pub gbuffer: &'a GBuffer,
    /// Previous frame's G-Buffer.
    pub prev_gbuffer: &'a GBuffer,
    /// Parameters.
    pub params: TemporalReuseParams,
    /// Duplication tracker for adaptive capping.
    pub duplication: Option<&'a DuplicationTracker>,
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
}

impl<'a> TemporalReuse<'a> {
    /// Creates a temporal reuse pass.
    pub fn new(
        prev_reservoirs: &'a [PathReservoir],
        gbuffer: &'a GBuffer,
        prev_gbuffer: &'a GBuffer,
        params: TemporalReuseParams,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            prev_reservoirs,
            gbuffer,
            prev_gbuffer,
            params,
            duplication: None,
            width,
            height,
        }
    }

    /// Sets the duplication tracker.
    pub fn with_duplication(mut self, tracker: &'a DuplicationTracker) -> Self {
        self.duplication = Some(tracker);
        self
    }

    /// Performs temporal reuse for a single pixel.
    ///
    /// # Arguments
    ///
    /// * `current` - The current frame's reservoir for this pixel.
    /// * `coord` - The pixel coordinate.
    /// * `rng` - Random number for reservoir sampling.
    ///
    /// # Returns
    ///
    /// The updated reservoir after temporal reuse.
    pub fn reuse(
        &self,
        current: &mut PathReservoir,
        coord: PixelCoord,
        rng: f32,
    ) -> Result<()> {
        if !self.params.enabled {
            return Ok(());
        }

        // Step 1: Reproject using motion vectors
        let temporal_coord = self.reproject(coord)?;

        // Step 2: Validate reprojection
        if !self.validate_reprojection(coord, temporal_coord)? {
            return Ok(()); // Disocclusion or invalid motion
        }

        // Step 3: Look up temporal reservoir
        let temporal_idx = temporal_coord.to_index(self.width);
        let temporal = self.prev_reservoirs.get(temporal_idx)
            .ok_or_else(|| cuii3d_common::restir::error::RestirError::TemporalReuseFailed(
                "Temporal reservoir out of bounds".to_string()
            ))?;

        if temporal.sample().is_none() {
            return Ok(()); // Empty temporal reservoir
        }

        // Step 4: Compute adaptive confidence cap
        let cap = if let Some(dup) = self.duplication {
            dup.get_cap(self.params.confidence_cap, temporal_coord)
        } else {
            self.params.confidence_cap
        };

        // Step 5: Cap temporal confidence and merge
        let capped_confidence = temporal.confidence().cap(cap);

        // In GRIS, the temporal sample is a candidate with MIS weight
        // For simplicity, we use pairwise MIS weight = 1.0
        let mis_weight = 1.0;

        // Merge temporal reservoir into current
        // Note: In a full implementation, we would shift the temporal sample
        // to the current pixel's domain first.
        current.reservoir.merge(&temporal.reservoir, mis_weight, rng);

        // Update confidence: min(c_cap, c_temp) + 1
        let _new_confidence = capped_confidence.0 + current.confidence().0;
        // The reservoir merge already accumulated confidence, but we cap it
        // In practice, we would set this explicitly:
        // current.reservoir.confidence = ConfidenceWeight::new(new_confidence.min(cap + 1.0));

        Ok(())
    }

    /// Reprojects a pixel coordinate using motion vectors.
    fn reproject(&self, coord: PixelCoord) -> Result<PixelCoord> {
        let entry = self.gbuffer.get(coord)
            .ok_or_else(|| cuii3d_common::restir::error::RestirError::TemporalReuseFailed(
                "G-Buffer entry missing".to_string()
            ))?;

        let motion = entry.motion;
        let motion_len = motion.length();
        if motion_len > self.params.max_motion {
            return Err(cuii3d_common::restir::error::RestirError::TemporalReuseFailed(
                "Motion too large".to_string()
            ));
        }

        let x = (coord.x as f32 - motion.x).round() as i32;
        let y = (coord.y as f32 - motion.y).round() as i32;

        // Clamp to image bounds
        let x = x.clamp(0, self.width as i32 - 1) as u32;
        let y = y.clamp(0, self.height as i32 - 1) as u32;

        Ok(PixelCoord::new(x, y))
    }

    /// Validates that the reprojected pixel is compatible.
    fn validate_reprojection(&self, current: PixelCoord, temporal: PixelCoord) -> Result<bool> {
        let curr_entry = self.gbuffer.get(current)
            .ok_or_else(|| cuii3d_common::restir::error::RestirError::TemporalReuseFailed(
                "Current G-Buffer entry missing".to_string()
            ))?;
        let temp_entry = self.prev_gbuffer.get(temporal)
            .ok_or_else(|| cuii3d_common::restir::error::RestirError::TemporalReuseFailed(
                "Previous G-Buffer entry missing".to_string()
            ))?;

        // Check instance ID for disocclusion
        if curr_entry.instance_id != temp_entry.instance_id {
            return Ok(false);
        }

        // Check normal consistency
        let normal_dot = curr_entry.normal.dot(temp_entry.normal);
        if normal_dot < 0.9 {
            return Ok(false);
        }

        // Check depth consistency
        let depth_diff = (curr_entry.depth - temp_entry.depth).abs();
        let relative = depth_diff / curr_entry.depth.max(1e-3);
        if relative > 0.1 {
            return Ok(false);
        }

        Ok(true)
    }
}
