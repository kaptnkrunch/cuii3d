//! Motion Blur — Camera, Object, and Temporal blur effects.

use cuii3d_common::Velocity;
use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct MotionBlurConfig {
    pub enabled: bool,
    pub camera_blur: bool,
    pub object_blur: bool,
    pub temporal_blur: bool,
    pub max_samples: u32,
    pub shutter_angle: f32,
    pub velocity_scale: f32,
    pub depth_threshold: f32,
}

impl Default for MotionBlurConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            camera_blur: true,
            object_blur: true,
            temporal_blur: true,
            max_samples: 8,
            shutter_angle: 180.0,
            velocity_scale: 1.0,
            depth_threshold: 0.1,
        }
    }
}

impl MotionBlurConfig {
    pub fn quality_low() -> Self {
        Self {
            max_samples: 4,
            shutter_angle: 90.0,
            ..Default::default()
        }
    }

    pub fn quality_high() -> Self {
        Self {
            max_samples: 16,
            shutter_angle: 270.0,
            ..Default::default()
        }
    }
}

pub struct CameraMotionBlur {
    prev_view_proj: Mat4,
    current_view_proj: Mat4,
    shutter_time: f32,
    config: MotionBlurConfig,
}

impl CameraMotionBlur {
    pub fn new(config: MotionBlurConfig) -> Self {
        Self {
            prev_view_proj: Mat4::IDENTITY,
            current_view_proj: Mat4::IDENTITY,
            shutter_time: 0.0,
            config,
        }
    }

    pub fn update(&mut self, dt: f32, view_proj: Mat4) {
        self.prev_view_proj = self.current_view_proj;
        self.current_view_proj = view_proj;

        let shutter_degrees = self.config.shutter_angle;
        self.shutter_time = dt * (shutter_degrees / 360.0);
    }

    pub fn get_velocity_at_pixel(
        &self,
        screen_pos: Vec2,
        depth: f32,
        width: u32,
        height: u32,
    ) -> Vec2 {
        if !self.config.camera_blur {
            return Vec2::ZERO;
        }

        let ndc_pos = Vec2::new(
            screen_pos.x / width as f32 * 2.0 - 1.0,
            screen_pos.y / height as f32 * 2.0 - 1.0,
        );

        let world_pos = self.screen_to_world(ndc_pos, depth);
        let prev_ndc = self.world_to_prev_screen(world_pos, width, height);

        let velocity = Vec2::new(
            (ndc_pos.x - prev_ndc.x) * 0.5 * self.config.velocity_scale,
            (ndc_pos.y - prev_ndc.y) * 0.5 * self.config.velocity_scale,
        );

        let max_velocity = 0.1;
        velocity.clamp(Vec2::splat(-max_velocity), Vec2::splat(max_velocity))
    }

    fn screen_to_world(&self, ndc: Vec2, depth: f32) -> Vec3 {
        let inv_proj = self.current_view_proj.inverse();
        let clip_pos = Vec3::new(ndc.x, ndc.y, depth * 2.0 - 1.0);

        let view_pos = inv_proj.project_point3(clip_pos);
        let inv_view = self.current_view_proj.inverse();

        inv_view.project_point3(view_pos)
    }

    fn world_to_prev_screen(&self, world_pos: Vec3, width: u32, height: u32) -> Vec2 {
        let clip_pos = self.prev_view_proj.project_point3(world_pos);

        if clip_pos.z < 0.0 {
            return Vec2::ZERO;
        }

        Vec2::new(
            (clip_pos.x + 1.0) * 0.5 * width as f32 / width as f32,
            (clip_pos.y + 1.0) * 0.5 * height as f32 / height as f32,
        )
    }

    pub fn shutter_time(&self) -> f32 {
        self.shutter_time
    }

    pub fn is_enabled(&self) -> bool {
        self.config.camera_blur && self.config.enabled
    }
}

impl Default for CameraMotionBlur {
    fn default() -> Self {
        Self::new(MotionBlurConfig::default())
    }
}

#[derive(Debug, Clone)]
pub struct ObjectVelocity {
    pub entity_id: u64,
    pub velocity: Velocity,
    pub previous_position: Vec3,
    pub previous_rotation: Vec3,
    pub screen_velocity: Vec2,
    pub depth: f32,
}

