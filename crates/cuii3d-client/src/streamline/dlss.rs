use crate::streamline::ffi::{DLSSMode, DLSSOptimalSettings};
use crate::streamline::manager::StreamlineManager;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DlssQuality {
    UltraPerformance,
    Performance,
    Balanced,
    Quality,
    UltraQuality,
    DLAA,
}

impl DlssQuality {
    pub fn to_mode(&self) -> DLSSMode {
        match self {
            DlssQuality::UltraPerformance => DLSSMode::UltraPerformance,
            DlssQuality::Performance => DLSSMode::MaxPerformance,
            DlssQuality::Balanced => DLSSMode::Balanced,
            DlssQuality::Quality => DLSSMode::MaxQuality,
            DlssQuality::UltraQuality => DLSSMode::UltraQuality,
            DlssQuality::DLAA => DLSSMode::DLAA,
        }
    }

    pub fn scale(&self) -> f32 {
        match self {
            DlssQuality::UltraPerformance => 0.25,
            DlssQuality::Performance => 0.50,
            DlssQuality::Balanced => 0.58,
            DlssQuality::Quality => 0.66,
            DlssQuality::UltraQuality => 0.75,
            DlssQuality::DLAA => 1.0,
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "ultra_performance" | "ultraperformance" => DlssQuality::UltraPerformance,
            "performance" => DlssQuality::Performance,
            "balanced" => DlssQuality::Balanced,
            "quality" => DlssQuality::Quality,
            "ultra_quality" | "ultraquality" => DlssQuality::UltraQuality,
            "dlaa" => DlssQuality::DLAA,
            _ => DlssQuality::Balanced,
        }
    }
}

pub struct DlssPass {
    output_width: u32,
    output_height: u32,
    quality: DlssQuality,
    optimal_settings: Option<DLSSOptimalSettings>,
    enabled: bool,
}

impl DlssPass {
    pub fn new(
        manager: &StreamlineManager,
        output_width: u32,
        output_height: u32,
        quality: DlssQuality,
        hdr: bool,
        auto_exposure: bool,
    ) -> Option<Self> {
        let options = StreamlineManager::create_dlss_options(
            output_width,
            output_height,
            quality.to_mode(),
            hdr,
            auto_exposure,
        );

        let optimal_settings = manager.get_dlss_optimal_settings(&options);

        Some(Self {
            output_width,
            output_height,
            quality,
            optimal_settings,
            enabled: true,
        })
    }

    pub fn set_quality(&mut self, quality: DlssQuality) {
        self.quality = quality;
    }

    pub fn quality(&self) -> DlssQuality {
        self.quality
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn get_render_size(&self) -> (u32, u32) {
        if let Some(settings) = &self.optimal_settings {
            (
                settings.optimal_render_width,
                settings.optimal_render_height,
            )
        } else {
            let scale = self.quality.scale();
            (
                (self.output_width as f32 * scale) as u32,
                (self.output_height as f32 * scale) as u32,
            )
        }
    }

    pub fn get_display_size(&self) -> (u32, u32) {
        (self.output_width, self.output_height)
    }

    pub fn get_sharpness(&self) -> f32 {
        self.optimal_settings
            .map(|s| s.optimal_sharpness)
            .unwrap_or(0.5)
    }

    pub fn estimated_vram(&self) -> u64 {
        self.optimal_settings.map(|_| 0).unwrap_or(0)
    }

    pub fn calculate_render_size(
        display_width: u32,
        display_height: u32,
        quality: DlssQuality,
    ) -> (u32, u32) {
        let scale = quality.scale();
        (
            (display_width as f32 * scale) as u32,
            (display_height as f32 * scale) as u32,
        )
    }
}

pub struct DlssConfig {
    pub quality: DlssQuality,
    pub enable_sharpening: bool,
    pub enable_frame_generation: bool,
    pub enable_auto_exposure: bool,
    pub exposure_multiplier: f32,
    pub hdr: bool,
}

impl Default for DlssConfig {
    fn default() -> Self {
        Self {
            quality: DlssQuality::Balanced,
            enable_sharpening: true,
            enable_frame_generation: false,
            enable_auto_exposure: true,
            exposure_multiplier: 1.0,
            hdr: false,
        }
    }
}
