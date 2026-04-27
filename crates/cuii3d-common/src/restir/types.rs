//! Core type aliases and newtypes for the ReSTIR system.

/// Frame index for temporal tracking.
///
/// Used to identify which frame a reservoir or sample belongs to,
/// and to detect disocclusions between frames.
pub type FrameIndex = u32;

/// 2D pixel coordinate in screen space.
///
/// Origin is at the top-left corner. `x` increases rightward,
/// `y` increases downward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct PixelCoord {
    /// Horizontal pixel coordinate.
    pub x: u32,
    /// Vertical pixel coordinate.
    pub y: u32,
}

impl PixelCoord {
    /// Creates a new pixel coordinate.
    pub const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    /// Computes a 1D index for a given image width.
    pub const fn to_index(self, width: u32) -> usize {
        (self.y * width + self.x) as usize
    }

    /// Adds an offset, wrapping around image bounds for tileable textures.
    pub const fn wrapping_add(self, dx: i32, dy: i32, width: u32, height: u32) -> Self {
        let x = ((self.x as i32 + dx).rem_euclid(width as i32)) as u32;
        let y = ((self.y as i32 + dy).rem_euclid(height as i32)) as u32;
        Self { x, y }
    }
}

/// Seed for deterministic random number generation.
///
/// Each pixel/frame combination gets a unique seed to ensure
/// reproducible sampling patterns.
pub type RngSeed = u64;
