use crate::streamline::ffi::streamline::{Feature, ViewportHandle};
use std::ffi::c_void;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum NISMode {
    Off = 0,
    Scaler = 1,
    Sharpen = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum NISHDR {
    None = 0,
    Linear = 1,
    PQ = 2,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct NISOptions {
    pub mode: NISMode,
    pub hdr_mode: NISHDR,
    pub sharpness: f32,
}

impl Default for NISOptions {
    fn default() -> Self {
        Self {
            mode: NISMode::Off,
            hdr_mode: NISHDR::None,
            sharpness: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct NISState {
    pub estimated_vram_usage_in_bytes: u64,
}

impl Default for NISState {
    fn default() -> Self {
        Self {
            estimated_vram_usage_in_bytes: 0,
        }
    }
}

#[allow(non_camel_case_types)]
type PFN_slNISSetOptions = unsafe extern "system" fn(ViewportHandle, *const NISOptions) -> i32;
type PFN_slNISGetState = unsafe extern "system" fn(ViewportHandle, *mut NISState) -> i32;

pub struct NISFFI {
    set_options: Option<PFN_slNISSetOptions>,
    get_state: Option<PFN_slNISGetState>,
}

impl crate::streamline::ffi::streamline::StreamlineFeature for NISFFI {
    type Options = NISOptions;
    type State = NISState;

    fn set_options(&self, viewport: Option<ViewportHandle>, options: &Self::Options) -> i32 {
        self.set_options(viewport.unwrap_or_default(), options)
    }

    fn get_state(&self, viewport: Option<ViewportHandle>) -> Option<Self::State> {
        self.get_state(viewport.unwrap_or_default())
    }

    fn is_available(&self) -> bool {
        self.set_options.is_some()
    }
}

impl NISFFI {
    pub fn new(get_fn: &dyn Fn(Feature, &str) -> Option<*mut c_void>) -> Self {
        Self {
            set_options: crate::load_func!(get_fn, Feature::NIS, "slNISSetOptions"),
            get_state: crate::load_func!(get_fn, Feature::NIS, "slNISGetState"),
        }
    }

    pub fn set_options(&self, viewport: ViewportHandle, options: &NISOptions) -> i32 {
        if let Some(func) = self.set_options {
            unsafe { func(viewport, options) }
        } else {
            -1
        }
    }

    pub fn get_state(&self, viewport: ViewportHandle) -> Option<NISState> {
        let func = self.get_state?;
        let mut state = NISState::default();
        let result = unsafe { func(viewport, &mut state) };
        if result == 0 {
            Some(state)
        } else {
            None
        }
    }
}
