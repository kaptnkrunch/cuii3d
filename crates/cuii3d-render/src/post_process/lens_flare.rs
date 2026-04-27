//! Lens Flare — Screen-space lens flare rendering.

use glam::{Vec2, Vec3, Vec4};

#[derive(Debug, Clone)]
pub struct LensFlareConfig {
    pub intensity: f32,
    pub threshold: f32,
    pub tint: Vec3,
    pub bloom_mip_bias: f32,
    pub flare_count: usize,
}

impl Default for LensFlareConfig {
    fn default() -> Self {
        Self {
            intensity: 1.0,
            threshold: 0.5,
            tint: Vec3::ONE,
            bloom_mip_bias: 1.0,
            flare_count: 6,
        }
    }
}

pub struct LensFlare {
    config: LensFlareConfig,
    flares: Vec<FlareElement>,
    chromatic_aberration: ChromaticAberration,
}

#[derive(Debug, Clone)]
pub struct FlareElement {
    pub element_type: FlareType,
    pub position: f32,
    pub scale: f32,
    pub intensity: f32,
    pub color: Vec3,
    pub rotation: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum FlareType {
    Circle,
    Ring,
    Streak,
    Hexagon,
    Custom { points: usize },
}

impl LensFlare {
    pub fn new(config: LensFlareConfig) -> Self {
        Self {
            config,
            flares: Self::default_flares(),
            chromatic_aberration: ChromaticAberration::default(),
        }
    }

    fn default_flares() -> Vec<FlareElement> {
        vec![
            FlareElement {
                element_type: FlareType::Circle,
                position: 0.5,
                scale: 0.3,
                intensity: 1.0,
                color: Vec3::ONE,
                rotation: 0.0,
            },
            FlareElement {
                element_type: FlareType::Ring,
                position: 0.3,
                scale: 0.5,
                intensity: 0.8,
                color: Vec3::new(1.0, 0.8, 0.6),
                rotation: 0.0,
            },
            FlareElement {
                element_type: FlareType::Streak,
                position: 0.7,
                scale: 1.5,
                intensity: 0.5,
                color: Vec3::new(0.9, 0.7, 1.0),
                rotation: 0.0,
            },
            FlareElement {
                element_type: FlareType::Circle,
                position: -0.3,
                scale: 0.2,
                intensity: 0.6,
                color: Vec3::new(0.8, 0.9, 1.0),
                rotation: 0.0,
            },
            FlareElement {
                element_type: FlareType::Hexagon,
                position: 0.0,
                scale: 0.4,
                intensity: 0.7,
                color: Vec3::new(1.0, 0.9, 0.7),
                rotation: 0.0,
            },
        ]
    }

    pub fn add_flare(&mut self, flare: FlareElement) {
        self.flares.push(flare);
    }

    pub fn set_config(&mut self, config: LensFlareConfig) {
        self.config = config;
    }

    pub fn detect_bright_areas(&self, color_buffer: &[Vec4]) -> Vec<bool> {
        color_buffer
            .iter()
            .map(|c| {
                let luminance = c.x * 0.299 + c.y * 0.587 + c.z * 0.114;
                luminance > self.config.threshold
            })
            .collect()
    }

    pub fn apply(&self, color_buffer: &[Vec4], light_screen_pos: Vec2) -> Vec<Vec4> {
        let mut output = color_buffer.to_vec();

        for flare in &self.flares {
            let flare_pos = self.calculate_flare_position(light_screen_pos, flare.position);
            let flare_color =
                flare.color * flare.intensity * self.config.intensity * self.config.tint;

            self.draw_flare_element(&flare_pos, flare, &flare_color, &mut output);
        }

        let ca_offset = 0.01 * self.config.intensity;
        self.chromatic_aberration
            .apply_radial(&mut output, light_screen_pos, ca_offset);

        output
    }

    fn calculate_flare_position(&self, light_pos: Vec2, flare_position: f32) -> Vec2 {
        let center = Vec2::new(0.5, 0.5);
        center + (center - light_pos) * flare_position
    }

    fn draw_flare_element(
        &self,
        center: &Vec2,
        flare: &FlareElement,
        color: &Vec3,
        buffer: &mut [Vec4],
    ) {
        let width = 1920;
        let height = 1080;
        let flare_radius = flare.scale * 100.0;

        let cx = (center.x * width as f32) as i32;
        let cy = (center.y * height as f32) as i32;

        let radius_sq = flare_radius * flare_radius;

        for dy in -flare_radius as i32..=flare_radius as i32 {
            for dx in -flare_radius as i32..=flare_radius as i32 {
                let x = cx + dx;
                let y = cy + dy;

                if x < 0 || x >= width as i32 || y < 0 || y >= height as i32 {
                    continue;
                }

                let dist_sq = (dx * dx + dy * dy) as f32;
                if dist_sq > radius_sq {
                    continue;
                }

                let dist = dist_sq.sqrt();
                let falloff = 1.0 - (dist / flare_radius);

                let element_intensity = match flare.element_type {
                    FlareType::Circle => falloff.powi(2),
                    FlareType::Ring => {
                        let ring_width = flare_radius * 0.1;
                        if (dist - flare_radius * 0.9).abs() < ring_width {
                            1.0 - (dist - flare_radius * 0.9).abs() / ring_width
                        } else {
                            0.0
                        }
                    }
                    FlareType::Streak => falloff.powi(3) * ((dy as f32 / flare_radius).abs() + 0.5),
                    FlareType::Hexagon => falloff.powi(2),
                    FlareType::Custom { .. } => falloff.powi(2),
                };

                let idx = (y * width as i32 + x) as usize;
                if idx < buffer.len() {
                    let contribution = element_intensity * self.config.intensity;
                    buffer[idx].x += color.x * contribution;
                    buffer[idx].y += color.y * contribution;
                    buffer[idx].z += color.z * contribution;
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChromaticAberration {
    pub enabled: bool,
    pub intensity: f32,
    pub radial_strength: f32,
}

impl Default for ChromaticAberration {
    fn default() -> Self {
        Self {
            enabled: true,
            intensity: 1.0,
            radial_strength: 0.5,
        }
    }
}

impl ChromaticAberration {
    pub fn new(intensity: f32) -> Self {
        Self {
            enabled: true,
            intensity,
            radial_strength: 0.5,
        }
    }

    pub fn apply_radial(&self, buffer: &mut [Vec4], center: Vec2, offset: f32) {
        if !self.enabled || offset < 0.001 {
            return;
        }

        let width = 1920;
        let height = 1080;

        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;

                let uv = Vec2::new(x as f32 / width as f32, y as f32 / height as f32);
                let to_center = uv - center;
                let dist = to_center.length();
                let _dir = if dist > 0.001 {
                    to_center / dist
                } else {
                    Vec2::ZERO
                };

                let aberration = offset * dist * self.radial_strength * self.intensity;
                let offset_r = (aberration * 1.0) as i32;
                let offset_b = (aberration * -1.0) as i32;

                let get_sample = |ox: i32, oy: i32| -> Vec4 {
                    let sx = (x as i32 + ox).clamp(0, width as i32 - 1) as usize;
                    let sy = (y as i32 + oy).clamp(0, height as i32 - 1) as usize;
                    buffer[sy * width + sx]
                };

                let sample_r = get_sample(offset_r, 0).x;
                let _sample_g = get_sample(0, 0).y;
                let sample_b = get_sample(offset_b, 0).z;

                buffer[idx].x = sample_r;
                buffer[idx].z = sample_b;
            }
        }
    }
}

impl Default for LensFlare {
    fn default() -> Self {
        Self::new(LensFlareConfig::default())
    }
}
