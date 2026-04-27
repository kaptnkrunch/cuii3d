//! Mathematics for rendering bindings.

use crate::basic;
use glam::Vec3;

/// Compute volumetric fog density
pub fn fog_density(x: f32, y: f32, z: f32, base_density: f32) -> f32 {
    let height_factor = (1.0 - y / 100.0).clamp(0.0, 1.0);
    let dist_from_center = (x * x + z * z).sqrt() / 500.0;
    let noise_factor = (
        (x * 0.01).sin() * 0.5 + (z * 0.013).cos() * 0.5 + 1.0
    ) * 0.5;
    (base_density * height_factor * (1.0 + noise_factor * 0.2) * dist_from_center.clamp(0.5, 2.0)).max(0.0)
}

/// Compute god ray intensity
pub fn god_ray_intensity(x: f32, y: f32, z: f32, alignment: f32) -> f32 {
    let ray_intensity = alignment.powf(4.0) * 0.5;
    let decay = 1.0 - (x * x + z * z).sqrt() / 1000.0;
    (ray_intensity * decay).max(0.0)
}

/// Compute scattering and absorption
pub fn compute_scattering(density: f32, ray_length: f32, phase: f32) -> (f32, f32) {
    let scatter = density * ray_length * phase;
    let scattered = scatter.clamp(0.0, 1.0);
    let transmitted = 1.0 - scattered;
    let absorption = scatter * 0.1;
    (transmitted, absorption)
}

/// Compute fluid density (wave-based)
pub fn fluid_density(x: f32, z: f32, time: f32) -> f32 {
    let wave1 = (x * 0.1 + time).sin() * 0.5 + 0.5;
    let wave2 = (z * 0.08 + time * 1.3).cos() * 0.5 + 0.5;
    (wave1 + wave2) * 0.5
}

/// Compute fluid velocity
pub fn fluid_velocity(x: f32, y: f32, z: f32, time: f32) -> (f32, f32, f32) {
    let vx = (x * 0.1 + time).sin() * 2.0;
    let vy = (y * 0.2 + time * 1.5).cos() * 0.5 + 1.0;
    let vz = (z * 0.1 + time * 0.8).sin() * 2.0;
    (vx, vy, vz)
}

/// Compute smoke density
pub fn smoke_density(x: f32, y: f32, z: f32, time: f32, emit_x: f32, emit_y: f32, emit_z: f32) -> f32 {
    let dx = x - emit_x;
    let dy = y - emit_y;
    let dz = z - emit_z;
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    let rise = (time * 2.0).min(dy / 10.0);
    let falloff = 1.0 / (1.0 + dist * 0.1);
    let density = (1.0 - rise / 10.0).max(0.0) * falloff;
    density.max(0.0)
}

/// Compute smoke temperature
pub fn smoke_temperature(rise: f32) -> f32 {
    (1.0 - rise / 20.0).max(0.2)
}

/// Compute smoke turbulence
pub fn smoke_turbulence(time: f32) -> f32 {
    (time * 0.5).sin().abs() * 0.1
}

/// Compute bloom amount
pub fn bloom_amount(brightness: f32, threshold: f32) -> f32 {
    let above = (brightness - threshold).max(0.0);
    above.powf(2.0) * 1.5
}

/// Compute DoF coc radius
pub fn dof_coc(coc: f32) -> f32 {
    (coc * 0.5).min(20.0)
}

/// Compute vignette multiplier
pub fn vignette_multiplier(x: f32, y: f32, width: f32, height: f32, strength: f32) -> f32 {
    let cx = width / 2.0;
    let cy = height / 2.0;
    let dx = (x - cx) / cx;
    let dy = (y - cy) / cy;
    let dist = (dx * dx + dy * dy).sqrt();
    let vignette = 1.0 - dist.powi(2) * strength;
    vignette.clamp(0.0, 1.0)
}

/// Compute chromatic aberration offset
pub fn chromatic_offset(x: f32, y: f32, width: f32, height: f32, strength: f32) -> f32 {
    let cx = width / 2.0;
    let cy = height / 2.0;
    let dist = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / cx;
    dist * strength * 10.0
}

/// Compute film grain
pub fn film_grain(x: f32, y: f32, time: f32, strength: f32) -> f32 {
    let seed = (x * 12.9898 + y * 78.233 + time * 43758.547) % 1.0;
    (seed * 2.0 - 1.0) * strength
}

/// Compute exposed luminance
pub fn exposed_luminance(luminance: f32, exposure_bias: f32) -> f32 {
    luminance * 2.0f32.powf(exposure_bias)
}

/// Compute gamma corrected value
pub fn gamma_corrected(value: f32, gamma: f32) -> f32 {
    value.powf(1.0 / gamma)
}

/// Compute tone mapped luminance (Reinhard)
pub fn tone_map_reinhard(luminance: f32) -> f32 {
    luminance / (1.0 + luminance)
}

/// Compute tone mapped luminance (ACES)
pub fn tone_map_aces(luminance: f32) -> f32 {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    (luminance * (a * luminance + b)) / (luminance * (c * luminance + d) + e)
}

