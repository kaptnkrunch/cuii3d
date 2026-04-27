use crate::streamline::ffi::streamline::{Feature, FrameToken, ViewportHandle};
use std::ffi::c_void;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ReflexMode {
    Off = 0,
    LowLatency = 1,
    LowLatencyWithBoost = 2,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ReflexOptions {
    pub mode: ReflexMode,
    pub frame_limit_us: u32,
    pub use_markers_to_optimize: bool,
    pub virtual_key: u16,
    pub id_thread: u32,
}

impl Default for ReflexOptions {
    fn default() -> Self {
        Self {
            mode: ReflexMode::Off,
            frame_limit_us: 0,
            use_markers_to_optimize: false,
            virtual_key: 0,
            id_thread: 0,
        }
    }
}

pub const REFLEX_FRAME_REPORT_COUNT: usize = 64;

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ReflexReport {
    pub frame_id: u64,
    pub input_sample_time: u64,
    pub sim_start_time: u64,
    pub sim_end_time: u64,
    pub render_submit_start_time: u64,
    pub render_submit_end_time: u64,
    pub present_start_time: u64,
    pub present_end_time: u64,
    pub driver_start_time: u64,
    pub driver_end_time: u64,
    pub os_render_queue_start_time: u64,
    pub os_render_queue_end_time: u64,
    pub gpu_render_start_time: u64,
    pub gpu_render_end_time: u64,
    pub gpu_active_render_time_us: u32,
    pub gpu_frame_time_us: u32,
}

impl Default for ReflexReport {
    fn default() -> Self {
        Self {
            frame_id: 0,
            input_sample_time: 0,
            sim_start_time: 0,
            sim_end_time: 0,
            render_submit_start_time: 0,
            render_submit_end_time: 0,
            present_start_time: 0,
            present_end_time: 0,
            driver_start_time: 0,
            driver_end_time: 0,
            os_render_queue_start_time: 0,
            os_render_queue_end_time: 0,
            gpu_render_start_time: 0,
            gpu_render_end_time: 0,
            gpu_active_render_time_us: 0,
            gpu_frame_time_us: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ReflexState {
    pub low_latency_available: bool,
    pub latency_report_available: bool,
    pub stats_window_message: u32,
    pub frame_report: [ReflexReport; REFLEX_FRAME_REPORT_COUNT],
    pub flash_indicator_driver_controlled: bool,
}

impl Default for ReflexState {
    fn default() -> Self {
        Self {
            low_latency_available: false,
            latency_report_available: false,
            stats_window_message: 0,
            frame_report: [ReflexReport::default(); REFLEX_FRAME_REPORT_COUNT],
            flash_indicator_driver_controlled: false,
        }
    }
}

#[allow(non_camel_case_types)]
type PFN_slReflexGetState = unsafe extern "system" fn(*mut ReflexState) -> i32;
type PFN_slReflexSleep = unsafe extern "system" fn(*const FrameToken) -> i32;
type PFN_slReflexSetOptions = unsafe extern "system" fn(*const ReflexOptions) -> i32;

pub struct ReflexFFI {
    get_state: Option<PFN_slReflexGetState>,
    sleep: Option<PFN_slReflexSleep>,
    set_options: Option<PFN_slReflexSetOptions>,
}

impl crate::streamline::ffi::streamline::StreamlineFeature for ReflexFFI {
    type Options = ReflexOptions;
    type State = ReflexState;

    fn set_options(&self, _viewport: Option<ViewportHandle>, options: &Self::Options) -> i32 {
        self.set_options(options)
    }

    fn get_state(&self, _viewport: Option<ViewportHandle>) -> Option<Self::State> {
        self.get_state()
    }

    fn is_available(&self) -> bool {
        self.set_options.is_some()
    }
}

impl ReflexFFI {
    pub fn new(get_fn: &dyn Fn(Feature, &str) -> Option<*mut c_void>) -> Self {
        Self {
            get_state: crate::load_func!(get_fn, Feature::Reflex, "slReflexGetState"),
            sleep: crate::load_func!(get_fn, Feature::Reflex, "slReflexSleep"),
            set_options: crate::load_func!(get_fn, Feature::Reflex, "slReflexSetOptions"),
        }
    }

    pub fn get_state(&self) -> Option<ReflexState> {
        let func = self.get_state?;
        let mut state = ReflexState::default();
        let result = unsafe { func(&mut state) };
        if result == 0 {
            Some(state)
        } else {
            None
        }
    }

    pub fn sleep(&self, frame: &FrameToken) -> i32 {
        if let Some(func) = self.sleep {
            unsafe { func(frame) }
        } else {
            -1
        }
    }

    pub fn set_options(&self, options: &ReflexOptions) -> i32 {
        if let Some(func) = self.set_options {
            unsafe { func(options) }
        } else {
            -1
        }
    }
}
