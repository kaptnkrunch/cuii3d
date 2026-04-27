// Rust guideline compliant 2026-02-21

//! Camera controllers — state containers that call L1 math.
//!
//! All math logic lives in cuii3d-math (L1). This module holds state and
//! delegates to pure functions.

use cuii3d_math::geometry::camera::{
    fp_update, fp_forward, fp_right, orbit_update, orbit_eye_position,
};
use cuii3d_math::geometry::input::{FpInput, OrbitInput};
use cuii3d_math::basic;
use glam::{Mat4, Vec3};

#[derive(Debug, Clone)]
pub struct FpController {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub move_speed: f32,
    pub sensitivity: f32,
}

impl FpController {
    pub fn new(start_position: Vec3) -> Self {
        Self {
            position: start_position,
            yaw: 0.0,
            pitch: 0.0,
            move_speed: 6.0,
            sensitivity: 0.002,
        }
    }

    pub fn update(&mut self, input: &FpInput) -> Mat4 {
        let (pos, view) = fp_update(
            self.position,
            self.yaw,
            self.pitch,
            self.move_speed,
            self.sensitivity,
            input,
        );
        self.position = pos;
        self.yaw = self.yaw + (input.look_delta.x * self.sensitivity);
        self.pitch = self.pitch + (input.look_delta.y * self.sensitivity);
        view
    }

    pub fn forward(&self) -> Vec3 {
        fp_forward(self.yaw, self.pitch)
    }

    pub fn right(&self) -> Vec3 {
        fp_right(self.forward())
    }
}

#[derive(Debug, Clone)]
pub struct OrbitController {
    pub focus: Vec3,
    pub radius: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub min_radius: f32,
    pub max_radius: f32,
    pub zoom_speed: f32,
    pub sensitivity: f32,
    pub pan_speed: f32,
}

impl OrbitController {
    pub fn new(focus: Vec3, radius: f32) -> Self {
        Self {
            focus,
            radius: radius.max(0.5),
            yaw: 0.0,
            pitch: 20_f32.to_radians(),
            min_radius: 0.5,
            max_radius: 1_000.0,
            zoom_speed: 0.1,
            sensitivity: 0.005,
            pan_speed: 0.01,
        }
    }

    pub fn update(&mut self, input: &OrbitInput) -> Mat4 {
        let (focus, radius, yaw, pitch, view) = orbit_update(
            self.focus,
            self.radius,
            self.yaw,
            self.pitch,
            self.min_radius,
            self.max_radius,
            self.zoom_speed,
            self.sensitivity,
            input,
        );
        self.focus = focus;
        self.radius = radius;
        self.yaw = yaw;
        self.pitch = pitch;
        view
    }

    pub fn eye_position(&self) -> Vec3 {
        orbit_eye_position(self.focus, self.radius, self.yaw, self.pitch)
    }
}