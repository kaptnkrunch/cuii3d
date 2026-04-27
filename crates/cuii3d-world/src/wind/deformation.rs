//! Wind Deformation — Vertex-level wind deformation for foliage and particles.

use glam::{Vec3, Vec4};
use std::collections::HashMap;

pub struct WindDeformation {
    height_frequencies: HashMap<String, Vec<f32>>,
    time_offsets: HashMap<String, f32>,
    global_time: f32,
}

impl WindDeformation {
    pub fn new() -> Self {
        Self {
            height_frequencies: HashMap::new(),
            time_offsets: HashMap::new(),
            global_time: 0.0,
        }
    }

    pub fn register_foliage(&mut self, name: &str, height: f32) {
        let frequencies = vec![1.0, 2.3, 4.7, 7.1];
        self.height_frequencies
            .insert(name.to_string(), frequencies);
        self.time_offsets.insert(name.to_string(), height * 0.5);
    }

    pub fn update(&mut self, dt: f32) {
        self.global_time += dt;
    }

    pub fn calculate_bend(&self, name: &str, local_height: f32, wind: Vec3) -> Vec3 {
        let Some(frequencies) = self.height_frequencies.get(name) else {
            return Vec3::ZERO;
        };
        let offset = self.time_offsets.get(name).copied().unwrap_or(0.0);

        let mut bend = Vec3::ZERO;
        for (i, freq) in frequencies.iter().enumerate() {
            let phase = self.global_time * freq + offset + i as f32 * 0.5;
            let amplitude = 1.0 / (i as f32 + 1.0);
            let wave = phase.sin() * amplitude;
            bend += wind * wave * local_height;
        }

        bend
    }

    pub fn calculate_bend_simple(&self, local_height: f32, wind: Vec3, time: f32) -> Vec3 {
        let wave1 = time.sin() * local_height;
        let wave2 = (time * 2.3).sin() * local_height * 0.5;
        let wave3 = (time * 4.7).sin() * local_height * 0.25;

        wind * (wave1 + wave2 + wave3)
    }

    pub fn apply_to_vertices(
        &self,
        name: &str,
        vertices: &mut [Vec3],
        normals: &[Vec3],
        wind: Vec3,
    ) {
        for (i, vertex) in vertices.iter_mut().enumerate() {
            let _normal = normals.get(i).copied().unwrap_or(Vec3::Y);
            let local_height = vertex.y;

            let bend = self.calculate_bend(name, local_height, wind);

            let horizontal_bend = Vec3::new(bend.x, 0.0, bend.z);
            let height_factor = local_height.clamp(0.0, 10.0) / 10.0;

            *vertex += horizontal_bend * height_factor;
        }
    }

    pub fn calculate_particle_wind_offset(
        &self,
        _position: Vec3,
        wind: Vec3,
        mass: f32,
        drag: f32,
    ) -> Vec3 {
        let wind_force = wind * drag;
        let acceleration = wind_force / mass.max(0.001);

        acceleration * 0.016
    }

    pub fn get_wind_color_tint(&self, wind_strength: f32) -> Vec4 {
        let intensity = wind_strength.clamp(0.0, 2.0) / 2.0;

        Vec4::new(
            1.0 - intensity * 0.2,
            1.0 - intensity * 0.3,
            1.0 - intensity * 0.4,
            1.0,
        )
    }
}

impl Default for WindDeformation {
    fn default() -> Self {
        Self::new()
    }
}

pub struct WindVertexShader {
    pub vertex_offset_location: u32,
    pub wind_direction_location: u32,
    pub wind_strength_location: u32,
    pub time_location: u32,
}

impl WindVertexShader {
    pub fn new() -> Self {
        Self {
            vertex_offset_location: 0,
            wind_direction_location: 1,
            wind_strength_location: 2,
            time_location: 3,
        }
    }

    pub fn wgsl_code(&self) -> &'static str {
        r#"
struct WindUniforms {
    direction: vec2<f32>,
    strength: f32,
    turbulence: f32,
    time: f32,
}

@group(1) @binding(0) var<uniform> wind: WindUniforms;

fn calculate_wind_bend(position: vec3<f32>, height_offset: f32) -> vec3<f32> {
    let local_height = position.y;
    let phase = wind.time * 1.0 + height_offset;
    
    let wave1 = sin(phase) * local_height;
    let wave2 = sin(phase * 2.3) * local_height * 0.5;
    let wave3 = sin(phase * 4.7) * local_height * 0.25;
    
    let total_wave = wave1 + wave2 + wave3;
    let wind_3d = vec3<f32>(wind.direction.x, 0.0, wind.direction.y);
    
    return wind_3d * total_wave * wind.strength;
}
"#
    }
}
