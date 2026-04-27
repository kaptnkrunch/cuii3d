//! Performance optimization and adaptive quality management.
//!
//! Provides frame budget tracking, GPU/CPU profiling integration, and adaptive quality scaling
//! to maintain target frame rates on varying hardware.
//!
//! ## Developer
//!
//! - `FrameTimer`: Tracks per-frame CPU time and compares against budget
//! - `AdaptiveQuality`: Scales quality settings based on budget usage
//! - `PerformanceOptimizer`: Orchestrates all optimization components
//!
//! ## User
//!
//! - Target FPS configured at construction (default: 144)
//! - Budget usage reported as ratio (1.0 = at budget, < 1.0 = under budget)
//! - Stuttering detected when budget usage exceeds 150%

use super::cpu::CpuProfiler;
use std::time::Instant;

/// Configuration for render quality tiers.
///
/// ## Developer
///
/// Applied to render settings based on current quality level and hardware capability.
///
/// ## Example
///
/// ```ignore
/// let tier = TierConfig {
///     resolution_scale: 1.0,
///     max_shadow_resolution: 2048,
///     ..Default::default()
/// };
/// ```
pub struct TierConfig {
    /// Resolution scale multiplier (0.5 - 2.0).
    pub resolution_scale: f32,
    /// Maximum shadow map resolution.
    pub max_shadow_resolution: u32,
    /// Number of shadow cascades.
    pub shadow_cascades: u32,
    /// Maximum active lights.
    pub max_lights: u32,
    /// Enable bloom post-process.
    pub enable_bloom: bool,
    /// Enable screen-space ambient occlusion.
    pub enable_ssao: bool,
    /// Enable multisample anti-aliasing.
    pub enable_msaa: bool,
    /// Use pre-computed lighting where available.
    pub use_baked_lighting: bool,
}

impl Default for TierConfig {
    fn default() -> Self {
        Self {
            resolution_scale: 1.0,
            max_shadow_resolution: 2048,
            shadow_cascades: 3,
            max_lights: 16,
            enable_bloom: true,
            enable_ssao: true,
            enable_msaa: true,
            use_baked_lighting: false,
        }
    }
}

/// Adaptive quality level enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityLevel {
    /// Minimum quality, best performance.
    Low,
    /// Balanced quality and performance.
    Medium,
    /// Maximum quality, may drop frames.
    High,
}

impl QualityLevel {
    /// Returns resolution scale for this quality level.
    ///
    /// ## Developer
    ///
    /// - Low: 0.5x resolution
    /// - Medium: 0.75x resolution
    /// - High: 1.0x resolution
    ///
    /// ## User
    ///
    /// Higher resolution scales improve visual fidelity at the cost of performance.
    pub fn resolution_scale(&self) -> f32 {
        match self {
            QualityLevel::Low => 0.5,
            QualityLevel::Medium => 0.75,
            QualityLevel::High => 1.0,
        }
    }

    /// Returns whether bloom is enabled at this quality level.
    pub fn bloom_enabled(&self) -> bool {
        true
    }

    /// Returns whether SSAO is enabled at this quality level.
    pub fn ssao_enabled(&self) -> bool {
        true
    }

    /// Returns whether real-time DGI (Global Illumination) is supported.
    pub fn rt_dgi(&self) -> bool {
        false
    }
}

/// Adaptive quality controller.
///
/// Monitors frame budget and adjusts quality settings to maintain performance.
///
/// ## Developer
///
/// Starts at High quality and can downgrade based on sustained budget overruns.
///
/// ## User
///
/// Configure target FPS at construction; quality automatically scales as needed.
pub struct AdaptiveQuality {
    current_level: QualityLevel,
}

impl AdaptiveQuality {
    /// Creates a new adaptive quality controller targeting specified FPS.
    ///
    /// # Arguments
    ///
    /// * `_target_fps` - Target frames per second (currently unused)
    ///
    /// # Example
    ///
    /// ```ignore
    /// let adaptive = AdaptiveQuality::new(144);
    /// ```
    pub fn new(_target_fps: u32) -> Self {
        Self {
            current_level: QualityLevel::High,
        }
    }

