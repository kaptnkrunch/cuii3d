//! G-Buffer for spatial reuse neighbor validation.
//!
//! The G-Buffer stores per-pixel surface attributes used to reject
//! spatial neighbors that are too dissimilar (depth, normal, material).
//! This is critical for preventing ghosting and light leaks.

use cuii3d_math::restir::vec::{Vec3, Vec2};
use cuii3d_common::restir::types::PixelCoord;

/// G-Buffer attributes for a single pixel.
///
/// Stored in screen-space arrays for fast spatial reuse validation.
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct GBufferEntry {
    /// World-space position.
    pub position: Vec3,
    /// World-space normal (encoded).
    pub normal: Vec3,
    /// Depth (distance from camera).
    pub depth: f32,
    /// Material roughness.
    pub roughness: f32,
    /// Motion vector (screen-space displacement from previous frame).
    pub motion: Vec2,
    /// Instance/primitive ID for disocclusion detection.
    pub instance_id: u32,
    /// Padding to 48 bytes.
    _pad: u32,
}

impl GBufferEntry {
    /// Creates a new G-Buffer entry.
    pub fn new(position: Vec3, normal: Vec3, depth: f32, roughness: f32, motion: Vec2, instance_id: u32) -> Self {
        Self { position, normal, depth, roughness, motion, instance_id, _pad: 0 }
    }

    /// Returns true if this pixel and another are similar enough for spatial reuse.
    ///
    /// # Heuristics
    ///
    /// - Normal difference < threshold
    /// - Relative depth difference < threshold
    /// - Instance ID matches (optional, for strict disocclusion handling)
    pub fn is_compatible_with(&self, other: &GBufferEntry, normal_threshold: f32, depth_threshold: f32) -> bool {
        let normal_dot = self.normal.dot(other.normal);
        if normal_dot < normal_threshold {
            return false;
        }
        let depth_diff = (self.depth - other.depth).abs();
        let relative_depth = depth_diff / self.depth.max(1e-3);
        if relative_depth > depth_threshold {
            return false;
        }
        true
    }
}

/// Full G-Buffer for a frame.
#[derive(Debug, Clone)]
pub struct GBuffer {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Per-pixel entries.
    pub entries: Vec<GBufferEntry>,
}

impl GBuffer {
    /// Creates a new G-Buffer with the given dimensions.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            entries: vec![GBufferEntry::default(); (width * height) as usize],
        }
    }

    /// Returns the entry at a pixel coordinate.
    pub fn get(&self, coord: PixelCoord) -> Option<&GBufferEntry> {
        let idx = coord.to_index(self.width);
        self.entries.get(idx)
    }

    /// Returns a mutable reference to the entry at a pixel coordinate.
    pub fn get_mut(&mut self, coord: PixelCoord) -> Option<&mut GBufferEntry> {
        let idx = coord.to_index(self.width);
        self.entries.get_mut(idx)
    }

    /// Clears all entries to default values.
    pub fn clear(&mut self) {
        self.entries.fill(GBufferEntry::default());
    }
}

impl Default for GBufferEntry {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            normal: Vec3::Z,
            depth: 0.0,
            roughness: 1.0,
            motion: Vec2::ZERO,
            instance_id: u32::MAX,
            _pad: 0,
        }
    }
}
