use crate::streamline::ffi::ReflexMode;
use crate::streamline::manager::StreamlineManager;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReflexLatencyMode {
    Disabled,
    Enabled,
    EnabledWithBoost,
}

impl ReflexLatencyMode {
    pub fn to_reflex_mode(&self) -> ReflexMode {
        match self {
            ReflexLatencyMode::Disabled => ReflexMode::Off,
            ReflexLatencyMode::Enabled => ReflexMode::LowLatency,
            ReflexLatencyMode::EnabledWithBoost => ReflexMode::LowLatencyWithBoost,
        }
    }
}

pub struct ReflexPass {
    mode: ReflexLatencyMode,
    frame_limit_us: u32,
}

impl ReflexPass {
    pub fn new(
        manager: &StreamlineManager,
        mode: ReflexLatencyMode,
        frame_limit_us: u32,
    ) -> Option<Self> {
        if !manager.features().reflex {
            return None;
        }

        let options =
            StreamlineManager::create_reflex_options(mode.to_reflex_mode(), frame_limit_us);
        manager.set_reflex_options(&options);

        Some(Self {
            mode,
            frame_limit_us,
        })
    }

    pub fn set_mode(&mut self, manager: &StreamlineManager, mode: ReflexLatencyMode) {
        self.mode = mode;
        let options =
            StreamlineManager::create_reflex_options(mode.to_reflex_mode(), self.frame_limit_us);
        manager.set_reflex_options(&options);
    }

    pub fn mode(&self) -> ReflexLatencyMode {
        self.mode
    }

    pub fn set_frame_limit(&mut self, manager: &StreamlineManager, frame_limit_us: u32) {
        self.frame_limit_us = frame_limit_us;
        let options =
            StreamlineManager::create_reflex_options(self.mode.to_reflex_mode(), frame_limit_us);
        manager.set_reflex_options(&options);
    }

    pub fn frame_limit_us(&self) -> u32 {
        self.frame_limit_us
    }

    pub fn get_state(
        &self,
        manager: &StreamlineManager,
    ) -> Option<crate::streamline::ffi::ReflexState> {
        manager.get_reflex_state()
    }

    pub fn sleep(&self, manager: &StreamlineManager) -> i32 {
        manager.reflex_sleep()
    }
}

pub struct ReflexConfig {
    pub mode: ReflexLatencyMode,
    pub frame_limit_us: u32,
}

impl Default for ReflexConfig {
    fn default() -> Self {
        Self {
            mode: ReflexLatencyMode::Disabled,
            frame_limit_us: 0,
        }
    }
}
