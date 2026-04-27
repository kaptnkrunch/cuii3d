use crate::streamline::ffi::streamline::{Boolean, Feature, ViewportHandle};
use std::ffi::c_void;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DLSSMode {
    Off = 0,
    MaxPerformance = 1,
    Balanced = 2,
    MaxQuality = 3,
    UltraPerformance = 4,
    UltraQuality = 5,
    DLAA = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DLSSPreset {
    Default = 0,
    PresetF = 6,
    PresetG = 7,
    PresetH = 8,
    PresetI = 9,
    PresetJ = 10,
    PresetK = 11,
    PresetL = 12,
    PresetM = 13,
    PresetN = 14,
    PresetO = 15,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct DLSSOptions {
    pub mode: DLSSMode,
    pub output_width: u32,
    pub output_height: u32,
    pub sharpness: f32,
    pub pre_exposure: f32,
    pub exposure_scale: f32,
    pub color_buffers_hdr: Boolean,
    pub indicator_invert_axis_x: Boolean,
    pub indicator_invert_axis_y: Boolean,
    pub dlaa_preset: DLSSPreset,
    pub quality_preset: DLSSPreset,
    pub balanced_preset: DLSSPreset,
    pub performance_preset: DLSSPreset,
    pub ultra_performance_preset: DLSSPreset,
    pub ultra_quality_preset: DLSSPreset,
    pub use_auto_exposure: Boolean,
    pub alpha_upscaling_enabled: Boolean,
}

impl Default for DLSSOptions {
    fn default() -> Self {
        Self {
            mode: DLSSMode::Off,
            output_width: u32::MAX,
            output_height: u32::MAX,
            sharpness: 0.0,
            pre_exposure: 1.0,
            exposure_scale: 1.0,
            color_buffers_hdr: Boolean::True,
            indicator_invert_axis_x: Boolean::False,
            indicator_invert_axis_y: Boolean::False,
            dlaa_preset: DLSSPreset::Default,
            quality_preset: DLSSPreset::Default,
            balanced_preset: DLSSPreset::Default,
            performance_preset: DLSSPreset::Default,
            ultra_performance_preset: DLSSPreset::Default,
            ultra_quality_preset: DLSSPreset::Default,
            use_auto_exposure: Boolean::False,
            alpha_upscaling_enabled: Boolean::False,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct DLSSOptimalSettings {
    pub optimal_render_width: u32,
    pub optimal_render_height: u32,
    pub optimal_sharpness: f32,
    pub render_width_min: u32,
    pub render_height_min: u32,
    pub render_width_max: u32,
    pub render_height_max: u32,
}

impl Default for DLSSOptimalSettings {
    fn default() -> Self {
        Self {
            optimal_render_width: 0,
            optimal_render_height: 0,
            optimal_sharpness: 0.0,
            render_width_min: 0,
            render_height_min: 0,
            render_width_max: u32::MAX,
            render_height_max: u32::MAX,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct DLSSState {
    pub estimated_vram_usage_in_bytes: u64,
}

impl Default for DLSSState {
    fn default() -> Self {
        Self {
            estimated_vram_usage_in_bytes: 0,
        }
    }
}

#[allow(non_camel_case_types)]
type PFN_slDLSSGetOptimalSettings =
    unsafe extern "system" fn(*const DLSSOptions, *mut DLSSOptimalSettings) -> i32;
type PFN_slDLSSGetState = unsafe extern "system" fn(ViewportHandle, *mut DLSSState) -> i32;
type PFN_slDLSSSetOptions = unsafe extern "system" fn(ViewportHandle, *const DLSSOptions) -> i32;

pub struct DLSSFFI {
    get_optimal_settings: Option<PFN_slDLSSGetOptimalSettings>,
    get_state: Option<PFN_slDLSSGetState>,
    set_options: Option<PFN_slDLSSSetOptions>,
}

impl crate::streamline::ffi::streamline::StreamlineFeature for DLSSFFI {
    type Options = DLSSOptions;
    type State = DLSSState;

    fn set_options(&self, viewport: Option<ViewportHandle>, options: &Self::Options) -> i32 {
        self.set_options(viewport.unwrap_or_default(), options)
    }

    fn get_state(&self, viewport: Option<ViewportHandle>) -> Option<Self::State> {
        self.get_state(viewport.unwrap_or_default())
    }

    fn is_available(&self) -> bool {
        self.get_optimal_settings.is_some()
    }
}

impl DLSSFFI {
    pub fn new(get_fn: &dyn Fn(Feature, &str) -> Option<*mut c_void>) -> Self {
        Self {
            get_optimal_settings: crate::load_func!(get_fn, Feature::DLSS, "slDLSSGetOptimalSettings"),
            get_state: crate::load_func!(get_fn, Feature::DLSS, "slDLSSGetState"),
            set_options: crate::load_func!(get_fn, Feature::DLSS, "slDLSSSetOptions"),
        }
    }

    pub fn get_optimal_settings(&self, options: &DLSSOptions) -> Option<DLSSOptimalSettings> {
        let func = self.get_optimal_settings?;
        let mut settings = DLSSOptimalSettings::default();
        let result = unsafe { func(options, &mut settings) };
        if result == 0 {
            Some(settings)
        } else {
            None
        }
    }

    pub fn get_state(&self, viewport: ViewportHandle) -> Option<DLSSState> {
        let func = self.get_state?;
        let mut state = DLSSState::default();
        let result = unsafe { func(viewport, &mut state) };
        if result == 0 {
            Some(state)
        } else {
            None
        }
    }

    pub fn set_options(&self, viewport: ViewportHandle, options: &DLSSOptions) -> i32 {
        if let Some(func) = self.set_options {
            unsafe { func(viewport, options) }
        } else {
            -1
        }
    }
}