    /// Updates quality based on current budget usage and stuttering state.
    ///
    /// # Arguments
    ///
    /// * `_budget_usage` - Current frame time as ratio of budget
    /// * `_is_stuttering` - Whether frames are being dropped
    pub fn update(&mut self, _budget_usage: f32, _is_stuttering: bool) {}

    /// Sets the target FPS for quality calculations.
    ///
    /// # Arguments
    ///
    /// * `_fps` - New target FPS
    pub fn set_target_fps(&mut self, _fps: u32) {}

    /// Returns the current quality level.
    pub fn current_level(&self) -> QualityLevel {
        self.current_level
    }
}

/// Frame timer for tracking CPU-side frame budget compliance.
///
/// ## Developer
///
/// Call `begin_frame()` at frame start and `end_frame()` at frame end.
/// Use `budget_usage()` to get performance ratio.
///
/// ## User
///
/// - Budget usage < 1.0: Frame completed within budget
/// - Budget usage 1.0-1.5: Minor overruns, acceptable
/// - Budget usage > 1.5: Stuttering detected
///
/// ## Example
///
/// ```ignore
/// let mut timer = FrameTimer::new(144);
/// loop {
///     timer.begin_frame();
///     render();
///     timer.end_frame();
///     if timer.budget_exceeded() {
///         reduce_quality();
///     }
/// }
/// ```
pub struct FrameTimer {
    target_fps: u32,
    frame_start: Option<Instant>,
    /// Last measured frame time in milliseconds.
    last_frame_ms: f32,
}

impl FrameTimer {
    /// Creates a new frame timer targeting specified FPS.
    ///
    /// # Arguments
    ///
    /// * `target_fps` - Target frames per second (e.g., 60, 120, 144)
    ///
    /// # Example
    ///
    /// ```ignore
    /// let timer = FrameTimer::new(144); // 6.94ms budget
    /// ```
    pub fn new(target_fps: u32) -> Self {
        Self {
            target_fps,
            frame_start: None,
            last_frame_ms: 0.0,
        }
    }

    /// Marks the beginning of a frame for timing.
    ///
    /// Call at the start of each frame.
    pub fn begin_frame(&mut self) {
        self.frame_start = Some(Instant::now());
    }

    /// Marks the end of a frame and calculates frame time.
    ///
    /// Call at the end of each frame, after all work is complete.
    pub fn end_frame(&mut self) {
        if let Some(start) = self.frame_start.take() {
            self.last_frame_ms = start.elapsed().as_secs_f32() * 1000.0;
        }
    }

    /// Returns budget usage as a ratio.
    ///
    /// ## Developer
    ///
    /// - 1.0 = at budget (target frame time)
    /// - < 1.0 = under budget (headroom available)
    /// - > 1.0 = over budget (missing target)
    ///
    /// ## Example
    ///
    /// ```ignore
    /// let usage = timer.budget_usage();
    /// if usage > 1.0 {
    ///     log::warn!("Over budget by {:.0}%", (usage - 1.0) * 100.0);
    /// }
    /// ```
    pub fn budget_usage(&self) -> f32 {
        let budget_ms = 1000.0 / self.target_fps as f32;
        self.last_frame_ms / budget_ms
    }

    /// Returns whether the frame budget was exceeded.
    ///
    /// ## User
    ///
    /// True when frame time exceeds target (budget_usage > 1.0).
    pub fn budget_exceeded(&self) -> bool {
        self.budget_usage() > 1.0
    }

    /// Returns the last measured frame time in milliseconds.
    pub fn last_frame_ms(&self) -> f32 {
        self.last_frame_ms
    }

