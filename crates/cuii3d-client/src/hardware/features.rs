use wgpu::Features;

#[derive(Debug, Clone, Default)]
pub struct GpuFeatures {
    pub features: Features,
    pub supports_raytracing: bool,
    pub supports_compute: bool,
}

impl GpuFeatures {
    pub fn from_adapter(_adapter: &wgpu::Adapter) -> Self {
        Self {
            features: Features::empty(),
            supports_raytracing: false,
            supports_compute: true,
        }
    }

    pub fn supports_ray_tracing(&self) -> bool {
        self.supports_raytracing
    }

    pub fn supports_compute_shader(&self) -> bool {
        self.supports_compute
    }

    pub fn supports_depth32float(&self) -> bool {
        self.features.contains(Features::DEPTH32FLOAT_STENCIL8)
    }
}

#[derive(Debug, Clone, Default)]
pub struct GpuLimits {
    pub max_texture_dimension_2d: u32,
    pub max_bind_groups: u32,
    pub max_uniform_buffer_binding_size: u32,
    pub max_storage_buffer_binding_size: u32,
}

impl GpuLimits {
    pub fn from_limits(limits: &wgpu::Limits) -> Self {
        Self {
            max_texture_dimension_2d: limits.max_texture_dimension_2d,
            max_bind_groups: limits.max_bind_groups,
            max_uniform_buffer_binding_size: limits.max_uniform_buffer_binding_size,
            max_storage_buffer_binding_size: limits.max_storage_buffer_binding_size as u32,
        }
    }

    pub fn vram_gb(&self) -> f64 {
        self.max_storage_buffer_binding_size as f64 / (1024.0 * 1024.0 * 1024.0)
    }
}

// Rust guideline compliant 2026-02-21
