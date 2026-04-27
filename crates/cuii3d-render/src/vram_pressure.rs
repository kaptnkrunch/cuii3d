//! VRAM Pressure state machine for dynamic quality scaling
//!
//! This module monitors GPU memory usage and drives quality settings
//! like mip-level capping to prevent out-of-memory crashes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VramPressureState {
    Normal,     // Plenty of VRAM
    Warning,    // VRAM usage is high, start aggressive eviction
    Critical,   // VRAM almost full, cap mip-levels and drop assets
}

pub struct VramPressureManager {
    pub state: VramPressureState,
    pub mip_level_cap: u32,
}

impl VramPressureManager {
    pub fn new() -> Self {
        Self {
            state: VramPressureState::Normal,
            mip_level_cap: 0, // 0 means no cap
        }
    }

    /// Update pressure state based on current and available VRAM
    pub fn update(&mut self, used: u64, available: u64) {
        let total = used + available;
        if total == 0 { return; }

        let usage_ratio = used as f64 / total as f64;

        if usage_ratio > 0.90 {
            self.state = VramPressureState::Critical;
            self.mip_level_cap = 2; // Cap to 2nd mip level
        } else if usage_ratio > 0.75 {
            self.state = VramPressureState::Warning;
            self.mip_level_cap = 1; // Cap to 1st mip level
        } else {
            self.state = VramPressureState::Normal;
            self.mip_level_cap = 0;
        }
    }
}

impl Default for VramPressureManager {
    fn default() -> Self {
        Self::new()
    }
}
