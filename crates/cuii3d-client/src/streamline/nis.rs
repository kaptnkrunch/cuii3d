use crate::streamline::ffi::NISMode;
use crate::streamline::manager::StreamlineManager;

pub struct NisPass {
    mode: NISMode,
    sharpness: f32,
    enabled: bool,
}

impl NisPass {
    pub fn new(manager: &StreamlineManager, sharpness: f32, hdr: bool) -> Option<Self> {
        if !manager.features().nis {
            return None;
        }

        let mode = NISMode::Scaler;

        let options = StreamlineManager::create_nis_options(mode, sharpness, hdr);
        manager.set_nis_options(&options);

        Some(Self {
            mode,
            sharpness,
            enabled: true,
        })
    }

    pub fn set_sharpness(&mut self, sharpness: f32) {
        self.sharpness = sharpness.clamp(0.0, 1.0);
    }

    pub fn sharpness(&self) -> f32 {
        self.sharpness
    }

    pub fn mode(&self) -> NISMode {
        self.mode
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

pub struct NisConfig {
    pub sharpness: f32,
    pub hdr: bool,
}

impl Default for NisConfig {
    fn default() -> Self {
        Self {
            sharpness: 0.5,
            hdr: false,
        }
    }
}