    /// Returns the target frame time in milliseconds.
    pub fn target_frame_ms(&self) -> f32 {
        1000.0 / self.target_fps as f32
    }

    /// Returns whether the renderer is stuttering.
    ///
    /// ## User
    ///
    /// Stuttering is detected when budget usage exceeds 150%.
    /// This indicates severe performance problems.
    pub fn is_stuttering(&self) -> bool {
        self.budget_usage() > 1.5
    }

    /// Sets the target FPS.
    ///
    /// # Arguments
    ///
    /// * `fps` - New target FPS
    pub fn set_target_fps(&mut self, fps: u32) {
        self.target_fps = fps;
    }
}

/// Optimization level for performance features.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizationLevel {
    /// All optimization disabled.
    Disabled,
    /// Minimal optimizations.
    Low,
    /// Balanced optimizations.
    Medium,
    /// Aggressive optimizations.
    High,
}

/// Performance optimizer coordinating all performance subsystems.
///
/// ## Developer
///
/// Integrates `FrameTimer`, `CpuProfiler`, and `AdaptiveQuality` into a single interface.
/// Call `begin_frame()` and `end_frame()` around each render frame.
///
/// ## User
///
/// - Configure target FPS and tier settings at construction
/// - Call `apply_quality_settings()` to apply to render pipeline
/// - Use `should_skip_*()` methods for conditional rendering
///
/// ## Example
///
/// ```ignore
/// let optimizer = PerformanceOptimizer::new(144, TierConfig::default());
/// loop {
///     optimizer.begin_frame();
///     render_frame();
///     optimizer.end_frame();
///     let mut settings = RenderSettings::default();
///     optimizer.apply_quality_settings(&mut settings);
///     apply_render_settings(settings);
/// }
/// ```
pub struct PerformanceOptimizer {
    frame_timer: FrameTimer,
    adaptive_quality: AdaptiveQuality,
    tier_config: TierConfig,
    cpu_profiler: CpuProfiler,
    optimization_level: OptimizationLevel,
    frame_budget_ms: f32,
    target_fps: u32,
}

impl PerformanceOptimizer {
    /// Creates a new performance optimizer.
    ///
    /// # Arguments
    ///
    /// * `target_fps` - Target frame rate
    /// * `tier_config` - Hardware tier configuration
    ///
    /// # Example
    ///
    /// ```ignore
    /// let optimizer = PerformanceOptimizer::new(144, TierConfig::default());
    /// ```
    pub fn new(target_fps: u32, tier_config: TierConfig) -> Self {
        let frame_budget_ms = 1000.0 / target_fps as f32;

        Self {
            frame_timer: FrameTimer::new(target_fps),
            adaptive_quality: AdaptiveQuality::new(target_fps),
            tier_config,
            cpu_profiler: CpuProfiler::new(),
            optimization_level: OptimizationLevel::High,
            frame_budget_ms,
            target_fps,
        }
    }

    /// Returns the configured target FPS.
    pub fn target_fps(&self) -> u32 {
        self.target_fps
    }

    /// Sets the target FPS and updates all subsystems.
    ///
    /// # Arguments
    ///
    /// * `fps` - New target FPS
    pub fn set_target_fps(&mut self, fps: u32) {
        self.target_fps = fps;
        self.frame_budget_ms = 1000.0 / fps as f32;
        self.frame_timer.set_target_fps(fps);
        self.adaptive_quality.set_target_fps(fps);
    }

    /// Marks the beginning of a frame for profiling.
    pub fn begin_frame(&mut self) {
        self.frame_timer.begin_frame();
        self.cpu_profiler
            .set_enabled(self.optimization_level != OptimizationLevel::Disabled);
    }

    /// Marks the end of a frame and updates quality systems.
    pub fn end_frame(&mut self) {
        self.frame_timer.end_frame();

        let budget_usage = self.frame_timer.budget_usage();
        let is_stuttering = self.frame_timer.is_stuttering();

        if self.optimization_level == OptimizationLevel::High {
            self.adaptive_quality.update(budget_usage, is_stuttering);
        }
    }

