//! Frame pacing module for RustEngine
//! 
//! Provides smooth frame delivery with:
//! - Frametime tracking and analysis
//! - Adaptive quality system
//! - Triple buffering
//! - Performance metrics overlay

pub mod frametime;
pub mod quality;
pub mod triple_buffer;
pub mod metrics;

pub use frametime::FrameTimer;
pub use quality::{QualityLevel, AdaptiveQuality};

// Rust guideline compliant 2026-02-21
