use libloading::{Library, Symbol};
use std::ffi::c_void;

pub const SL_VERSION: u64 = 0x0002000a;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Feature {
    DLSS = 0,
    NRDInvalid = 1,
    NIS = 2,
    Reflex = 3,
    PCL = 4,
    DeepDVC = 5,
    Latewarp = 6,
    DLSS_G = 1000,
    DLSS_RR = 1001,
    NvPerf = 1002,
    DirectSR = 1003,
    ImGUI = 9999,
    Common = u32::MAX,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Result {
    Ok = 0,
    ErrorGeneric = 1,
    ErrorUnavailable = 2,
    ErrorInvalidParameter = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum RenderAPI {
    D3D11 = 0,
    D3D12 = 1,
    Vulkan = 2,
    Unsupported = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Boolean {
    False = 0,
    True = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LogLevel {
    Off = 0,
    Default = 1,
    Verbose = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PreferenceFlags {
    DisableCLStateTracking = 1 << 0,
    DisableDebugText = 1 << 1,
    UseManualHooking = 1 << 2,
    AllowOTA = 1 << 3,
    BypassOSVersionCheck = 1 << 4,
    UseDXGIFactoryProxy = 1 << 5,
    LoadDownloadedPlugins = 1 << 6,
    UseFrameBasedResourceTagging = 1 << 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ResourceType {
    Tex2D = 0,
    Buffer = 1,
    CommandQueue = 2,
    CommandBuffer = 3,
    CommandPool = 4,
    Fence = 5,
    Swapchain = 6,
    HostFence = 7,
    Unknown = 8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ResourceLifecycle {
    OnlyValidNow = 0,
    ValidUntilPresent = 1,
    ValidUntilEvaluate = 2,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub build: u32,
}

impl Default for Version {
    fn default() -> Self {
        Self {
            major: 0,
            minor: 0,
            patch: 0,
            build: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Extent {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl Default for Extent {
    fn default() -> Self {
        Self {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C, align(8))]
pub struct Preferences {
    pub show_console: Boolean,
    pub log_level: LogLevel,
    pub paths_to_plugins: *const *const u16,
    pub num_paths_to_plugins: u32,
    pub path_to_logs_and_data: *const u16,
    pub allocate_callback: *const c_void,
    pub release_callback: *const c_void,
    pub log_message_callback: *const c_void,
    pub flags: u64,
    pub features_to_load: *const Feature,
    pub num_features_to_load: u32,
    pub application_id: u32,
    pub engine_type: u32,
    pub engine_version: *const u8,
    pub project_id: *const u8,
    pub render_api: RenderAPI,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            show_console: Boolean::False,
            log_level: LogLevel::Default,
            paths_to_plugins: std::ptr::null(),
            num_paths_to_plugins: 0,
            path_to_logs_and_data: std::ptr::null(),
            allocate_callback: std::ptr::null(),
            release_callback: std::ptr::null(),
            log_message_callback: std::ptr::null(),
            flags: PreferenceFlags::DisableCLStateTracking as u64
                | PreferenceFlags::AllowOTA as u64
                | PreferenceFlags::LoadDownloadedPlugins as u64,
            features_to_load: std::ptr::null(),
            num_features_to_load: 0,
            application_id: 0,
            engine_type: 0,
            engine_version: std::ptr::null(),
            project_id: std::ptr::null(),
            render_api: RenderAPI::D3D12,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FrameToken {
    _private: [u8; 0],
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ViewportHandle {
    pub value: u32,
}

impl Default for ViewportHandle {
    fn default() -> Self {
        Self { value: u32::MAX }
    }
}

impl ViewportHandle {
    pub fn new(value: u32) -> Self {
        Self { value }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FeatureRequirements {
    pub flags: u32,
    pub max_num_cpu_threads: u32,
    pub max_num_viewports: u32,
    pub num_required_tags: u32,
    pub required_tags: *const u32,
    pub os_version_detected: Version,
    pub os_version_required: Version,
    pub driver_version_detected: Version,
    pub driver_version_required: Version,
}

impl Default for FeatureRequirements {
    fn default() -> Self {
        Self {
            flags: 0,
            max_num_cpu_threads: 0,
            max_num_viewports: 0,
            num_required_tags: 0,
            required_tags: std::ptr::null(),
            os_version_detected: Version::default(),
            os_version_required: Version::default(),
            driver_version_detected: Version::default(),
            driver_version_required: Version::default(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FeatureVersion {
    pub version_sl: Version,
    pub version_ngx: Version,
}

impl Default for FeatureVersion {
    fn default() -> Self {
        Self {
            version_sl: Version::default(),
            version_ngx: Version::default(),
        }
    }
}

pub trait StreamlineFeature {
    type Options;
    type State;

    fn set_options(&self, viewport: Option<ViewportHandle>, options: &Self::Options) -> i32;
    fn get_state(&self, viewport: Option<ViewportHandle>) -> Option<Self::State>;
    fn is_available(&self) -> bool;
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct AdapterInfo {
    pub device_luid: *mut u8,
    pub device_luid_size_in_bytes: u32,
    pub vk_physical_device: *mut c_void,
}

impl Default for AdapterInfo {
    fn default() -> Self {
        Self {
            device_luid: std::ptr::null_mut(),
            device_luid_size_in_bytes: 0,
            vk_physical_device: std::ptr::null_mut(),
        }
    }
}

#[allow(non_camel_case_types)]
type PFN_slInit = unsafe extern "system" fn(*const Preferences, u64) -> Result;
type PFN_slShutdown = unsafe extern "system" fn() -> Result;
type PFN_slIsFeatureSupported = unsafe extern "system" fn(Feature, *const AdapterInfo) -> Result;
type PFN_slIsFeatureLoaded = unsafe extern "system" fn(Feature, *mut Boolean) -> Result;
type PFN_slSetFeatureLoaded = unsafe extern "system" fn(Feature, Boolean) -> Result;
type PFN_slEvaluateFeature = unsafe extern "system" fn(
    Feature,
    *const FrameToken,
    *const *const c_void,
    u32,
    *mut c_void,
) -> Result;
type PFN_slAllocateResources =
    unsafe extern "system" fn(*mut c_void, Feature, ViewportHandle) -> Result;
type PFN_slFreeResources = unsafe extern "system" fn(Feature, ViewportHandle) -> Result;
type PFN_slSetTagForFrame = unsafe extern "system" fn(
    *const FrameToken,
    ViewportHandle,
    *const *const c_void,
    u32,
    *mut c_void,
) -> Result;
type PFN_slSetConstants =
    unsafe extern "system" fn(*const Constants, *const FrameToken, ViewportHandle) -> Result;
type PFN_slGetFeatureRequirements =
    unsafe extern "system" fn(Feature, *mut FeatureRequirements) -> Result;
type PFN_slGetFeatureVersion = unsafe extern "system" fn(Feature, *mut FeatureVersion) -> Result;
type PFN_slGetFeatureFunction =
    unsafe extern "system" fn(Feature, *const u8, *mut *mut c_void) -> Result;
type PFN_slGetNewFrameToken = unsafe extern "system" fn(*mut *mut FrameToken, *const u32) -> Result;
type PFN_slSetD3DDevice = unsafe extern "system" fn(*mut c_void) -> Result;

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Constants {
    pub jitter_x: f32,
    pub jitter_y: f32,
    pub sharpness: f32,
    pub auto_exposure: Boolean,
    pub exposure: f32,
    pub motion_vector_scale_x: f32,
    pub motion_vector_scale_y: f32,
    pub frame_time_delta: f32,
    pub frame_index: u32,
    pub dolly_wheel_data: u32,
    pub camera_pitch: f32,
    pub camera_yaw: f32,
    pub camera_pos_x: f32,
    pub camera_pos_y: f32,
    pub camera_pos_z: f32,
    pub camera_move_x: f32,
    pub camera_move_y: f32,
    pub camera_move_z: f32,
    pub reserved: [u32; 32],
}

impl Default for Constants {
    fn default() -> Self {
        Self {
            jitter_x: 0.0,
            jitter_y: 0.0,
            sharpness: 0.5,
            auto_exposure: Boolean::True,
            exposure: 1.0,
            motion_vector_scale_x: 1.0,
            motion_vector_scale_y: 1.0,
            frame_time_delta: 0.0,
            frame_index: 0,
            dolly_wheel_data: 0,
            camera_pitch: 0.0,
            camera_yaw: 0.0,
            camera_pos_x: 0.0,
            camera_pos_y: 0.0,
            camera_pos_z: 0.0,
            camera_move_x: 0.0,
            camera_move_y: 0.0,
            camera_move_z: 0.0,
            reserved: [0; 32],
        }
    }
}

pub struct StreamlineFFI {
    lib: Library,
}

impl StreamlineFFI {
    pub fn new(path: &str) -> std::result::Result<Self, libloading::Error> {
        unsafe { Library::new(path).map(|lib| Self { lib }) }
    }

    fn get_fn<T>(&self, name: &[u8]) -> std::result::Result<Symbol<'_, T>, libloading::Error> {
        unsafe { self.lib.get(name) }
    }

    pub fn sl_init(&self) -> std::result::Result<PFN_slInit, libloading::Error> {
        self.get_fn::<PFN_slInit>(b"slInit").map(|s| *s)
    }

    pub fn sl_shutdown(&self) -> std::result::Result<PFN_slShutdown, libloading::Error> {
        self.get_fn::<PFN_slShutdown>(b"slShutdown").map(|s| *s)
    }

    pub fn sl_is_feature_supported(
        &self,
    ) -> std::result::Result<PFN_slIsFeatureSupported, libloading::Error> {
        self.get_fn::<PFN_slIsFeatureSupported>(b"slIsFeatureSupported")
            .map(|s| *s)
    }

    pub fn sl_is_feature_loaded(
        &self,
    ) -> std::result::Result<PFN_slIsFeatureLoaded, libloading::Error> {
        self.get_fn::<PFN_slIsFeatureLoaded>(b"slIsFeatureLoaded")
            .map(|s| *s)
    }

    pub fn sl_set_feature_loaded(
        &self,
    ) -> std::result::Result<PFN_slSetFeatureLoaded, libloading::Error> {
        self.get_fn::<PFN_slSetFeatureLoaded>(b"slSetFeatureLoaded")
            .map(|s| *s)
    }

    pub fn sl_evaluate_feature(
        &self,
    ) -> std::result::Result<PFN_slEvaluateFeature, libloading::Error> {
        self.get_fn::<PFN_slEvaluateFeature>(b"slEvaluateFeature")
            .map(|s| *s)
    }

    pub fn sl_allocate_resources(
        &self,
    ) -> std::result::Result<PFN_slAllocateResources, libloading::Error> {
        self.get_fn::<PFN_slAllocateResources>(b"slAllocateResources")
            .map(|s| *s)
    }

    pub fn sl_free_resources(&self) -> std::result::Result<PFN_slFreeResources, libloading::Error> {
        self.get_fn::<PFN_slFreeResources>(b"slFreeResources")
            .map(|s| *s)
    }

    pub fn sl_set_tag_for_frame(
        &self,
    ) -> std::result::Result<PFN_slSetTagForFrame, libloading::Error> {
        self.get_fn::<PFN_slSetTagForFrame>(b"slSetTagForFrame")
            .map(|s| *s)
    }

    pub fn sl_set_constants(&self) -> std::result::Result<PFN_slSetConstants, libloading::Error> {
        self.get_fn::<PFN_slSetConstants>(b"slSetConstants")
            .map(|s| *s)
    }

    pub fn sl_get_feature_requirements(
        &self,
    ) -> std::result::Result<PFN_slGetFeatureRequirements, libloading::Error> {
        self.get_fn::<PFN_slGetFeatureRequirements>(b"slGetFeatureRequirements")
            .map(|s| *s)
    }

    pub fn sl_get_feature_version(
        &self,
    ) -> std::result::Result<PFN_slGetFeatureVersion, libloading::Error> {
        self.get_fn::<PFN_slGetFeatureVersion>(b"slGetFeatureVersion")
            .map(|s| *s)
    }

    pub fn sl_get_feature_function(
        &self,
    ) -> std::result::Result<PFN_slGetFeatureFunction, libloading::Error> {
        self.get_fn::<PFN_slGetFeatureFunction>(b"slGetFeatureFunction")
            .map(|s| *s)
    }

    pub fn sl_get_new_frame_token(
        &self,
    ) -> std::result::Result<PFN_slGetNewFrameToken, libloading::Error> {
        self.get_fn::<PFN_slGetNewFrameToken>(b"slGetNewFrameToken")
            .map(|s| *s)
    }

    pub fn sl_set_d3d_device(&self) -> std::result::Result<PFN_slSetD3DDevice, libloading::Error> {
        self.get_fn::<PFN_slSetD3DDevice>(b"slSetD3DDevice")
            .map(|s| *s)
    }
}
