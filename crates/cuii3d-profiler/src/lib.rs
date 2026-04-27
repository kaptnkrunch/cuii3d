// Rust guideline compliant 2026-02-21

//! RustEngine Profiler — lightweight CPU-side frame profiler.
//!
//! Provides zero-overhead (when disabled) frame timing, named scope spans,
//! and rolling statistics aggregated per-label.  Designed for a 144 Hz game
//! loop: all hot paths are allocation-free and lock-free on the read side.
//!
//! # Architecture
//! - [`FrameTimer`] — tracks frame number, delta time, and FPS.
//! - [`Span`] — RAII guard that records start/end times for a named scope.
//! - [`Profiler`] — collects spans; call [`Profiler::begin_frame`] each tick.
//! - [`ProfilerStats`] — snapshot of per-label min/max/avg timings.
//!
//! # Example
//! ```rust
//! use cuii3d_profiler::{Profiler, FrameTimer};
//!
//! let mut profiler = Profiler::new(120); // keep 120 frames of history
//! let mut timer    = FrameTimer::new();
//!
//! // Game loop iteration:
//! let dt = timer.tick();
//! profiler.begin_frame();
//!
//! {
//!     let _span = profiler.span("physics");
//!     // ... physics update ...
//! }
//! {
//!     let _span = profiler.span("render");
//!     // ... render ...
//! }
//!
//! profiler.end_frame();
//! let stats = profiler.stats();
//! // stats["physics"].avg_ms() etc.
//! ```

pub mod frame_timer;
pub mod profiler;
pub mod stats;
pub mod debug;

pub use frame_timer::FrameTimer;
pub use profiler::{Profiler, Span, FrameTime};
pub use stats::{LabelStats, ProfilerStats};
pub use debug::*;
