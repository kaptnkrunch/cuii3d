//! Platform abstraction layer — wraps raw-window-handle and winit.
//!
//! Provides a single `PlatformWindow` handle and capability query so
//! the render and audio systems never import winit directly.

/// Detected platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Linux,
    MacOS,
    Unknown,
}

/// Logical display tier based on refresh-rate and resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayTier {
    High,   // 1080p+ @ 144 Hz+
    Medium, // 1080p @ 60 Hz
    Low,    // sub-1080p or 30 Hz
}

/// Capabilities query returned at engine startup.
#[derive(Debug)]
pub struct PlatformCapabilities {
    pub platform: Platform,
    pub display: DisplayTier,
    pub cpu_threads: usize,
}