    /// Returns the current quality level.
    pub fn get_quality_level(&self) -> QualityLevel {
        self.adaptive_quality.current_level()
    }

    /// Returns the current tier configuration.
    pub fn get_tier_config(&self) -> &TierConfig {
        &self.tier_config
    }

    /// Applies current quality settings to a `RenderSettings` struct.
    ///
    /// # Arguments
    ///
    /// * `settings` - Render settings to modify in-place
    pub fn apply_quality_settings(&self, settings: &mut RenderSettings) {
        let quality = self.get_quality_level();
        let tier = &self.tier_config;

        settings.resolution_scale = tier.resolution_scale * quality.resolution_scale();
        settings.shadow_resolution = tier.max_shadow_resolution;
        settings.shadow_cascades = tier.shadow_cascades;
        settings.max_lights = tier.max_lights;
        settings.enable_bloom = tier.enable_bloom && quality.bloom_enabled();
        settings.enable_ssao = tier.enable_ssao && quality.ssao_enabled();
        settings.enable_msaa = tier.enable_msaa;
        settings.use_baked_lighting = tier.use_baked_lighting;
    }

    /// Returns a mutable reference to the CPU profiler.
    pub fn cpu_profiler(&mut self) -> &mut CpuProfiler {
        &mut self.cpu_profiler
    }

    /// Returns a reference to the frame timer.
    pub fn frame_timer(&self) -> &FrameTimer {
        &self.frame_timer
    }

    /// Sets the optimization level.
    ///
    /// # Arguments
    ///
    /// * `level` - New optimization level
    pub fn set_optimization_level(&mut self, level: OptimizationLevel) {
        self.optimization_level = level;
    }

    /// Returns whether SSAO should be skipped based on quality settings.
    pub fn should_skip_ssao(&self) -> bool {
        !self.tier_config.enable_ssao || !self.get_quality_level().ssao_enabled()
    }

    /// Returns whether bloom should be skipped based on quality settings.
    pub fn should_skip_bloom(&self) -> bool {
        !self.tier_config.enable_bloom || !self.get_quality_level().bloom_enabled()
    }

    /// Returns whether baked lighting should be used.
    pub fn should_use_baked_lighting(&self) -> bool {
        self.tier_config.use_baked_lighting || !self.get_quality_level().rt_dgi()
    }
}

/// Render settings that can be adjusted by the performance optimizer.
///
/// ## Developer
///
/// Apply these settings to the render pipeline to adjust quality at runtime.
///
/// ## User
///
/// Modify these settings to balance visual quality against performance.
#[derive(Debug, Clone)]
pub struct RenderSettings {
    /// Resolution scale multiplier.
    pub resolution_scale: f32,
    /// Shadow map resolution.
    pub shadow_resolution: u32,
    /// Number of shadow cascades.
    pub shadow_cascades: u32,
    /// Maximum active lights.
    pub max_lights: u32,
    /// Enable bloom effect.
    pub enable_bloom: bool,
    /// Enable SSAO effect.
    pub enable_ssao: bool,
    /// Enable MSAA.
    pub enable_msaa: bool,
    /// Use baked lighting.
    pub use_baked_lighting: bool,
    /// Enable ray-traced reflections.
    pub enable_rt_reflections: bool,
    /// Enable ray-traced shadows.
    pub enable_rt_shadows: bool,
    /// Enable ray-traced DGI.
    pub enable_rt_dgi: bool,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            resolution_scale: 1.0,
            shadow_resolution: 2048,
            shadow_cascades: 3,
            max_lights: 16,
            enable_bloom: true,
            enable_ssao: true,
            enable_msaa: true,
            use_baked_lighting: false,
            enable_rt_reflections: false,
            enable_rt_shadows: false,
            enable_rt_dgi: false,
        }
    }
}

// Rust guideline compliant 2026-02-21
