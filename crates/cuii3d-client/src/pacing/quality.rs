use std::cmp::Ordering;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityLevel {
    Low = 0,
    Medium = 1,
    High = 2,
    Ultra = 3,
}

impl PartialOrd for QualityLevel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QualityLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        (*self as u32).cmp(&(*other as u32))
    }
}

impl QualityLevel {
    pub fn resolution_scale(&self) -> f32 {
        match self {
            QualityLevel::Low => 0.5,
            QualityLevel::Medium => 0.75,
            QualityLevel::High => 0.9,
            QualityLevel::Ultra => 1.0,
        }
    }

    pub fn shadow_quality(&self) -> u32 {
        match self {
            QualityLevel::Low => 512,
            QualityLevel::Medium => 1024,
            QualityLevel::High => 2048,
            QualityLevel::Ultra => 4096,
        }
    }

    pub fn shadow_cascades(&self) -> u32 {
        match self {
            QualityLevel::Low => 1,
            QualityLevel::Medium => 2,
            QualityLevel::High => 3,
            QualityLevel::Ultra => 4,
        }
    }

    pub fn max_lights(&self) -> u32 {
        match self {
            QualityLevel::Low => 4,
            QualityLevel::Medium => 8,
            QualityLevel::High => 16,
            QualityLevel::Ultra => 32,
        }
    }

    pub fn bloom_enabled(&self) -> bool {
        *self >= QualityLevel::Medium
    }

    pub fn ssao_enabled(&self) -> bool {
        *self >= QualityLevel::High
    }

    pub fn rt_reflections(&self) -> bool {
        *self == QualityLevel::Ultra
    }

    pub fn rt_shadows(&self) -> bool {
        *self >= QualityLevel::High
    }

    pub fn rt_dgi(&self) -> bool {
        *self == QualityLevel::Ultra
    }

    pub fn index(&self) -> u32 {
        *self as u32
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            0 => QualityLevel::Low,
            1 => QualityLevel::Medium,
            2 => QualityLevel::High,
            3 => QualityLevel::Ultra,
            _ => QualityLevel::High,
        }
    }
}

pub struct AdaptiveQuality {
    current_level: QualityLevel,
    target_frametime: Duration,
    hysteresis_up: u32,
    hysteresis_down: u32,
    consecutive_good_frames: u32,
    consecutive_bad_frames: u32,
    min_quality: QualityLevel,
    max_quality: QualityLevel,
    headroom_threshold: f32,
    budget_threshold: f32,
}

impl AdaptiveQuality {
    pub fn new(target_fps: u32) -> Self {
        Self {
            current_level: QualityLevel::High,
            target_frametime: Duration::from_millis(1000 / target_fps as u64),
            hysteresis_up: 30,
            hysteresis_down: 10,
            consecutive_good_frames: 0,
            consecutive_bad_frames: 0,
            min_quality: QualityLevel::Low,
            max_quality: QualityLevel::Ultra,
            headroom_threshold: 0.15,
            budget_threshold: 0.85,
        }
    }

    pub fn current_level(&self) -> QualityLevel {
        self.current_level
    }

    pub fn set_target_fps(&mut self, fps: u32) {
        self.target_frametime = Duration::from_millis(1000 / fps as u64);
    }

    pub fn set_quality_range(&mut self, min: QualityLevel, max: QualityLevel) {
        self.min_quality = min;
        self.max_quality = max;

        if self.current_level < min {
            self.current_level = min;
        }
        if self.current_level > max {
            self.current_level = max;
        }
    }

    pub fn update(&mut self, budget_usage: f32, is_stuttering: bool) {
        let at_budget = budget_usage > self.budget_threshold;
        let has_headroom = budget_usage < (1.0 - self.headroom_threshold);

        if at_budget || is_stuttering {
            self.consecutive_bad_frames += 1;
            self.consecutive_good_frames = 0;

            if self.consecutive_bad_frames >= self.hysteresis_down {
                if self.current_level > self.min_quality {
                    self.current_level =
                        QualityLevel::from_index(self.current_level.index().saturating_sub(1));
                }
                self.consecutive_bad_frames = 0;
            }
        } else if has_headroom {
            self.consecutive_good_frames += 1;
            self.consecutive_bad_frames = 0;

            if self.consecutive_good_frames >= self.hysteresis_up {
                if self.current_level < self.max_quality {
                    self.current_level = QualityLevel::from_index(self.current_level.index() + 1);
                }
                self.consecutive_good_frames = 0;
            }
        } else {
            self.consecutive_good_frames = self.consecutive_good_frames.saturating_sub(1);
            self.consecutive_bad_frames = self.consecutive_bad_frames.saturating_sub(1);
        }
    }

    pub fn force_quality(&mut self, level: QualityLevel) {
        if level >= self.min_quality && level <= self.max_quality {
            self.current_level = level;
            self.consecutive_good_frames = 0;
            self.consecutive_bad_frames = 0;
        }
    }
}

impl Default for AdaptiveQuality {
    fn default() -> Self {
        Self::new(144)
    }
}

// Rust guideline compliant 2026-02-21
