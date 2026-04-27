//! Fog System — Distance and height-based fog effects.

use glam::Vec3;

pub struct FogSystem {
    enabled: bool,
    fog_type: FogType,
    density: f32,
    height_falloff: f32,
    base_height: f32,
    color: Vec3,
    sky_color: Vec3,
    max_distance: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum FogType {
    Exponential,
    ExponentialSquared,
    Linear,
    Height,
    Volumetric,
}

impl FogSystem {
    pub fn new() -> Self {
        Self {
            enabled: true,
            fog_type: FogType::Exponential,
            density: 0.01,
            height_falloff: 0.1,
            base_height: 0.0,
            color: Vec3::new(0.7, 0.75, 0.8),
            sky_color: Vec3::new(0.6, 0.7, 0.9),
            max_distance: 1000.0,
        }
    }

    pub fn with_density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }

    pub fn with_color(mut self, color: Vec3) -> Self {
        self.color = color;
        self
    }

    pub fn with_height_falloff(mut self, falloff: f32) -> Self {
        self.height_falloff = falloff;
        self
    }

    pub fn with_base_height(mut self, height: f32) -> Self {
        self.base_height = height;
        self
    }

    pub fn with_type(mut self, fog_type: FogType) -> Self {
        self.fog_type = fog_type;
        self
    }

    pub fn with_max_distance(mut self, distance: f32) -> Self {
        self.max_distance = distance;
        self
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn calculate_fog_factor(&self, distance: f32, camera_height: f32) -> f32 {
        if !self.enabled {
            return 0.0;
        }

        let height_factor = if camera_height > self.base_height {
            let height_diff = camera_height - self.base_height;
            (-self.height_falloff * height_diff).exp()
        } else {
            1.0
        };

        let adjusted_distance = distance * height_factor;

        match self.fog_type {
            FogType::Exponential => 1.0 - (-adjusted_distance * self.density).exp(),
            FogType::ExponentialSquared => {
                let exp = -adjusted_distance * adjusted_distance * self.density * self.density;
                1.0 - exp.exp()
            }
            FogType::Linear => {
                let start = self.max_distance * 0.5;
                let end = self.max_distance;
                ((adjusted_distance - start) / (end - start)).clamp(0.0, 1.0)
            }
            FogType::Height => {
                let exp = (-adjusted_distance * self.density).exp();
                let height_exp = (-camera_height * self.height_falloff).exp();
                1.0 - exp * height_exp
            }
            FogType::Volumetric => 1.0 - (-adjusted_distance * self.density * 0.5).exp(),
        }
    }

    pub fn get_fog_color(
        &self,
        ray_direction: Vec3,
        sun_direction: Vec3,
        sun_intensity: f32,
    ) -> Vec3 {
        let sun_alignment = ray_direction.dot(sun_direction).clamp(-1.0, 1.0);

        let mie_scattering = (1.0 - sun_alignment.powi(2)) * 0.5;

        let sun_color = Vec3::new(1.0, 0.9, 0.7) * sun_intensity;
        let sun_contribution = sun_color * mie_scattering * 0.3;

        self.color + sun_contribution
    }

    pub fn blend_with_sky(&self, fog_factor: f32, sky_y: f32) -> Vec3 {
        let sky_influence = (sky_y.clamp(0.0, 1.0)) * 0.3;
        self.color * (1.0 - sky_influence) + self.sky_color * sky_influence * fog_factor
    }

    pub fn get_density_at(&self, position: Vec3) -> f32 {
        if !self.enabled {
            return 0.0;
        }

        if position.y > self.base_height {
            let height_factor = (-self.height_falloff * (position.y - self.base_height)).exp();
            self.density * height_factor
        } else {
            self.density
        }
    }
}

impl Default for FogSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl FogType {
    pub fn wgsl_code(&self) -> &'static str {
        match self {
            FogType::Exponential => {
                r#"
fn apply_fog(color: vec3<f32>, distance: f32, fog_density: f32, fog_color: vec3<f32>) -> vec3<f32> {
    let fog_factor = 1.0 - exp(-distance * fog_density);
    return mix(color, fog_color, fog_factor);
}
"#
            }
            FogType::ExponentialSquared => {
                r#"
fn apply_fog(color: vec3<f32>, distance: f32, fog_density: f32, fog_color: vec3<f32>) -> vec3<f32> {
    let fog_factor = 1.0 - exp(-distance * distance * fog_density * fog_density);
    return mix(color, fog_color, fog_factor);
}
"#
            }
            FogType::Linear => {
                r#"
fn apply_fog(color: vec3<f32>, distance: f32, fog_start: f32, fog_end: f32, fog_color: vec3<f32>) -> vec3<f32> {
    let fog_factor = clamp((distance - fog_start) / (fog_end - fog_start), 0.0, 1.0);
    return mix(color, fog_color, fog_factor);
}
"#
            }
            FogType::Height => {
                r#"
fn apply_height_fog(color: vec3<f32>, position: vec3<f32>, camera_pos: vec3<f32>, 
                   fog_density: f32, base_height: f32, height_falloff: f32, fog_color: vec3<f32>) -> vec3<f32> {
    let distance = length(position - camera_pos);
    let height_diff = max(0.0, position.y - base_height);
    let height_factor = exp(-height_diff * height_falloff);
    let fog_factor = 1.0 - exp(-distance * fog_density * height_factor);
    return mix(color, fog_color, fog_factor);
}
"#
            }
            FogType::Volumetric => {
                r#"
fn apply_volumetric_fog(color: vec3<f32>, transmittance: f32, fog_density: f32, fog_color: vec3<f32>) -> vec3<f32> {
    let fog_factor = 1.0 - transmittance;
    return color * transmittance + fog_color * fog_factor;
}
"#
            }
        }
    }
}
