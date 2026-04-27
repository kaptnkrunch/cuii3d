#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FeatureTier {
    Tier1 = 1,
    Tier2 = 2,
    Tier3 = 3,
    Tier4 = 4,
    Tier5 = 5,
}

impl FeatureTier {
    pub fn index(&self) -> u32 {
        *self as u32
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => FeatureTier::Tier1,
            2 => FeatureTier::Tier2,
            3 => FeatureTier::Tier3,
            4 => FeatureTier::Tier4,
            5 => FeatureTier::Tier5,
            _ => FeatureTier::Tier3,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            FeatureTier::Tier1 => "Integrated",
            FeatureTier::Tier2 => "Entry",
            FeatureTier::Tier3 => "Target",
            FeatureTier::Tier4 => "High-end",
            FeatureTier::Tier5 => "Enthusiast",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareTier {
    Integrated,
    Entry,
    Target,
    HighEnd,
    Enthusiast,
}

impl HardwareTier {
    pub fn to_feature_tier(&self) -> FeatureTier {
        match self {
            HardwareTier::Integrated => FeatureTier::Tier1,
            HardwareTier::Entry => FeatureTier::Tier2,
            HardwareTier::Target => FeatureTier::Tier3,
            HardwareTier::HighEnd => FeatureTier::Tier4,
            HardwareTier::Enthusiast => FeatureTier::Tier5,
        }
    }
}

pub struct TierConfig {
    pub tier: FeatureTier,
    pub resolution_scale: f32,
    pub max_shadow_resolution: u32,
    pub shadow_cascades: u32,
    pub max_lights: u32,
    pub max_draw_calls: u32,
    pub enable_rt_reflections: bool,
    pub enable_rt_shadows: bool,
    pub enable_rt_dgi: bool,
    pub enable_bloom: bool,
    pub enable_ssao: bool,
    pub enable_msaa: bool,
    pub texture_compression: bool,
    pub use_baked_lighting: bool,
}

impl TierConfig {
    pub fn for_tier(tier: FeatureTier) -> Self {
        match tier {
            FeatureTier::Tier1 => Self {
                tier,
                resolution_scale: 0.5,
                max_shadow_resolution: 512,
                shadow_cascades: 1,
                max_lights: 4,
                max_draw_calls: 500,
                enable_rt_reflections: false,
                enable_rt_shadows: false,
                enable_rt_dgi: false,
                enable_bloom: false,
                enable_ssao: false,
                enable_msaa: false,
                texture_compression: true,
                use_baked_lighting: true,
            },
            FeatureTier::Tier2 => Self {
                tier,
                resolution_scale: 0.75,
                max_shadow_resolution: 1024,
                shadow_cascades: 1,
                max_lights: 8,
                max_draw_calls: 750,
                enable_rt_reflections: false,
                enable_rt_shadows: false,
                enable_rt_dgi: false,
                enable_bloom: true,
                enable_ssao: false,
                enable_msaa: false,
                texture_compression: true,
                use_baked_lighting: true,
            },
            FeatureTier::Tier3 => Self {
                tier,
                resolution_scale: 0.9,
                max_shadow_resolution: 2048,
                shadow_cascades: 3,
                max_lights: 16,
                max_draw_calls: 1000,
                enable_rt_reflections: true,
                enable_rt_shadows: true,
                enable_rt_dgi: false,
                enable_bloom: true,
                enable_ssao: true,
                enable_msaa: true,
                texture_compression: true,
                use_baked_lighting: false,
            },
            FeatureTier::Tier4 => Self {
                tier,
                resolution_scale: 1.0,
                max_shadow_resolution: 4096,
                shadow_cascades: 4,
                max_lights: 32,
                max_draw_calls: 1500,
                enable_rt_reflections: true,
                enable_rt_shadows: true,
                enable_rt_dgi: true,
                enable_bloom: true,
                enable_ssao: true,
                enable_msaa: true,
                texture_compression: true,
                use_baked_lighting: false,
            },
            FeatureTier::Tier5 => Self {
                tier,
                resolution_scale: 1.0,
                max_shadow_resolution: 4096,
                shadow_cascades: 4,
                max_lights: 64,
                max_draw_calls: 2000,
                enable_rt_reflections: true,
                enable_rt_shadows: true,
                enable_rt_dgi: true,
                enable_bloom: true,
                enable_ssao: true,
                enable_msaa: true,
                texture_compression: true,
                use_baked_lighting: false,
            },
        }
    }

    pub fn for_hardware(hardware: HardwareTier) -> Self {
        Self::for_tier(hardware.to_feature_tier())
    }

    pub fn auto_detect(device_info: &super::device::DeviceInfo, vram_gb: f64) -> Self {
        let is_integrated = device_info.is_integrated;

        let tier = if is_integrated {
            FeatureTier::Tier1
        } else if vram_gb < 4.0 {
            FeatureTier::Tier2
        } else if vram_gb < 8.0 {
            FeatureTier::Tier3
        } else if vram_gb < 12.0 {
            FeatureTier::Tier4
        } else {
            FeatureTier::Tier5
        };

        Self::for_tier(tier)
    }
}

// Rust guideline compliant 2026-02-21
