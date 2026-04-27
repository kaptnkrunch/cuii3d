//!
//! Post-processing effects module
//!
//! Provides HDR rendering, bloom, and FXAA anti-aliasing.
//!
//! ## Render Pipeline
//!
//! 1. **Geometry Pass** - Render scene to HDR texture (RGBA16Float)
//! 2. **Brightness Extraction** - Extract pixels above threshold to bloom buffer
//! 3. **Blur Pass** - Gaussian blur (horizontal + vertical) using mipmaps
//! 4. **Composite** - Combine scene + bloom with tonemapping
//! 5. **FXAA** - Edge detection and smoothing for final output
//!

pub mod bloom;
pub mod chromatic_aberration;
pub mod color_grading;
pub mod composite;
pub mod depth_of_field;
pub mod fxaa;
pub mod hdr;
pub mod lens_flare;
pub mod motion_blur;
pub mod post_stack;
pub mod tonemap;
pub mod vignette;
pub mod glint;
pub mod utils;

pub use bloom::{create_bind_group_layout, BloomRenderer, BLOOM_THRESHOLD};
pub use chromatic_aberration::ChromaticAberration;
pub use color_grading::{ColorGrade, Lut3D};
pub use composite::{CompositeConfig, CompositeRenderer, CompositeUniforms};
pub use depth_of_field::{DOFConfig, DepthOfField};
pub use fxaa::{
    create_bind_group_layout as create_fxaa_bind_group_layout, FxaaProcessor, FxaaQuality,
};
pub use hdr::HdrFrameBuffer;
pub use lens_flare::{FlareElement, LensFlare, LensFlareConfig};
pub use motion_blur::{
    CameraMotionBlur, MotionBlurConfig, MotionBlurPipeline, ObjectMotionBlur, ObjectVelocity,
    TemporalMotionBlur,
};
pub use post_stack::PostStack;
pub use tonemap::{
    create_bind_group_layout as create_tonemap_bind_group_layout, Tonemapper, TONEMAP_SHADER,
};
pub use crate::types::TonemapCurve;
pub use vignette::{
    create_bind_group_layout as create_vignette_bind_group_layout, VignetteRenderer,
    VignetteUniforms, VIGNETTE_INTENSITY, VIGNETTE_RADIUS, VIGNETTE_SMOOTHNESS,
};
pub use glint::GlintRenderer;

#[derive(Debug, Clone, Copy)]
pub struct PostProcessTuningConfig {
    pub bloom_threshold: f32,
    pub bloom_intensity: f32,
    pub exposure: f32,
    pub tonemap_curve: TonemapCurve,
    pub vignette_radius: f32,
    pub vignette_smoothness: f32,
    pub vignette_intensity: f32,
    pub glint_intensity: f32,
    pub glint_scale: f32,
}

impl Default for PostProcessTuningConfig {
    fn default() -> Self {
        Self {
            bloom_threshold: 1.0,
            bloom_intensity: 1.0,
            exposure: 1.0,
            tonemap_curve: TonemapCurve::Aces,
            vignette_radius: 0.5,
            vignette_smoothness: 0.1,
            vignette_intensity: 0.5,
            glint_intensity: 0.2,
            glint_scale: 100.0,
        }
    }
}

impl PostProcessTuningConfig {
    pub fn indoor_preset() -> Self {
        Self {
            bloom_threshold: 0.8,
            bloom_intensity: 1.2,
            exposure: 1.2,
            tonemap_curve: TonemapCurve::Aces,
            vignette_radius: 0.4,
            vignette_smoothness: 0.2,
            vignette_intensity: 0.3,
            glint_intensity: 0.1,
            glint_scale: 100.0,
        }
    }

    pub fn outdoor_preset() -> Self {
        Self {
            bloom_threshold: 1.2,
            bloom_intensity: 0.8,
            exposure: 0.9,
            tonemap_curve: TonemapCurve::Filmic,
            vignette_radius: 0.6,
            vignette_smoothness: 0.1,
            vignette_intensity: 0.6,
            glint_intensity: 0.3,
            glint_scale: 120.0,
        }
    }

    pub fn high_contrast_preset() -> Self {
        Self {
            bloom_threshold: 0.5,
            bloom_intensity: 2.0,
            exposure: 1.5,
            tonemap_curve: TonemapCurve::Reinhard,
            vignette_radius: 0.3,
            vignette_smoothness: 0.05,
            vignette_intensity: 0.8,
            glint_intensity: 0.5,
            glint_scale: 150.0,
        }
    }
}

// Shader sources
pub const BLOOM_EXTRACT_SHADER: &str = include_str!("bloom_extract.wgsl");
pub const BLOOM_BLUR_SHADER: &str = include_str!("bloom_blur.wgsl");
pub const COMPOSITE_SHADER: &str = include_str!("composite.wgsl");
pub const FXAA_SHADER: &str = include_str!("fxaa.wgsl");
pub const VIGNETTE_SHADER: &str = include_str!("vignette.wgsl");
