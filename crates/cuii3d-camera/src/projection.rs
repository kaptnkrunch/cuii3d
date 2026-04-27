// Rust guideline compliant 2026-02-21

//! Camera projection types — state containers that call L1 math.
//!
//! All math logic lives in cuii3d-math (L1). This module holds state and
//! delegates to pure functions.

use cuii3d_math::geometry::{
    look_at_view, perspective_projection, view_projection as math_vp, orthographic_projection,
};
use cuii3d_math::basic;
use glam::{Mat4, Vec3};

#[derive(Debug, Clone)]
pub struct PerspectiveCamera {
    pub fov_y_rad: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
}

impl PerspectiveCamera {
    pub fn new(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Self {
        Self {
            fov_y_rad,
            aspect,
            near,
            far,
            position: Vec3::new(0.0, 0.0, -10.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
        }
    }

    pub fn view(&self) -> Mat4 {
        look_at_view(self.position, self.target, self.up)
    }

    pub fn projection(&self) -> Mat4 {
        perspective_projection(self.fov_y_rad, self.aspect, self.near, self.far)
    }

    pub fn view_projection(&self, position: Vec3, target: Vec3) -> Mat4 {
        math_vp(self.fov_y_rad, self.aspect, self.near, self.far, position, target, self.up)
    }

    pub fn set_aspect(&mut self, width: f32, height: f32) {
        self.aspect = (width / height).max(f32::EPSILON);
    }
}

#[derive(Debug, Clone)]
pub struct OrthographicCamera {
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    pub top: f32,
    pub near: f32,
    pub far: f32,
}

impl OrthographicCamera {
    pub fn new(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        Self { left, right, bottom, top, near, far }
    }

    pub fn screen_space(width: f32, height: f32) -> Self {
        Self::new(0.0, width, height, 0.0, -1.0, 1.0)
    }

    pub fn projection(&self) -> Mat4 {
        orthographic_projection(self.left, self.right, self.bottom, self.top, self.near, self.far)
    }
}