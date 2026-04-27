//! Performance profiler using ImGui
//!
//! Provides real-time performance monitoring with:
//! - FPS counter with min/max/avg
//! - Frame time histogram
//! - CPU/GPU timing breakdown
//! - Memory usage tracking
//! - Draw call statistics

pub mod cpu;
pub mod gpu;
pub mod optimizer;
pub mod utils;

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Frame timing data
#[derive(Debug, Clone)]
pub struct FrameTime {
    pub total_ms: f32,
    pub cpu_ms: f32,
    pub gpu_ms: f32,
    pub render_ms: f32,
    pub physics_ms: f32,
    pub audio_ms: f32,
    pub network_ms: f32,
    pub script_ms: f32,
}

/// FPS statistics
#[derive(Debug, Clone)]
pub struct FpsStats {
    pub current: f32,
    pub min: f32,
    pub max: f32,
    pub avg: f32,
    pub percentile_99: f32,
    pub percentile_95: f32,
    pub percentile_50: f32,
}

/// Performance profiler
pub struct Profiler {
    /// Frame history (last N frames)
    frame_history: VecDeque<FrameTime>,
    max_history: usize,
    fps_stats: FpsStats,
    fps_samples: VecDeque<f32>,
    max_fps_samples: usize,
    start_time: Instant,
    frame_count: u64,
    /// Timing categories
    pub draw_calls: u32,
    pub triangles: u32,
    pub entities: u32,
    pub textures: u32,
    pub materials: u32,
    pub gpu_memory_mb: f32,
    pub cpu_memory_mb: f32,
    /// Thresholds for warnings
    pub frame_time_warning_ms: f32,
    pub frame_time_critical_ms: f32,
}

impl Profiler {
    pub fn new(max_history: usize) -> Self {
        Self {
            frame_history: VecDeque::with_capacity(max_history),
            max_history,
            fps_stats: FpsStats {
                current: 0.0,
                min: f32::MAX,
                max: 0.0,
                avg: 0.0,
                percentile_99: 0.0,
                percentile_95: 0.0,
                percentile_50: 0.0,
            },
            fps_samples: VecDeque::with_capacity(max_history),
            max_fps_samples: max_history,
            start_time: Instant::now(),
            frame_count: 0,
            draw_calls: 0,
            triangles: 0,
            entities: 0,
            textures: 0,
            materials: 0,
            gpu_memory_mb: 0.0,
            cpu_memory_mb: 0.0,
            frame_time_warning_ms: 8.33,   // 120 FPS target
            frame_time_critical_ms: 16.67, // 60 FPS target
        }
    }

    /// Record a new frame
    pub fn record_frame(&mut self, frame_time: FrameTime) {
        self.frame_count += 1;

        // Add to history
        if self.frame_history.len() >= self.max_history {
            self.frame_history.pop_front();
        }
        self.frame_history.push_back(frame_time.clone());

        // Update FPS stats
        let fps = if frame_time.total_ms > 0.0 {
            1000.0 / frame_time.total_ms
        } else {
            0.0
        };

        if self.fps_samples.len() >= self.max_fps_samples {
            self.fps_samples.pop_front();
        }
        self.fps_samples.push_back(fps);

        self.update_fps_stats();
    }

    /// Update FPS statistics from samples
    fn update_fps_stats(&mut self) {
        if self.fps_samples.is_empty() {
            return;
        }

        let samples: Vec<f32> = self.fps_samples.iter().copied().collect();
        let current = samples.last().copied().unwrap_or(0.0);

        let min = samples.iter().cloned().fold(f32::INFINITY, f32::min);
        let max = samples.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let avg = samples.iter().sum::<f32>() / samples.len() as f32;

        self.fps_stats = FpsStats {
            current,
            min,
            max,
            avg,
            percentile_50: self::utils::calculate_percentile(&samples, 0.5).unwrap_or(0.0),
            percentile_95: self::utils::calculate_percentile(&samples, 0.95).unwrap_or(0.0),
            percentile_99: self::utils::calculate_percentile(&samples, 0.99).unwrap_or(0.0),
        };
    }


    pub fn avg_fps(&self) -> f32 {
        self.fps_stats.avg
    }

    /// Get current FPS
    pub fn fps(&self) -> f32 {
        self.fps_stats.current
    }

    /// Get frame time stats
    pub fn frame_time_stats(&self) -> Option<FrameTime> {
        self.frame_history.back().cloned()
    }

    /// Get average frame time
    pub fn avg_frame_time(&self) -> f32 {
        if self.frame_history.is_empty() {
            return 0.0;
        }
        self.frame_history.iter().map(|f| f.total_ms).sum::<f32>() / self.frame_history.len() as f32
    }

    /// Check if performance is within target
    pub fn performance_status(&self) -> PerformanceStatus {
        let avg = self.avg_frame_time();
        if avg <= self.frame_time_warning_ms {
            PerformanceStatus::Good
        } else if avg <= self.frame_time_critical_ms {
            PerformanceStatus::Warning
        } else {
            PerformanceStatus::Critical
        }
    }

    /// Get elapsed time since profiler started
    pub fn elapsed(&self) -> Duration {
        self.start_time.elapsed()
    }

    /// Get total frames recorded
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Reset all statistics
    pub fn reset(&mut self) {
        self.frame_history.clear();
        self.fps_samples.clear();
        self.start_time = Instant::now();
        self.frame_count = 0;
        self.fps_stats = FpsStats {
            current: 0.0,
            min: f32::MAX,
            max: 0.0,
            avg: 0.0,
            percentile_99: 0.0,
            percentile_95: 0.0,
            percentile_50: 0.0,
        };
    }

