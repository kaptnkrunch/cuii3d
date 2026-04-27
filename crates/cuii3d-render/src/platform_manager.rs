use cuii3d_common::platform::{Platform, DisplayTier, PlatformCapabilities};

pub fn current_platform() -> Platform {
    #[cfg(target_os = "windows")]
    {
        Platform::Windows
    }
    #[cfg(target_os = "linux")]
    {
        Platform::Linux
    }
    #[cfg(target_os = "macos")]
    {
        Platform::MacOS
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos",)))]
    {
        Platform::Unknown
    }
}

pub fn platform_supports_vulkan(p: Platform) -> bool {
    matches!(p, Platform::Windows | Platform::Linux)
}

pub fn platform_supports_dx12(p: Platform) -> bool {
    matches!(p, Platform::Windows)
}

pub fn platform_supports_metal(p: Platform) -> bool {
    matches!(p, Platform::MacOS)
}

pub fn platform_preferred_wgpu_backend(p: Platform) -> &'static str {
    match p {
        Platform::Windows => "vulkan or dx12",
        Platform::Linux => "vulkan",
        Platform::MacOS => "metal",
        Platform::Unknown => "gl",
    }
}

pub fn detect_display_tier(width: u32, height: u32, refresh_hz: u32) -> DisplayTier {
    if width >= 1920 && height >= 1080 && refresh_hz >= 144 {
        DisplayTier::High
    } else if width >= 1920 && height >= 1080 {
        DisplayTier::Medium
    } else {
        DisplayTier::Low
    }
}

pub fn detect_platform_capabilities(width: u32, height: u32, refresh_hz: u32) -> PlatformCapabilities {
    PlatformCapabilities {
        platform: current_platform(),
        display: detect_display_tier(width, height, refresh_hz),
        cpu_threads: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4),
    }
}
