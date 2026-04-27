//! Color Grading — ACES tone mapping and color adjustments.

use glam::{Mat4, Vec3};
use cuii3d_math::render_math;
use cuii3d_math::basic;

#[derive(Debug, Clone)]
pub struct ColorGrade {
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub temperature: f32,
    pub tint: f32,
    pub lift: Vec3,
    pub gamma: Vec3,
    pub gain: Vec3,
}

impl Default for ColorGrade {
    fn default() -> Self {
        Self {
            exposure: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            temperature: 0.0,
            tint: 0.0,
            lift: Vec3::ZERO,
            gamma: Vec3::ONE,
            gain: Vec3::ONE,
        }
    }
}

impl ColorGrade {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_exposure(mut self, exposure: f32) -> Self {
        self.exposure = exposure;
        self
    }

    pub fn with_contrast(mut self, contrast: f32) -> Self {
        self.contrast = contrast;
        self
    }

    pub fn with_saturation(mut self, saturation: f32) -> Self {
        self.saturation = saturation;
        self
    }

    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = temperature;
        self
    }

    pub fn apply(&self, color: Vec3) -> Vec3 {
        let mut c = color;

        c = render_math::apply_exposure(c, self.exposure);

        let luminance = render_math::calculate_luminance(c);
        let gray = Vec3::splat(luminance);
        c = render_math::apply_contrast(c, gray, self.contrast);

        let temp_shift = self.calculate_temperature_shift();
        c = render_math::apply_temperature(c, temp_shift);

        c = self.apply_tint(c);

        c = self.apply_lift_gamma_gain(c);

        let luminance_final = (c.x + c.y + c.z) / 3.0;
        let gray_final = Vec3::splat(luminance_final);
        c = render_math::apply_saturation(c, gray_final, self.saturation);

        c = ToneMapping::Aces.fit(c);

        c = Vec3::new(
            c.x.powf(1.0 / 2.2),
            c.y.powf(1.0 / 2.2),
            c.z.powf(1.0 / 2.2),
        );

        c
    }

    fn calculate_temperature_shift(&self) -> Vec3 {
        let temp_k = render_math::calculate_kelvin_temp(self.temperature);
        let t = temp_k / 100.0;

        let r = if t <= 66.0 {
            255.0
        } else {
            render_math::calculate_blackbody_r(t)
        };

        let g = if t <= 66.0 {
            render_math::calculate_blackbody_g(t)
        } else {
            render_math::calculate_blackbody_b(t)
        };

        let b = if t >= 66.0 {
            255.0
        } else if t <= 19.0 {
            0.0
        } else {
            render_math::calculate_blackbody_g(t)
        };

        Vec3::new(
            r.clamp(0.0, 255.0) / 255.0,
            g.clamp(0.0, 255.0) / 255.0,
            b.clamp(0.0, 255.0) / 255.0,
        )
    }

    fn apply_tint(&self, color: Vec3) -> Vec3 {
        render_math::apply_tint(color, self.tint)
    }

    fn apply_lift_gamma_gain(&self, color: Vec3) -> Vec3 {
        render_math::apply_lift_gain(color, self.lift, self.gain)
    }
}

pub enum ToneMapping {
    Aces,
    Reinhard,
    Reinhard2,
    Filmic,
    Unreal,
}

impl ToneMapping {
    pub fn fit(&self, color: Vec3) -> Vec3 {
        match self {
            ToneMapping::Aces => Self::aces(color),
            ToneMapping::Reinhard => Self::reinhard(color),
            ToneMapping::Reinhard2 => Self::reinhard2(color),
            ToneMapping::Filmic => Self::filmic(color),
            ToneMapping::Unreal => Self::unreal(color),
        }
    }

