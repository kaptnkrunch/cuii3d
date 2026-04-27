//! Chromatic Aberration — RGB channel offset effect.

use glam::Vec4;
use cuii3d_math::basic;

pub struct ChromaticAberration {
    pub intensity: f32,
    pub radial_falloff: f32,
}

impl ChromaticAberration {
    pub fn new(intensity: f32) -> Self {
        Self {
            intensity,
            radial_falloff: 0.5,
        }
    }

    pub fn with_falloff(mut self, falloff: f32) -> Self {
        self.radial_falloff = falloff;
        self
    }

    pub fn apply(&self, buffer: &mut [Vec4], width: u32, height: u32) {
        if self.intensity < 0.001 {
            return;
        }

        let output = buffer.to_vec();
        let center = Vec2::new(width as f32, height as f32) * 0.5;

        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;

                let pos = Vec2::new(x as f32, y as f32);
                let to_center = pos - center;
                let dist = to_center.length();
                let max_dist = center.length();
                let normalized_dist = dist / max_dist;

                let aberration = self.intensity * normalized_dist * self.radial_falloff;
                let dir = if dist > 0.1 {
                    to_center / Vec2::splat(dist)
                } else {
                    Vec2::ZERO
                };

                let offset_r = (dir.x * aberration * 1.0) as i32;
                let offset_b = (dir.y * aberration * -1.0) as i32;

                let sx_r = (x as i32 + offset_r).clamp(0, width as i32 - 1) as usize;
                let sy_r = (y as i32 + offset_b).clamp(0, height as i32 - 1) as usize;
                let sx_b = (x as i32 - offset_r).clamp(0, width as i32 - 1) as usize;
                let sy_b = (y as i32 - offset_b).clamp(0, height as i32 - 1) as usize;

                let idx_r = (sy_r * width as usize) + sx_r;
                let idx_b = (sy_b * width as usize) + sx_b;

                let r = output[idx_r].x;
                let g = output[idx].y;
                let b = output[idx_b].z;

                buffer[idx] = Vec4::new(r, g, b, output[idx].w);
            }
        }
    }
}

impl Default for ChromaticAberration {
    fn default() -> Self {
        Self::new(0.01)
    }
}

use glam::Vec2;
