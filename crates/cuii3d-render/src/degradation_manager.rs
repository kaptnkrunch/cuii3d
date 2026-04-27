//! Degradation Manager for automatic quality scaling.
//!
//! This module monitors GPU memory usage and frame time to determine the appropriate
//! quality level to ensure system stability and performance.
//!
//! Rust guideline compliant 2026-04-17

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum QualityLevel {
    Fallback,
    Low,
    Medium,
    High,
    Ultra,
}

impl Default for QualityLevel {
    fn default() -> Self {
        Self::High
    }
}

/// Manages the automatic scaling of quality based on GPU memory budget and frame timing.
#[derive(Debug)]
pub struct DegradationManager {
    current_level: QualityLevel,
    budget: u64,
    target_frame_time: f32,
}

impl DegradationManager {
    /// Creates a new manager with a specified memory budget in bytes and target frame time in ms.
    pub fn new(budget: u64) -> Self {
        Self {
            current_level: QualityLevel::High,
            budget,
            target_frame_time: 16.67, // Default to 60 FPS
        }
    }

    /// Updates the quality level based on current memory usage and frame time.
    ///
    /// - Fallback: usage >= 95% of budget OR frame_time >= 1.2 * target
    /// - Low: usage >= 85% of budget OR frame_time >= 1.1 * target
    /// - Medium: usage >= 70% of budget OR frame_time >= 1.0 * target
    /// - High: usage >= 50% of budget AND frame_time < 1.0 * target
    /// - Ultra: usage < 50% of budget AND frame_time < 0.9 * target
    pub fn update(&mut self, current_usage: u64, frame_time: f32) -> Option<QualityLevel> {
        let usage_ratio = current_usage as f64 / self.budget as f64;
        let perf_ratio = frame_time as f64 / self.target_frame_time as f64;

        let next_level = if usage_ratio >= 0.95 || perf_ratio >= 1.2 {
            QualityLevel::Fallback
        } else if usage_ratio >= 0.85 || perf_ratio >= 1.1 {
            QualityLevel::Low
        } else if usage_ratio >= 0.70 || perf_ratio >= 1.0 {
            QualityLevel::Medium
        } else if usage_ratio >= 0.50 {
            QualityLevel::High
        } else {
            QualityLevel::Ultra
        };

        if next_level != self.current_level {
            self.current_level = next_level;
            Some(next_level)
        } else {
            None
        }
    }

    /// Returns the target resolution for procedural uploads.
    pub fn get_upload_resolution(&self) -> u32 {
        match self.current_level {
            QualityLevel::Ultra | QualityLevel::High => 128,
            _ => 64,
        }
    }

    /// Returns a multiplier for the VRAM budget of procedural assets.
    pub fn get_vram_budget_multiplier(&self) -> f32 {
        match self.current_level {
            QualityLevel::Ultra => 1.5,
            QualityLevel::High => 1.0,
            QualityLevel::Medium => 0.75,
            QualityLevel::Low => 0.5,
            QualityLevel::Fallback => 0.25,
        }
    }

    /// Returns the current quality level.
    pub fn current_level(&self) -> QualityLevel {
        self.current_level
    }

    /// Updates the memory budget.
    pub fn set_budget(&mut self, budget: u64) {
        self.budget = budget;
    }

    /// Returns the memory budget in bytes.
    pub fn budget(&self) -> u64 {
        self.budget
    }

    /// Sets the target frame time in milliseconds.
    pub fn set_target_frame_time(&mut self, target_ms: f32) {
        self.target_frame_time = target_ms;
    }
}