/// Compute tone mapped luminance (Hable)
pub fn tone_map_hable(luminance: f32) -> f32 {
    let ha = 0.15;
    let hb = 0.50;
    let hc = 0.10;
    let hd = 0.20;
    let he = 0.02;
    let hf = 0.30;
    let hw = 11.2;
    
    let toe = |x: f32| {
        let num = x * (ha * x + hc * hb) + hd * he;
        let den = x * (ha * x + hb) + hd * hf;
        num / den - he / hf
    };
    
    let toe_val = toe(luminance);
    let linear_white = toe(hw);
    (toe_val / linear_white) * linear_white
}

/// Compute tone mapped luminance (Uncharted 2)
pub fn tone_map_uncharted2(luminance: f32) -> f32 {
    let ha = 0.15;
    let hb = 0.50;
    let hc = 0.10;
    let hd = 0.20;
    let he = 0.02;
    let hf = 0.30;
    
    let num = luminance * (ha * luminance + hc * hb) + hd * he;
    let den = luminance * (ha * luminance + hb) + hd * hf;
    num / den - he / hf
}

/// Compute color graded channel
pub fn color_grade_channel(val: f32, lum: f32, lift: f32, gamma: f32, gain: f32, saturation: f32) -> f32 {
    let gray = lum + saturation * (val - lum);
    (gain * (gray + lift) + gamma * (val - gray)).clamp(0.0, 1.0)
}

/// Compute vibrance scale
pub fn vibrance_scale(r: f32, g: f32, b: f32, lum: f32, mx: f32, amount: f32) -> f32 {
    let sat = mx - lum;
    if sat > 0.0 {
        amount * (1.0 - sat / mx).max(0.0)
    } else {
        0.0
    }
}

pub fn vignette_falloff(x: f32, y: f32, width: f32, height: f32) -> f32 {
    let cx = width / 2.0;
    let cy = height / 2.0;
    let dx = (x - cx) / cx;
    let dy = (y - cy) / cy;
    let dist = (dx * dx + dy * dy).sqrt();
    dist.powi(2)
}

// ── Color Grading Math ────────────────────────────────────────────────────────

pub fn apply_exposure(color: Vec3, exposure: f32) -> Vec3 {
    color * 2.0f32.powf(exposure)
}

pub fn calculate_luminance(color: Vec3) -> f32 {
    color.x * 0.2126 + color.y * 0.7152 + color.z * 0.0722
}

pub fn apply_contrast(color: Vec3, gray: Vec3, contrast: f32) -> Vec3 {
    gray + (color - gray) * contrast
}

pub fn apply_temperature(color: Vec3, temp_shift: Vec3) -> Vec3 {
    color * temp_shift
}

pub fn apply_saturation(color: Vec3, gray_final: Vec3, saturation: f32) -> Vec3 {
    gray_final + (color - gray_final) * saturation
}

pub fn calculate_kelvin_temp(temperature: f32) -> f32 {
    temperature + (temperature * 4000.0) // Simplified
}

pub fn calculate_blackbody_r(t: f32) -> f32 {
    let x = t - 60.0;
    329.698727446 * x.powf(-0.1332047592)
}

pub fn calculate_blackbody_g(t: f32) -> f32 {
    (t * 100.0).ln() * 138.5177312231 - 305.0447927307
}

pub fn calculate_blackbody_b(t: f32) -> f32 {
    let x = t - 10.0;
    288.1221695283 * x.powf(-0.0755148492)
}

pub fn apply_lift_gain(color: Vec3, lift: Vec3, gain: Vec3) -> Vec3 {
    let lift_factor = lift * (Vec3::ONE - color);
    let gain_factor = (Vec3::ONE - gain) * color;
    lift_factor + gain_factor
}

pub fn apply_gamma(color: Vec3, gamma: Vec3) -> Vec3 {
    let gamma_factor = Vec3::ONE / gamma;
    color * gamma_factor
}

pub fn calculate_aces_channel(val: f32) -> f32 {
    (val * (2.51 * val + 0.03)) / (val * (2.43 * val + 0.59) + 0.14)
}

pub fn calculate_reinhard_color(color: Vec3) -> Vec3 {
    color / (Vec3::ONE + color)
}

pub fn apply_tint(color: Vec3, tint: f32) -> Vec3 {
    Vec3::new(
        color.x,
        color.y * (1.0 + tint * 0.1),
        color.z * (1.0 - tint * 0.1),
    )
}

pub fn tone_map_reinhard2(color: Vec3) -> Vec3 {
    let white = 4.0;
    let white_sq = white * white;
    (color * (Vec3::ONE + color / white_sq)) / (Vec3::ONE + color)
}

pub fn tone_map_filmic(color: Vec3) -> Vec3 {
    let x = color.x.max(0.0);
    let y = color.y.max(0.0);
    let z = color.z.max(0.0);
    
    let f = |v: f32| {
        let v2 = v * v;
        (v * (-0.0109088318 * v2 + 1.17483924 * v + 0.0206201180)) / (v2 + 1.98388008 * v + 1.30662015)
    };
    
    Vec3::new(f(x), f(y), f(z))
}

pub fn tone_map_unreal(color: Vec3) -> Vec3 {
    (color / (color + Vec3::splat(0.155))) * Vec3::splat(1.019)
}

