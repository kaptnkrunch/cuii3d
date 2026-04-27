//! Display Settings UI module
//! Provides resolution, VSYNC, present mode, HDR, VRR, and upscaling controls

use crate::config::ConfigManager;
use cuii3d_gateway::config::GameSettings;
use cuii3d_render::FsrQuality;
use imgui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpscalerType {
    None,
    FSR,
    DLSS,
    NIS,
}

impl UpscalerType {
    pub fn label(&self) -> &'static str {
        match self {
            UpscalerType::None => "Native (None)",
            UpscalerType::FSR => "AMD FSR",
            UpscalerType::DLSS => "NVIDIA DLSS",
            UpscalerType::NIS => "NVIDIA NIS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

impl Resolution {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn label(&self) -> String {
        format!("{}x{}", self.width, self.height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentModeOption {
    AutoVsync,
    Mailbox,
    Immediate,
    FifoRelaxed,
}

impl PresentModeOption {
    pub fn label(&self) -> &'static str {
        match self {
            PresentModeOption::AutoVsync => "VSYNC (FIFO)",
            PresentModeOption::Mailbox => "Mailbox",
            PresentModeOption::Immediate => "Immediate",
            PresentModeOption::FifoRelaxed => "VSYNC Relaxed",
        }
    }

    pub fn to_wgpu(&self) -> wgpu::PresentMode {
        match self {
            PresentModeOption::AutoVsync => wgpu::PresentMode::AutoVsync,
            PresentModeOption::Mailbox => wgpu::PresentMode::Mailbox,
            PresentModeOption::Immediate => wgpu::PresentMode::Immediate,
            PresentModeOption::FifoRelaxed => wgpu::PresentMode::FifoRelaxed,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VrrState {
    Disabled,
    Enabled,
    Automatic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HdrState {
    Off,
    On,
    Automatic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscalerQuality {
    UltraQuality,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}

impl UpscalerQuality {
    pub fn from_fsr(quality: FsrQuality) -> Self {
        match quality {
            FsrQuality::UltraQuality => UpscalerQuality::UltraQuality,
            FsrQuality::Quality => UpscalerQuality::Quality,
            FsrQuality::Balanced => UpscalerQuality::Balanced,
            FsrQuality::Performance => UpscalerQuality::Performance,
            FsrQuality::UltraPerformance => UpscalerQuality::UltraPerformance,
        }
    }

    pub fn to_fsr(&self) -> FsrQuality {
        match self {
            UpscalerQuality::UltraQuality => FsrQuality::UltraQuality,
            UpscalerQuality::Quality => FsrQuality::Quality,
            UpscalerQuality::Balanced => FsrQuality::Balanced,
            UpscalerQuality::Performance => FsrQuality::Performance,
            UpscalerQuality::UltraPerformance => FsrQuality::UltraPerformance,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            UpscalerQuality::UltraQuality => "Ultra Quality",
            UpscalerQuality::Quality => "Quality",
            UpscalerQuality::Balanced => "Balanced",
            UpscalerQuality::Performance => "Performance",
            UpscalerQuality::UltraPerformance => "Ultra Performance",
        }
    }

    pub fn scale(&self) -> f32 {
        self.to_fsr().scale().0
    }
}

#[derive(Debug, Clone)]
pub struct DisplaySettings {
    pub resolution: Resolution,
    pub fullscreen: bool,
    pub vsync: bool,
    pub present_mode: PresentModeOption,
    pub vrr: VrrState,
    pub hdr: HdrState,
    pub borderless: bool,
    pub custom_resolution: Option<Resolution>,
    pub available_resolutions: Vec<Resolution>,
    pub has_hdr_support: bool,
    pub has_vrr_support: bool,
    pub max_refresh_rate: u32,
    pub upscaler_type: UpscalerType,
    pub upscaler_quality: UpscalerQuality,
    pub upscaler_enabled: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            resolution: Resolution::new(1920, 1080),
            fullscreen: false,
            vsync: true,
            present_mode: PresentModeOption::AutoVsync,
            vrr: VrrState::Automatic,
            hdr: HdrState::Automatic,
            borderless: false,
            custom_resolution: None,
            available_resolutions: Vec::new(),
            has_hdr_support: false,
            has_vrr_support: false,
            max_refresh_rate: 60,
            upscaler_type: UpscalerType::None,
            upscaler_quality: UpscalerQuality::Quality,
            upscaler_enabled: false,
        }
    }
}

impl DisplaySettings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_available_modes(
        resolutions: Vec<Resolution>,
        max_refresh: u32,
        hdr_supported: bool,
        vrr_supported: bool,
    ) -> Self {
        Self {
            available_resolutions: resolutions,
            max_refresh_rate: max_refresh,
            has_hdr_support: hdr_supported,
            has_vrr_support: vrr_supported,
            ..Default::default()
        }
    }

    pub fn add_preset_resolutions(&mut self) {
        let presets = vec![
            Resolution::new(640, 480),
            Resolution::new(1280, 720),
            Resolution::new(1920, 1080),
            Resolution::new(2560, 1440),
            Resolution::new(3840, 2160),
        ];
        for res in presets {
            if !self.available_resolutions.contains(&res) {
                self.available_resolutions.push(res);
            }
        }
        self.available_resolutions.sort_by(|a, b| {
            let a_pixels = a.width * a.height;
            let b_pixels = b.width * b.height;
            b_pixels.cmp(&a_pixels)
        });
    }

    pub fn set_resolution(&mut self, width: u32, height: u32) {
        self.resolution = Resolution::new(width, height);
        self.custom_resolution = None;
    }

    pub fn set_custom_resolution(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.custom_resolution = Some(Resolution::new(width, height));
             if let Some(res) = self.custom_resolution {
                 self.resolution = res;
             }
        }
    }

    pub fn get_current_resolution(&self) -> Resolution {
        self.resolution
    }

    pub fn set_present_mode(&mut self, mode: PresentModeOption) {
        self.present_mode = mode;
        self.vsync = matches!(
            mode,
            PresentModeOption::AutoVsync | PresentModeOption::FifoRelaxed
        );
    }

    pub fn needs_reconfigure(&self, other: &DisplaySettings) -> bool {
        self.resolution != other.resolution
            || self.present_mode != other.present_mode
            || self.fullscreen != other.fullscreen
            || self.borderless != other.borderless
            || self.hdr != other.hdr
            || self.vrr != other.vrr
            || self.upscaler_type != other.upscaler_type
            || self.upscaler_quality != other.upscaler_quality
            || self.upscaler_enabled != other.upscaler_enabled
    }

    pub fn set_upscaler(
        &mut self,
        upscaler: UpscalerType,
        quality: UpscalerQuality,
        enabled: bool,
    ) {
        self.upscaler_type = upscaler;
        self.upscaler_quality = quality;
        self.upscaler_enabled = enabled;
    }

    pub fn get_render_resolution(&self) -> (u32, u32) {
        if !self.upscaler_enabled {
            return (self.resolution.width, self.resolution.height);
        }

        let scale = self.upscaler_quality.scale();
        let render_width = (self.resolution.width as f32 / scale).ceil() as u32;
        let render_height = (self.resolution.height as f32 / scale).ceil() as u32;
        (render_width.max(1), render_height.max(1))
    }
}

pub struct DisplaySettingsWindow {
    settings: DisplaySettings,
    custom_width: u32,
    custom_height: u32,
    show: bool,
    needs_apply: bool,
    config_manager: ConfigManager,
    combustion_enabled: bool,
    reaction_rate: f32,
    heat_release: f32,
    ambient_temp: f32,
    stoichiometric_ratio: f32,
    deform_budget_ms: f32,
    max_deform_primitives: u32,
    world_seed: u64,
    biome_lod_enabled: bool,
    octave_multiplier: f32,
    nerd_model_path: String,
    nerd_enabled: bool,
}

impl DisplaySettingsWindow {
    pub fn new() -> Self {
        let config_manager = ConfigManager::new("../../config/game.ini");
        let game_settings = config_manager.load();

        let mut settings = DisplaySettings::new();
        settings.resolution = Resolution::new(
            game_settings
                .resolution
                .split('x')
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1920),
            game_settings
                .resolution
                .split('x')
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1080),
        );
        settings.fullscreen = game_settings.fullscreen;
        settings.add_preset_resolutions();

        Self {
            settings,
            custom_width: 1920,
            custom_height: 1080,
            show: false,
            needs_apply: false,
            config_manager,
            combustion_enabled: game_settings.combustion_enabled,
            reaction_rate: game_settings.reaction_rate,
            heat_release: game_settings.heat_release,
            ambient_temp: game_settings.ambient_temp,
            stoichiometric_ratio: game_settings.stoichiometric_ratio,
            deform_budget_ms: game_settings.deform_budget_ms,
            max_deform_primitives: game_settings.max_deform_primitives,
            world_seed: game_settings.world_seed,
            biome_lod_enabled: game_settings.biome_lod_enabled,
            octave_multiplier: game_settings.octave_multiplier,
            nerd_model_path: game_settings.nerd_model_path,
            nerd_enabled: game_settings.nerd_enabled,
        }
    }

    pub fn with_settings(settings: DisplaySettings) -> Self {
        let config_manager = ConfigManager::new("../../config/game.ini");
        let game_settings = config_manager.load();
        Self {
            settings,
            custom_width: 1920,
            custom_height: 1080,
            show: false,
            needs_apply: false,
            config_manager,
            combustion_enabled: game_settings.combustion_enabled,
            reaction_rate: game_settings.reaction_rate,
            heat_release: game_settings.heat_release,
            ambient_temp: game_settings.ambient_temp,
            stoichiometric_ratio: game_settings.stoichiometric_ratio,
            deform_budget_ms: game_settings.deform_budget_ms,
            max_deform_primitives: game_settings.max_deform_primitives,
            world_seed: game_settings.world_seed,
            biome_lod_enabled: game_settings.biome_lod_enabled,
            octave_multiplier: game_settings.octave_multiplier,
            nerd_model_path: game_settings.nerd_model_path,
            nerd_enabled: game_settings.nerd_enabled,
        }
    }

    pub fn toggle(&mut self) {
        self.show = !self.show;
    }

    pub fn is_open(&self) -> bool {
        self.show
    }

    pub fn settings(&self) -> &DisplaySettings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut DisplaySettings {
        &mut self.settings
    }

    pub fn has_pending_changes(&self) -> bool {
        self.needs_apply
    }

    pub fn mark_applied(&mut self) {
        self.needs_apply = false;
    }

    pub fn render(&mut self, ui: &Ui) {
        if !self.show {
            return;
        }

        let mut open = self.show;
        ui.window("Display Settings")
            .size([400.0, 480.0], imgui::Condition::FirstUseEver)
            .position([50.0, 50.0], imgui::Condition::FirstUseEver)
            .opened(&mut open)
            .build(|| {
                self.render_content(ui);
            });
        self.show = open;
    }

    fn render_content(&mut self, ui: &Ui) {
        ui.text_wrapped("Display and graphics settings");
        ui.separator();

        // Resolution
        ui.text("Resolution");
        let resolutions: Vec<_> = self.settings.available_resolutions.clone();
        for res in resolutions {
            let label = res.label();
            let current_label = self.settings.resolution.label();
            let is_selected = current_label == label;
            if is_selected {
                let _tok = ui.push_style_color(imgui::StyleColor::Button, [0.3, 0.5, 0.9, 1.0]);
                if ui.button(&label) {
                    self.settings.set_resolution(res.width, res.height);
                    self.needs_apply = true;
                }
            } else if ui.button(&label) {
                self.settings.set_resolution(res.width, res.height);
                self.needs_apply = true;
            }
            ui.same_line();
        }

        ui.separator();
        ui.text("Custom:");
        ui.set_next_item_width(80.0);
        ui.input_scalar("W", &mut self.custom_width).build();
        ui.same_line();
        ui.text("x");
        ui.same_line();
        ui.set_next_item_width(80.0);
        ui.input_scalar("H", &mut self.custom_height).build();
        ui.same_line();
        if ui.button("Set") {
            self.settings
                .set_custom_resolution(self.custom_width, self.custom_height);
            self.needs_apply = true;
        }

        let current = self.settings.get_current_resolution();
        ui.text(&format!(
            "Current: {}x{} @ {}Hz",
            current.width, current.height, self.settings.max_refresh_rate
        ));
        ui.separator();

        // Display Mode
        ui.text("Display Mode");
        ui.separator();
        ui.checkbox("Fullscreen", &mut self.settings.fullscreen);
        ui.checkbox("Borderless", &mut self.settings.borderless);
        self.needs_apply = true;
        ui.separator();

        // VSYNC
        ui.text("Present Mode");
        ui.separator();

        let mut vsync_mode = match self.settings.present_mode {
            PresentModeOption::AutoVsync => 0,
            PresentModeOption::Mailbox => 1,
            PresentModeOption::Immediate => 2,
            PresentModeOption::FifoRelaxed => 3,
        };

        for (i, label) in ["FIFO", "Mailbox", "Immed", "Relax"].iter().enumerate() {
            if vsync_mode == i as u32 {
                let _tok = ui.push_style_color(imgui::StyleColor::Button, [0.3, 0.5, 0.8, 1.0]);
                if ui.button(label) {
                    vsync_mode = i as u32;
                    match i {
                        0 => self.settings.set_present_mode(PresentModeOption::AutoVsync),
                        1 => self.settings.set_present_mode(PresentModeOption::Mailbox),
                        2 => self.settings.set_present_mode(PresentModeOption::Immediate),
                        3 => self
                            .settings
                            .set_present_mode(PresentModeOption::FifoRelaxed),
                        _ => {}
                    }
                    self.needs_apply = true;
                }
            } else if ui.button(label) {
                vsync_mode = i as u32;
                match i {
                    0 => self.settings.set_present_mode(PresentModeOption::AutoVsync),
                    1 => self.settings.set_present_mode(PresentModeOption::Mailbox),
                    2 => self.settings.set_present_mode(PresentModeOption::Immediate),
                    3 => self
                        .settings
                        .set_present_mode(PresentModeOption::FifoRelaxed),
                    _ => {}
                }
                self.needs_apply = true;
            }
            ui.same_line();
        }

        ui.separator();

        if !self.settings.vsync {
            ui.text_colored([1.0, 0.6, 0.0, 1.0], "Warning: Tearing may occur");
        }
        ui.separator();

        // VRR
        ui.text("Variable Refresh Rate");
        ui.separator();
        if self.settings.has_vrr_support {
            let mut vrr_mode = match self.settings.vrr {
                VrrState::Disabled => 0,
                VrrState::Enabled => 1,
                VrrState::Automatic => 2,
            };

            for (i, label) in ["Off", "On", "Auto"].iter().enumerate() {
                if vrr_mode == i as u32 {
                    let _tok = ui.push_style_color(imgui::StyleColor::Button, [0.3, 0.5, 0.8, 1.0]);
                    if ui.button(label) {
                        vrr_mode = i as u32;
                        match i {
                            0 => self.settings.vrr = VrrState::Disabled,
                            1 => self.settings.vrr = VrrState::Enabled,
                            2 => self.settings.vrr = VrrState::Automatic,
                            _ => {}
                        }
                        self.needs_apply = true;
                    }
                } else if ui.button(label) {
                    vrr_mode = i as u32;
                    match i {
                        0 => self.settings.vrr = VrrState::Disabled,
                        1 => self.settings.vrr = VrrState::Enabled,
                        2 => self.settings.vrr = VrrState::Automatic,
                        _ => {}
                    }
                    self.needs_apply = true;
                }
                ui.same_line();
            }
        } else {
            ui.text_colored([0.6, 0.6, 0.6, 1.0], "VRR not supported");
        }
        ui.separator();

        // HDR
        ui.text("HDR (High Dynamic Range)");
        ui.separator();
        if self.settings.has_hdr_support {
            let mut hdr_mode = match self.settings.hdr {
                HdrState::Off => 0,
                HdrState::On => 1,
                HdrState::Automatic => 2,
            };

            for (i, label) in ["Off", "On", "Auto"].iter().enumerate() {
                if hdr_mode == i as u32 {
                    let _tok = ui.push_style_color(imgui::StyleColor::Button, [0.3, 0.5, 0.8, 1.0]);
                    if ui.button(label) {
                        hdr_mode = i as u32;
                        match i {
                            0 => self.settings.hdr = HdrState::Off,
                            1 => self.settings.hdr = HdrState::On,
                            2 => self.settings.hdr = HdrState::Automatic,
                            _ => {}
                        }
                        self.needs_apply = true;
                    }
                } else if ui.button(label) {
                    hdr_mode = i as u32;
                    match i {
                        0 => self.settings.hdr = HdrState::Off,
                        1 => self.settings.hdr = HdrState::On,
                        2 => self.settings.hdr = HdrState::Automatic,
                        _ => {}
                    }
                    self.needs_apply = true;
                }
                ui.same_line();
            }
        } else {
            ui.text_colored([0.6, 0.6, 0.6, 1.0], "HDR not supported");
        }
        ui.separator();

        // Upscaling (FSR/DLSS/NIS)
        ui.text("Upscaling");
        ui.separator();

        let upscaler_labels = ["Off", "FSR", "DLSS", "NIS"];
        let mut upscaler_idx = match self.settings.upscaler_type {
            UpscalerType::None => 0,
            UpscalerType::FSR => 1,
            UpscalerType::DLSS => 2,
            UpscalerType::NIS => 3,
        };

        for (i, label) in upscaler_labels.iter().enumerate() {
            if upscaler_idx == i as u32 {
                let _tok = ui.push_style_color(imgui::StyleColor::Button, [0.3, 0.5, 0.8, 1.0]);
                if ui.button(label) {
                    upscaler_idx = i as u32;
                    self.settings.upscaler_enabled = i > 0;
                    self.settings.upscaler_type = match i {
                        0 => UpscalerType::None,
                        1 => UpscalerType::FSR,
                        2 => UpscalerType::DLSS,
                        3 => UpscalerType::NIS,
                        _ => UpscalerType::None,
                    };
                    self.needs_apply = true;
                }
            } else if ui.button(label) {
                upscaler_idx = i as u32;
                self.settings.upscaler_enabled = i > 0;
                self.settings.upscaler_type = match i {
                    0 => UpscalerType::None,
                    1 => UpscalerType::FSR,
                    2 => UpscalerType::DLSS,
                    3 => UpscalerType::NIS,
                    _ => UpscalerType::None,
                };
                self.needs_apply = true;
            }
            ui.same_line();
        }
        ui.separator();

        // Upscaling Quality (only show when upscaler is enabled)
        if self.settings.upscaler_enabled
            && matches!(self.settings.upscaler_type, UpscalerType::FSR)
        {
            ui.text("FSR Quality");
            ui.separator();

            let quality_labels = ["Ultra Q", "Quality", "Balanced", "Perf", "Ultra P"];
            let mut quality_idx = match self.settings.upscaler_quality {
                UpscalerQuality::UltraQuality => 0,
                UpscalerQuality::Quality => 1,
                UpscalerQuality::Balanced => 2,
                UpscalerQuality::Performance => 3,
                UpscalerQuality::UltraPerformance => 4,
            };

            for (i, label) in quality_labels.iter().enumerate() {
                if quality_idx == i as u32 {
                    let _tok = ui.push_style_color(imgui::StyleColor::Button, [0.3, 0.5, 0.8, 1.0]);
                    if ui.button(label) {
                        quality_idx = i as u32;
                        self.settings.upscaler_quality = match i {
                            0 => UpscalerQuality::UltraQuality,
                            1 => UpscalerQuality::Quality,
                            2 => UpscalerQuality::Balanced,
                            3 => UpscalerQuality::Performance,
                            4 => UpscalerQuality::UltraPerformance,
                            _ => UpscalerQuality::Balanced,
                        };
                        self.needs_apply = true;
                    }
                } else if ui.button(label) {
                    quality_idx = i as u32;
                    self.settings.upscaler_quality = match i {
                        0 => UpscalerQuality::UltraQuality,
                        1 => UpscalerQuality::Quality,
                        2 => UpscalerQuality::Balanced,
                        3 => UpscalerQuality::Performance,
                        4 => UpscalerQuality::UltraPerformance,
                        _ => UpscalerQuality::Balanced,
                    };
                    self.needs_apply = true;
                }
                ui.same_line();
            }

            let scale = self.settings.upscaler_quality.scale();
            let (rw, rh) = self.settings.get_render_resolution();
            ui.text(&format!("Render: {}x{} ({}x scale)", rw, rh, scale));
            ui.separator();
        }

        ui.separator();
        ui.text("Simulation & World");
        ui.separator();

        // Combustion
        ui.checkbox("Enable Combustion", &mut self.combustion_enabled);
        if self.combustion_enabled {
            ui.set_next_item_width(150.0);
            ui.slider("Reaction Rate", 0.0, 1.0, &mut self.reaction_rate);
            ui.set_next_item_width(150.0);
            ui.slider("Heat Release", 0.0, 5000.0, &mut self.heat_release);
            ui.set_next_item_width(150.0);
            ui.slider("Ambient Temp", 0.0, 1000.0, &mut self.ambient_temp);
            ui.set_next_item_width(150.0);
            ui.slider("Stoich Ratio", 0.0, 2.0, &mut self.stoichiometric_ratio);
        }
        if ui.is_item_deactivated_after_edit() {
            self.needs_apply = true;
        }

        ui.separator();
        // Deformable Terrain
        ui.text("Deformable Terrain");
        ui.set_next_item_width(150.0);
        ui.slider("Budget (ms)", 0.1, 10.0, &mut self.deform_budget_ms);
        ui.set_next_item_width(150.0);
        ui.slider("Max Primitives", 1, 128, &mut self.max_deform_primitives);
        if ui.is_item_deactivated_after_edit() {
            self.needs_apply = true;
        }

        ui.separator();
        // Biome Gen
        ui.text("Biome Generation");
        ui.checkbox("Biome LOD", &mut self.biome_lod_enabled);
        ui.set_next_item_width(150.0);
        ui.slider("Octave Mult", 0.1, 4.0, &mut self.octave_multiplier);
        ui.set_next_item_width(150.0);
        ui.input_scalar("World Seed", &mut self.world_seed).build();
        if ui.is_item_deactivated_after_edit() {
            self.needs_apply = true;
        }

        ui.separator();
        // NeRD Solver
        ui.text("NeRD Solver");
        ui.checkbox("Enable NeRD", &mut self.nerd_enabled);
        ui.set_next_item_width(300.0);
        ui.input_text("Model Path", &mut self.nerd_model_path)
            .build();
        if ui.is_item_deactivated_after_edit() {
            self.needs_apply = true;
        }

        ui.separator();

        // Apply
        if self.needs_apply {
            let _btn = ui.push_style_color(imgui::StyleColor::Button, [0.2, 0.7, 0.3, 1.0]);
            if ui.button("Apply Changes") {
                let game_settings = GameSettings {
                    resolution: self.settings.resolution.label(),
                    fullscreen: self.settings.fullscreen,
                    combustion_enabled: self.combustion_enabled,
                    reaction_rate: self.reaction_rate,
                    heat_release: self.heat_release,
                    ambient_temp: self.ambient_temp,
                    stoichiometric_ratio: self.stoichiometric_ratio,
                    deform_budget_ms: self.deform_budget_ms,
                    max_deform_primitives: self.max_deform_primitives,
                    world_seed: self.world_seed,
                    biome_lod_enabled: self.biome_lod_enabled,
                    octave_multiplier: self.octave_multiplier,
                    nerd_model_path: self.nerd_model_path.clone(),
                    nerd_enabled: self.nerd_enabled,
                    ..Default::default()
                };
                let _ = self.config_manager.save(&game_settings);
                self.mark_applied();
            }
        } else {
            ui.text_colored([0.5, 0.5, 0.5, 1.0], "No pending changes");
        }
    }

    pub fn close(&mut self) {
        self.show = false;
    }
}

impl Default for DisplaySettingsWindow {
    fn default() -> Self {
        Self::new()
    }
}