pub struct ObjectMotionBlur {
    velocities: HashMap<u64, ObjectVelocity>,
    config: MotionBlurConfig,
}

impl ObjectMotionBlur {
    pub fn new(config: MotionBlurConfig) -> Self {
        Self {
            velocities: HashMap::new(),
            config,
        }
    }

    pub fn update_object(
        &mut self,
        entity_id: u64,
        position: Vec3,
        rotation: Vec3,
        linear_vel: Vec3,
        angular_vel: Vec3,
    ) {
        let prev = self.velocities.get(&entity_id).cloned();

            self.velocities.insert(
                entity_id,
                ObjectVelocity {
                    entity_id,
                    velocity: Velocity {
                         linear: linear_vel.into(),
                         angular: angular_vel.into(),
                    },
                    previous_position: prev
                        .as_ref()
                        .map(|v| v.previous_position)
                        .unwrap_or(position),
                    previous_rotation: prev
                        .as_ref()
                        .map(|v| v.previous_rotation)
                        .unwrap_or(rotation),
                    screen_velocity: Vec2::ZERO,
                    depth: 0.0,
                },
            );

    }

    pub fn compute_screen_velocities(
        &mut self,
        view_matrix: &Mat4,
        proj_matrix: &Mat4,
        _camera_pos: Vec3,
    ) {
        let view_proj = *proj_matrix * *view_matrix;

        let shutter_time = self.shutter_time();
        for vel in self.velocities.values_mut() {
             let world_delta = Vec3::from(vel.velocity.linear) * shutter_time;
            let prev_pos = vel.previous_position;
            let curr_pos = prev_pos + world_delta;

            let prev_clip = view_proj.project_point3(prev_pos);
            let curr_clip = view_proj.project_point3(curr_pos);

            if prev_clip.z > 0.0 && curr_clip.z > 0.0 {
                vel.screen_velocity = Vec2::new(
                    (curr_clip.x - prev_clip.x) * self.config.velocity_scale,
                    (curr_clip.y - prev_clip.y) * self.config.velocity_scale,
                );
                vel.depth = (prev_clip.z + curr_clip.z) * 0.5;
            }
        }
    }

    pub fn get_velocity_at(&self, entity_id: u64) -> Option<Vec2> {
        self.velocities.get(&entity_id).map(|v| v.screen_velocity)
    }

    pub fn get_all_velocities(&self) -> Vec<&ObjectVelocity> {
        self.velocities.values().collect()
    }

    pub fn remove_object(&mut self, entity_id: u64) {
        self.velocities.remove(&entity_id);
    }

    fn shutter_time(&self) -> f32 {
        let shutter_degrees = self.config.shutter_angle;
        1.0 / 60.0 * (shutter_degrees / 360.0)
    }

    pub fn is_enabled(&self) -> bool {
        self.config.object_blur && self.config.enabled
    }
}

impl Default for ObjectMotionBlur {
    fn default() -> Self {
        Self::new(MotionBlurConfig::default())
    }
}

#[derive(Debug, Clone)]
pub struct TemporalBlurFrame {
    pub color: Vec<Vec3>,
    pub velocity: Vec<Vec2>,
    pub depth: Vec<f32>,
    pub valid: Vec<bool>,
    pub frame_index: u64,
}

pub struct TemporalMotionBlur {
    history: Vec<TemporalBlurFrame>,
    max_history: usize,
    current_index: usize,
    blend_factor: f32,
    config: MotionBlurConfig,
}

impl TemporalMotionBlur {
    pub fn new(max_history: usize, config: MotionBlurConfig) -> Self {
        Self {
            history: Vec::with_capacity(max_history),
            max_history,
            current_index: 0,
            blend_factor: 0.5,
            config,
        }
    }

    pub fn push_frame(&mut self, color: Vec<Vec3>, velocity: Vec<Vec2>, depth: Vec<f32>) {
        let color_len = color.len();
        let frame = TemporalBlurFrame {
            color,
            velocity,
            depth,
            valid: vec![true; color_len],
            frame_index: self.history.len() as u64,
        };

        if self.history.len() >= self.max_history {
            self.current_index = (self.current_index + 1) % self.max_history;
            self.history[self.current_index] = frame;
        } else {
            self.history.push(frame);
        }
    }