    /// Show profiler UI using ImGui
    pub fn show_ui(&self, ui: &imgui::Ui) {
        ui.window("Performance Profiler")
            .size([400.0, 500.0], imgui::Condition::FirstUseEver)
            .build(|| {
                self.show_fps_section(ui);
                ui.separator();
                self.show_frame_time_section(ui);
                ui.separator();
                self.show_resource_section(ui);
                ui.separator();
                self.show_history_graph(ui);
            });
    }

    fn show_fps_section(&self, ui: &imgui::Ui) {
        ui.text("FPS");
        ui.same_line();

        let status = self.performance_status();
        let color = match status {
            PerformanceStatus::Good => [0.0, 1.0, 0.0, 1.0],
            PerformanceStatus::Warning => [1.0, 1.0, 0.0, 1.0],
            PerformanceStatus::Critical => [1.0, 0.0, 0.0, 1.0],
        };

        ui.text_colored(color, format!("{:.1}", self.fps_stats.current));

        ui.text(&format!(
            "Min: {:.1} | Max: {:.1} | Avg: {:.1}",
            self.fps_stats.min, self.fps_stats.max, self.fps_stats.avg
        ));

        ui.text(&format!(
            "P50: {:.1} | P95: {:.1} | P99: {:.1}",
            self.fps_stats.percentile_50,
            self.fps_stats.percentile_95,
            self.fps_stats.percentile_99
        ));
    }

    fn show_frame_time_section(&self, ui: &imgui::Ui) {
        ui.text("Frame Time Breakdown");

        if let Some(frame) = self.frame_history.back() {
            self.show_bar(ui, "Total", frame.total_ms, 16.67);
            self.show_bar(ui, "CPU", frame.cpu_ms, 8.0);
            self.show_bar(ui, "GPU", frame.gpu_ms, 8.0);
            self.show_bar(ui, "Render", frame.render_ms, 6.0);
            self.show_bar(ui, "Physics", frame.physics_ms, 3.0);
            self.show_bar(ui, "Audio", frame.audio_ms, 1.0);
            self.show_bar(ui, "Network", frame.network_ms, 1.0);
            self.show_bar(ui, "Script", frame.script_ms, 1.0);
        }
    }

    fn show_bar(&self, ui: &imgui::Ui, label: &str, value: f32, threshold: f32) {
        let pct = (value / threshold).min(1.0);
        let color = if value <= threshold * 0.8 {
            [0.0, 0.8, 0.0, 1.0]
        } else if value <= threshold {
            [1.0, 1.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0, 1.0]
        };

        ui.text(label);
        ui.same_line();
        ui.text_colored(color, &format!("{:.2}ms ({:.1}%)", value, pct * 100.0));
    }

    fn show_resource_section(&self, ui: &imgui::Ui) {
        ui.text("Resources");
        ui.text(&format!("Draw Calls: {}", self.draw_calls));
        ui.text(&format!("Triangles: {}", self.triangles));
        ui.text(&format!("Entities: {}", self.entities));
        ui.text(&format!("Textures: {}", self.textures));
        ui.text(&format!("Materials: {}", self.materials));
        ui.text(&format!("GPU Memory: {:.1} MB", self.gpu_memory_mb));
        ui.text(&format!("CPU Memory: {:.1} MB", self.cpu_memory_mb));
    }

    fn show_history_graph(&self, ui: &imgui::Ui) {
        ui.text(&format!(
            "Frame Time History (last {} frames)",
            self.max_history
        ));

        // Simple text-based graph
        if self.frame_history.is_empty() {
            ui.text("No data yet...");
            return;
        }

        let max_ms = self
            .frame_history
            .iter()
            .map(|f| f.total_ms)
            .fold(0.0f32, f32::max)
            .max(16.67);

        let graph_width = 350.0;
        let graph_height = 60.0;
        let bar_width = graph_width / self.max_history as f32;

        for (i, frame) in self.frame_history.iter().enumerate() {
            let height = (frame.total_ms / max_ms) * graph_height;
            let _x = i as f32 * bar_width;
            let _y = graph_height - height;

            let color = if frame.total_ms <= self.frame_time_warning_ms {
                [0.0, 0.8, 0.0, 1.0]
            } else if frame.total_ms <= self.frame_time_critical_ms {
                [1.0, 1.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0, 1.0]
            };

            // Draw a simple bar using text (placeholder - real impl would use draw list)
            ui.text_colored(color, &format!("{:.1}", frame.total_ms));
        }
    }
}

impl Default for Profiler {
    fn default() -> Self {
        Self::new(120) // 2 seconds at 60 FPS
    }
}

/// Performance status indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceStatus {
    Good,
    Warning,
    Critical,
}

/// Timing scope for measuring code blocks
pub struct TimingScope {
    start: Instant,
    label: String,
    result: Option<f32>,
}

impl TimingScope {
    pub fn new(label: &str) -> Self {
        Self {
            start: Instant::now(),
            label: label.to_string(),
            result: None,
        }
    }

    pub fn elapsed_ms(&self) -> f32 {
        self.start.elapsed().as_secs_f32() * 1000.0
    }
}

impl Drop for TimingScope {
    fn drop(&mut self) {
        self.result = Some(self.elapsed_ms());
        // Never unwrap in a destructor — a panic here aborts the process
        // immediately because it unwinds through another panic or through Drop.
        log::debug!(
            "[Timing] {}: {:.2}ms",
            self.label,
            self.result.unwrap_or(0.0)
        );
    }
}