    pub fn aces(color: Vec3) -> Vec3 {
        let m = Mat4::from_cols(
            glam::Vec4::new(0.59719, 0.35458, 0.04823, 0.0),
            glam::Vec4::new(0.07600, 0.90834, 0.01566, 0.0),
            glam::Vec4::new(0.02840, 0.13383, 0.83777, 0.0),
            glam::Vec4::new(0.0, 0.0, 0.0, 1.0),
        );

        let v = m * glam::Vec4::new(color.x, color.y, color.z, 1.0);
        let x = v.x.max(0.0);
        let y = v.y.max(0.0);
        let z = v.z.max(0.0);

        let a = render_math::calculate_aces_channel(x);
        let b = render_math::calculate_aces_channel(y);
        let c = render_math::calculate_aces_channel(z);

        let result = Vec3::new(a, b, c);

        let im = Mat4::from_cols(
            glam::Vec4::new(1.60475, -0.53108, -0.07367, 0.0),
            glam::Vec4::new(-0.10208, 1.10813, -0.00605, 0.0),
            glam::Vec4::new(-0.00327, -0.07276, 1.07602, 0.0),
            glam::Vec4::new(0.0, 0.0, 0.0, 1.0),
        );

        let v2 = im * glam::Vec4::new(result.x, result.y, result.z, 1.0);
        Vec3::new(v2.x, v2.y, v2.z).clamp(Vec3::ZERO, Vec3::ONE)
    }

    pub fn reinhard(color: Vec3) -> Vec3 {
        render_math::calculate_reinhard_color(color)
    }

    pub fn reinhard2(color: Vec3) -> Vec3 {
        render_math::tone_map_reinhard2(color)
    }

    pub fn filmic(color: Vec3) -> Vec3 {
        render_math::tone_map_filmic(color)
    }

    pub fn unreal(color: Vec3) -> Vec3 {
        render_math::tone_map_unreal(color)
    }
}

pub struct Lut3D {
    pub data: Vec<Vec3>,
    pub size: u32,
}

impl Lut3D {
    pub fn new(size: u32) -> Self {
        Self {
            data: vec![Vec3::ONE; (size * size * size) as usize],
            size,
        }
    }

    pub fn identity(size: u32) -> Self {
        Self::new(size)
    }

    pub fn apply(&self, color: Vec3) -> Vec3 {
        let size = self.size as f32;
        let r = basic::normalize_to_range(color.x, size);
        let g = basic::normalize_to_range(color.y, size);
        let b = basic::normalize_to_range(color.z, size);

        let r0 = r.floor() as u32;
        let r1 = r0.saturating_add(1).min(self.size - 1);
        let g0 = g.floor() as u32;
        let g1 = g0.saturating_add(1).min(self.size - 1);
        let b0 = b.floor() as u32;
        let b1 = b0.saturating_add(1).min(self.size - 1);

        let tr = r - r.floor();
        let tg = g - g.floor();
        let tb = b - b.floor();

        let c000 = self.sample(r0, g0, b0);
        let c001 = self.sample(r0, g0, b1);
        let c010 = self.sample(r0, g1, b0);
        let c011 = self.sample(r0, g1, b1);
        let c100 = self.sample(r1, g0, b0);
        let c101 = self.sample(r1, g0, b1);
        let c110 = self.sample(r1, g1, b0);
        let c111 = self.sample(r1, g1, b1);

        let c00 = c000 * (1.0 - tr) + c100 * tr;
        let c01 = c001 * (1.0 - tr) + c101 * tr;
        let c10 = c010 * (1.0 - tr) + c110 * tr;
        let c11 = c011 * (1.0 - tr) + c111 * tr;

        let c0 = c00 * (1.0 - tg) + c10 * tg;
        let c1 = c01 * (1.0 - tg) + c11 * tg;

        c0 * (1.0 - tb) + c1 * tb
    }

    fn sample(&self, r: u32, g: u32, b: u32) -> Vec3 {
        let idx = cuii3d_math::basic::index_3d(r, g, b, self.size, self.size);
        self.data.get(idx).copied().unwrap_or(Vec3::ONE)
    }

    pub fn from_grading(&mut self, grade: &ColorGrade) {
        for b in 0..self.size {
            for g in 0..self.size {
                for r in 0..self.size {
                    let color = Vec3::new(r as f32, g as f32, b as f32) / Vec3::splat(self.size as f32 - 1.0);
                    let graded = grade.apply(color);
                    let idx = basic::index_3d(r, g, b, self.size, self.size);
                    self.data[idx] = graded;
}

            }
        }
    }
}
