use parking_lot::RwLock;
use std::ffi::c_void;

use crate::streamline::error::{Result, StreamlineError};
use crate::streamline::ffi::{
    self, Boolean, DLSSMode, DLSSOptimalSettings, DLSSOptions, Feature, FrameToken, LogLevel,
    NISMode, NISOptions, Preferences, ReflexFFI, ReflexMode, ReflexOptions, ReflexState, RenderAPI,
    StreamlineFFI, ViewportHandle, DLSSFFI, NISFFI, StreamlineFeature,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeatureFlags {
    pub dlss: bool,
    pub dlss_g: bool,
    pub nis: bool,
    pub reflex: bool,
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            dlss: false,
            dlss_g: false,
            nis: false,
            reflex: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscalerChoice {
    None,
    NIS,
    DLSS,
}

pub struct StreamlineManager {
    ffi: StreamlineFFI,
    dlss: DLSSFFI,
    nis: NISFFI,
    reflex: ReflexFFI,
    features: FeatureFlags,
    current_viewport: ViewportHandle,
    current_frame: RwLock<Option<Box<FrameToken>>>,
    initialized: bool,
}

impl StreamlineManager {
    #[cfg(windows)]
    pub fn new(library_path: Option<&str>) -> Result<Self> {
        let path = library_path.unwrap_or("nvngx_streamline");

        let ffi = StreamlineFFI::new(path)
            .map_err(|e| StreamlineError::LibraryNotFound(e.to_string()))?;

        let mut manager = Self {
            ffi,
            dlss: DLSSFFI::new(&|_f, _n| None),
            nis: NISFFI::new(&|_f, _n| None),
            reflex: ReflexFFI::new(&|_f, _n| None),
            features: FeatureFlags::default(),
            current_viewport: ViewportHandle::default(),
            current_frame: RwLock::new(None),
            initialized: false,
        };

        manager.init()?;

        Ok(manager)
    }

    #[cfg(not(windows))]
    pub fn new(_library_path: Option<&str>) -> Result<Self> {
        Err(StreamlineError::LibraryNotFound(
            "Streamline is only supported on Windows".into(),
        ))
    }

    pub fn init(&mut self) -> Result<()> {
        let init_fn = self
            .ffi
            .sl_init()
            .map_err(|e| StreamlineError::FunctionLoadFailed(e.to_string()))?;

        let features = [
            Feature::DLSS,
            Feature::DLSS_G,
            Feature::NIS,
            Feature::Reflex,
        ];

        let mut prefs = Preferences::default();
        prefs.features_to_load = features.as_ptr();
        prefs.num_features_to_load = features.len() as u32;
        prefs.log_level = LogLevel::Default;
        prefs.render_api = RenderAPI::D3D12;

        let result = unsafe { init_fn(&prefs, ffi::SL_VERSION) };
        if let Some(err) = StreamlineError::from_result(result as i32) {
            return Err(err);
        }

        self.dlss = DLSSFFI::new(&|feature, name| self.get_feature_function(feature, name));
        self.nis = NISFFI::new(&|feature, name| self.get_feature_function(feature, name));
        self.reflex = ReflexFFI::new(&|feature, name| self.get_feature_function(feature, name));

        self.features = self.detect_features();
        self.initialized = true;

        Ok(())
    }

    pub fn detect_features(&self) -> FeatureFlags {
        FeatureFlags {
            dlss: self.dlss.is_available(),
            dlss_g: self.is_feature_loaded(Feature::DLSS_G),
            nis: self.nis.is_available(),
            reflex: self.reflex.is_available(),
        }
    }

    pub fn shutdown(&self) -> Result<()> {
        if !self.initialized {
            return Ok(());
        }

        let shutdown_fn = self
            .ffi
            .sl_shutdown()
            .map_err(|e| StreamlineError::FunctionLoadFailed(e.to_string()))?;

        let result = unsafe { shutdown_fn() };
        StreamlineError::from_result(result as i32)
            .map(Err)
            .unwrap_or(Ok(()))
    }

    pub fn is_feature_supported(&self, feature: Feature) -> bool {
        let support_fn = match self.ffi.sl_is_feature_supported() {
            Ok(f) => f,
            Err(_) => return false,
        };

        let result = unsafe { support_fn(feature, std::ptr::null()) };
        result == ffi::Result::Ok
    }

    pub fn is_feature_loaded(&self, feature: Feature) -> bool {
        let loaded_fn = match self.ffi.sl_is_feature_loaded() {
            Ok(f) => f,
            Err(_) => return false,
        };

        let mut loaded = 0u32;
        let result = unsafe { loaded_fn(feature, &mut loaded as *mut _ as *mut Boolean) };

        result == ffi::Result::Ok && loaded != 0
    }

    pub fn set_feature_loaded(&self, feature: Feature, loaded: bool) -> Result<()> {
        let set_fn = self
            .ffi
            .sl_set_feature_loaded()
            .map_err(|e| StreamlineError::FunctionLoadFailed(e.to_string()))?;

        let result = unsafe {
            set_fn(
                feature,
                if loaded {
                    Boolean::True
                } else {
                    Boolean::False
                },
            )
        };

        StreamlineError::from_result(result as i32)
            .map(Err)
            .unwrap_or(Ok(()))
    }

    pub fn get_feature_function(&self, feature: Feature, name: &str) -> Option<*mut c_void> {
        let func_fn = match self.ffi.sl_get_feature_function() {
            Ok(f) => f,
            Err(_) => return None,
        };

        let mut func: *mut c_void = std::ptr::null_mut();
        let name_bytes = name.as_bytes();

        let result = unsafe { func_fn(feature, name_bytes.as_ptr() as *const u8, &mut func) };

        if result == ffi::Result::Ok {
            Some(func)
        } else {
            None
        }
    }

    pub fn get_new_frame_token(&self, frame_index: Option<u32>) -> Result<ViewportHandle> {
        let token_fn = self
            .ffi
            .sl_get_new_frame_token()
            .map_err(|e| StreamlineError::FunctionLoadFailed(e.to_string()))?;

        let mut token: *mut FrameToken = std::ptr::null_mut();
        let frame_ptr = frame_index.as_ref().map(|f| f as *const u32);

        let result = unsafe { token_fn(&mut token, frame_ptr.unwrap_or(std::ptr::null())) };

        if result == ffi::Result::Ok && !token.is_null() {
            *self.current_frame.write() = Some(unsafe { Box::from_raw(token) });
            Ok(self.current_viewport)
        } else {
            Err(StreamlineError::EvaluationFailed(result as i32))
        }
    }

    pub fn get_dlss_optimal_settings(&self, options: &DLSSOptions) -> Option<DLSSOptimalSettings> {
        self.dlss.get_optimal_settings(options)
    }

    pub fn set_dlss_options(&self, options: &DLSSOptions) -> i32 {
        self.dlss.set_options(self.current_viewport, options)
    }

    pub fn set_nis_options(&self, options: &NISOptions) -> i32 {
        self.nis.set_options(self.current_viewport, options)
    }

    pub fn set_reflex_options(&self, options: &ReflexOptions) -> i32 {
        self.reflex.set_options(options)
    }

    pub fn get_reflex_state(&self) -> Option<ReflexState> {
        self.reflex.get_state()
    }

    pub fn reflex_sleep(&self) -> i32 {
        let frame = self.current_frame.read();
        if let Some(f) = frame.as_ref() {
            self.reflex.sleep(f)
        } else {
            -1
        }
    }

    pub fn features(&self) -> FeatureFlags {
        self.features
    }

    pub fn detect_best_upscaler(&self) -> UpscalerChoice {
        if self.features.dlss && self.is_feature_supported(Feature::DLSS) {
            UpscalerChoice::DLSS
        } else if self.features.nis && self.is_feature_supported(Feature::NIS) {
            UpscalerChoice::NIS
        } else {
            UpscalerChoice::None
        }
    }

    pub fn create_dlss_options(
        output_width: u32,
        output_height: u32,
        mode: DLSSMode,
        hdr: bool,
        auto_exposure: bool,
    ) -> DLSSOptions {
        DLSSOptions {
            mode,
            output_width,
            output_height,
            color_buffers_hdr: if hdr { Boolean::True } else { Boolean::False },
            use_auto_exposure: if auto_exposure {
                Boolean::True
            } else {
                Boolean::False
            },
            ..Default::default()
        }
    }

    pub fn create_nis_options(mode: NISMode, sharpness: f32, hdr: bool) -> NISOptions {
        let hdr_mode = if hdr {
            super::ffi::NISHDR::Linear
        } else {
            super::ffi::NISHDR::None
        };

        NISOptions {
            mode,
            hdr_mode,
            sharpness,
        }
    }

    pub fn create_reflex_options(mode: ReflexMode, frame_limit_us: u32) -> ReflexOptions {
        ReflexOptions {
            mode,
            frame_limit_us,
            ..Default::default()
        }
    }
}

impl Drop for StreamlineManager {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