    pub fn resolve(
        &self,
        current: &[Vec3],
        velocity: &[Vec2],
        width: u32,
        height: u32,
    ) -> Vec<Vec3> {
        if !self.config.temporal_blur || self.history.is_empty() {
            return current.to_vec();
        }

        let history_idx = if self.history.len() > 1 {
            self.current_index.saturating_sub(1)
        } else {
            0
        };

        let _history_frame = &self.history[history_idx];
        let mut output = current.to_vec();

        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;
                let vel = velocity.get(idx).copied().unwrap_or(Vec2::ZERO);

                if vel.length_squared() < 0.0001 {
                    continue;
                }

                let sample_count = self.config.max_samples as usize;
                let mut accumulated = Vec3::ZERO;
                let mut count = 0;

                for t in 0..sample_count {
                    let t_norm = t as f32 / sample_count as f32;
                    let sample_offset = vel * (t_norm - 0.5);

                    let sx = (x as f32 + sample_offset.x * width as f32) as i32;
                    let sy = (y as f32 + sample_offset.y * height as f32) as i32;

                    if sx >= 0 && sx < width as i32 && sy >= 0 && sy < height as i32 {
                        let sample_idx = (sy as u32 * width + sx as u32) as usize;
                        if sample_idx < current.len() {
                            accumulated += current[sample_idx];
                            count += 1;
                        }
                    }
                }

                if count > 0 {
                    let blurred = accumulated / count as f32;
                    output[idx] = current[idx].lerp(blurred, self.blend_factor);
                }
            }
        }

        output
    }

    pub fn set_blend_factor(&mut self, factor: f32) {
        self.blend_factor = factor.clamp(0.0, 1.0);
    }

    pub fn is_enabled(&self) -> bool {
        self.config.temporal_blur && self.config.enabled
    }

    pub fn history_count(&self) -> usize {
        self.history.len()
    }
}

impl Default for TemporalMotionBlur {
    fn default() -> Self {
        Self::new(4, MotionBlurConfig::default())
    }
}

pub struct MotionBlurPipeline {
    camera_blur: CameraMotionBlur,
    object_blur: ObjectMotionBlur,
    temporal_blur: TemporalMotionBlur,
    config: MotionBlurConfig,
}

impl MotionBlurPipeline {
    pub fn new() -> Self {
        let config = MotionBlurConfig::default();
        Self {
            camera_blur: CameraMotionBlur::new(config.clone()),
            object_blur: ObjectMotionBlur::new(config.clone()),
            temporal_blur: TemporalMotionBlur::new(4, config.clone()),
            config,
        }
    }

    pub fn with_config(mut self, config: MotionBlurConfig) -> Self {
        self.config = config.clone();
        self.camera_blur = CameraMotionBlur::new(config.clone());
        self.object_blur = ObjectMotionBlur::new(config.clone());
        self.temporal_blur = TemporalMotionBlur::new(4, config);
        self
    }

    pub fn update_camera(&mut self, dt: f32, view_proj: Mat4) {
        self.camera_blur.update(dt, view_proj);
    }

    pub fn update_object(
        &mut self,
        entity_id: u64,
        position: Vec3,
        rotation: Vec3,
        linear_vel: Vec3,
        angular_vel: Vec3,
    ) {
        self.object_blur
            .update_object(entity_id, position, rotation, linear_vel, angular_vel);
    }

    pub fn update_temporal(&mut self, color: Vec<Vec3>, velocity: Vec<Vec2>, depth: Vec<f32>) {
        self.temporal_blur.push_frame(color, velocity, depth);
    }

    pub fn resolve_frame(
        &self,
        current: &[Vec3],
        screen_velocity: &[Vec2],
        width: u32,
        height: u32,
    ) -> Vec<Vec3> {
        self.temporal_blur
            .resolve(current, screen_velocity, width, height)
    }

    pub fn get_camera_velocity(&self, x: u32, y: u32, depth: f32, width: u32, height: u32) -> Vec2 {
        self.camera_blur
            .get_velocity_at_pixel(Vec2::new(x as f32, y as f32), depth, width, height)
    }

    pub fn combine_velocities(&self, camera_vel: Vec2, object_vel: Vec2) -> Vec2 {
        camera_vel + object_vel
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.config.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    pub fn config(&self) -> &MotionBlurConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut MotionBlurConfig {
        &mut self.config
    }
}

impl Default for MotionBlurPipeline {
    fn default() -> Self {
        Self::new()
    }
}
