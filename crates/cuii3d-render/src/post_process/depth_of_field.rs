//! Depth of Field — Bokeh-based DOF effect.

use glam::{Vec2, Vec4};
use std::f32::consts::PI;

#[derive(Debug, Clone)]
pub struct DOFConfig {
    pub focus_distance: f32,
    pub focal_length: f32,
    pub aperture: f32,
    pub bokeh_shape: BokehShape,
    pub quality: Quality,
}

#[derive(Debug, Clone, Copy)]
pub enum BokehShape {
    Circle,
    Hexagon,
    Octagon,
    Catadioptric,
}

#[derive(Debug, Clone, Copy)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Default for DOFConfig {
    fn default() -> Self {
        Self {
            focus_distance: 10.0,
            focal_length: 50.0,
            aperture: 2.8,
            bokeh_shape: BokehShape::Circle,
            quality: Quality::Medium,
        }
    }
}

impl DOFConfig {
    pub fn circle_of_confusion(&self, depth: f32) -> f32 {
        let focal_plane = self.focus_distance;
        let coc = (depth - focal_plane).abs() * (self.focal_length / self.aperture) / depth;
        coc.max(0.0).min(50.0)
    }
}

pub struct DepthOfField {
    config: DOFConfig,
    bokeh_kernel: Vec<Vec2>,
}

impl DepthOfField {
    pub fn new(config: DOFConfig) -> Self {
        let kernel_size = match config.quality {
            Quality::Low => 8,
            Quality::Medium => 16,
            Quality::High => 32,
        };

        let bokeh_kernel = Self::generate_bokeh_kernel(&config.bokeh_shape, kernel_size);

        Self {
            config,
            bokeh_kernel,
        }
    }

    fn generate_bokeh_kernel(shape: &BokehShape, size: usize) -> Vec<Vec2> {
        let mut kernel = Vec::with_capacity(size);

        match shape {
            BokehShape::Circle => {
                for i in 0..size {
                    let angle = (i as f32 / size as f32) * 2.0 * PI;
                    let radius = 1.0;
                    kernel.push(Vec2::new(angle.cos() * radius, angle.sin() * radius));
                }
            }
            BokehShape::Hexagon => {
                for i in 0..size {
                    let angle = (i as f32 / size as f32) * 2.0 * PI;
                    let hex_radius = if (angle / (PI / 3.0)).fract() < 0.5 {
                        1.0
                    } else {
                        0.866
                    };
                    kernel.push(Vec2::new(
                        angle.cos() * hex_radius,
                        angle.sin() * hex_radius,
                    ));
                }
            }
            BokehShape::Octagon => {
                for i in 0..size {
                    let angle = (i as f32 / size as f32) * 2.0 * PI;
                    let oct_radius = (angle.sin().abs().max(angle.cos().abs())).recip();
                    kernel.push(Vec2::new(
                        angle.cos() * oct_radius,
                        angle.sin() * oct_radius,
                    ));
                }
            }
            BokehShape::Catadioptric => {
                for i in 0..size {
                    let angle = (i as f32 / size as f32) * 2.0 * PI;
                    let r = 0.5 + 0.5 * (angle * 4.0).sin().abs();
                    kernel.push(Vec2::new(angle.cos() * r, angle.sin() * r));
                }
            }
        }

        kernel
    }

    pub fn set_config(&mut self, config: DOFConfig) {
        self.config = config;
    }

    pub fn apply(
        &self,
        color_buffer: &[Vec4],
        depth_buffer: &[f32],
        width: u32,
        height: u32,
    ) -> Vec<Vec4> {
        let mut output = color_buffer.to_vec();

        let _samples = self.bokeh_kernel.len();
        let _max_coc = 50.0;

        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;
                let depth = depth_buffer[idx];

                if depth >= 1.0 {
                    continue;
                }

                let coc = self.config.circle_of_confusion(depth);
                if coc < 0.5 {
                    continue;
                }

                let mut color = Vec4::ZERO;
                let mut weight = 0.0f32;

                let coc_pixels = (coc * 2.0) as i32;

                for &sample in &self.bokeh_kernel {
                    let ox = (sample.x * coc as f32) as i32;
                    let oy = (sample.y * coc as f32) as i32;

                    let sx = x as i32 + ox;
                    let sy = y as i32 + oy;

                    if sx < 0 || sx >= width as i32 || sy < 0 || sy >= height as i32 {
                        continue;
                    }

                    let sidx = (sy as u32 * width + sx as u32) as usize;
                    let sdepth = depth_buffer[sidx];

                    let s_coc = self.config.circle_of_confusion(sdepth);
                    let s_coc_pixels = (s_coc * 2.0) as i32;

                    if s_coc_pixels < coc_pixels / 2 {
                        continue;
                    }

                    let sample_weight = if sdepth < depth { 1.0 } else { 0.5 };
                    color += color_buffer[sidx] * sample_weight;
                    weight += sample_weight;
                }

                if weight > 0.0 {
                    output[idx] = color / weight;
                }
            }
        }

        output
    }
}

impl Default for DepthOfField {
    fn default() -> Self {
        Self::new(DOFConfig::default())
    }
}
