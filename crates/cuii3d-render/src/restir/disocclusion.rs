//! Disocclusion noise handling (Section 6).
//!
//! Disocclusions occur when previously occluded surfaces become visible
//! due to camera or object motion. ReSTIR's temporal reuse can introduce
//! noise in these regions because the temporal reservoir contains stale
//! samples from the occluder.
//!
//! ## Techniques
//!
//! - **Motion-based detection**: Large motion vectors indicate potential
//!   disocclusion.
//! - **Instance ID tracking**: Different instance IDs between frames
//!   confirm disocclusion.
//! - **Confidence reset**: Reduce or clear temporal confidence in
//!   disoccluded regions to allow faster convergence.
//! - **Spatial fallback**: Increase spatial neighbor count in disoccluded
//!   regions to compensate for lost temporal history.

use cuii3d_common::restir::types::PixelCoord;
use cuii3d_world::restir::gbuffer::GBuffer;

/// Disocclusion detection configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisocclusionConfig {
    /// Motion magnitude threshold for disocclusion suspicion (pixels).
    pub motion_threshold: f32,
    /// Whether to use instance ID mismatch for detection.
    pub use_instance_id: bool,
    /// Confidence multiplier in disoccluded regions (0.0 = clear, 1.0 = keep).
    pub confidence_multiplier: f32,
    /// Additional spatial neighbors in disoccluded regions.
    pub extra_spatial_neighbors: usize,
}

impl Default for DisocclusionConfig {
    fn default() -> Self {
        Self {
            motion_threshold: 8.0,
            use_instance_id: true,
            confidence_multiplier: 0.2,
            extra_spatial_neighbors: 2,
        }
    }
}

/// Detects and handles disocclusions between frames.
pub struct DisocclusionHandler {
    /// Configuration.
    pub config: DisocclusionConfig,
    /// Disocclusion mask (true = disoccluded).
    pub mask: Vec<bool>,
    /// Previous frame's instance IDs.
    pub prev_instance_ids: Vec<u32>,
}

impl DisocclusionHandler {
    /// Creates a new disocclusion handler.
    pub fn new(width: u32, height: u32, config: DisocclusionConfig) -> Self {
        let count = (width * height) as usize;
        Self {
            config,
            mask: vec![false; count],
            prev_instance_ids: vec![u32::MAX; count],
        }
    }

    /// Detects disocclusions between current and previous G-Buffers.
    pub fn detect(&mut self, current: &GBuffer, previous: &GBuffer) {
        self.mask.fill(false);

        for y in 0..current.height {
            for x in 0..current.width {
                let coord = PixelCoord::new(x, y);
                let idx = coord.to_index(current.width);

                let curr = match current.get(coord) {
                    Some(e) => e,
                    None => continue,
                };

                // Reproject to previous frame
                let px = (x as f32 - curr.motion.x).round() as i32;
                let py = (y as f32 - curr.motion.y).round() as i32;

                if px < 0 || px >= current.width as i32 || py < 0 || py >= current.height as i32 {
                    self.mask[idx] = true;
                    continue;
                }

                let prev_coord = PixelCoord::new(px as u32, py as u32);
                let prev = match previous.get(prev_coord) {
                    Some(e) => e,
                    None => {
                        self.mask[idx] = true;
                        continue;
                    }
                };

                // Motion-based detection
                let motion = curr.motion.length();
                if motion > self.config.motion_threshold {
                    self.mask[idx] = true;
                    continue;
                }

                // Instance ID mismatch
                if self.config.use_instance_id && curr.instance_id != prev.instance_id {
                    self.mask[idx] = true;
                    continue;
                }

                // Depth discontinuity
                let depth_diff = (curr.depth - prev.depth).abs();
                let relative = depth_diff / curr.depth.max(1e-3);
                if relative > 0.5 {
                    self.mask[idx] = true;
                }
            }
        }
    }

    /// Returns true if the pixel is in a disoccluded region.
    pub fn is_disoccluded(&self, coord: PixelCoord, width: u32) -> bool {
        let idx = coord.to_index(width);
        self.mask.get(idx).copied().unwrap_or(false)
    }

    /// Computes the adaptive confidence cap for a pixel.
    ///
    /// In disoccluded regions, the cap is reduced to allow faster
    /// sample turnover.
    pub fn adaptive_cap(&self, base_cap: f32, coord: PixelCoord, width: u32) -> f32 {
        if self.is_disoccluded(coord, width) {
            base_cap * self.config.confidence_multiplier
        } else {
            base_cap
        }
    }

    /// Returns the number of spatial neighbors to use for a pixel.
    pub fn neighbor_count(&self, base_count: usize, coord: PixelCoord, width: u32) -> usize {
        if self.is_disoccluded(coord, width) {
            base_count + self.config.extra_spatial_neighbors
        } else {
            base_count
        }
    }

    /// Updates the previous instance IDs for next frame.
    pub fn update_previous(&mut self, gbuffer: &GBuffer) {
        self.prev_instance_ids.resize((gbuffer.width * gbuffer.height) as usize, u32::MAX);
        for y in 0..gbuffer.height {
            for x in 0..gbuffer.width {
                let coord = PixelCoord::new(x, y);
                let idx = coord.to_index(gbuffer.width);
                if let Some(entry) = gbuffer.get(coord) {
                    self.prev_instance_ids[idx] = entry.instance_id;
                }
            }
        }
    }
}
