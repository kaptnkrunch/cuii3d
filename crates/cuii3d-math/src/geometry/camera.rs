//! Camera-specific math functions.

use crate::geometry::input::{FpInput, OrbitInput};
use glam::{Mat4, Quat, Vec3};

pub fn look_at_view(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    Mat4::look_at_rh(eye, center, up)
}

pub fn perspective_projection(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    Mat4::perspective_rh(fov_y_rad, aspect, near, far)
}

pub fn view_projection(
    fov_y_rad: f32,
    aspect: f32,
    near: f32,
    far: f32,
    eye: Vec3,
    center: Vec3,
    up: Vec3,
) -> Mat4 {
    let view = look_at_view(eye, center, up);
    let proj = perspective_projection(fov_y_rad, aspect, near, far);
    proj * view
}

pub fn orthographic_projection(
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    near: f32,
    far: f32,
) -> Mat4 {
    Mat4::orthographic_rh(left, right, bottom, top, near, far)
}

pub fn fp_update(
    position: Vec3,
    yaw: f32,
    pitch: f32,
    move_speed: f32,
    sensitivity: f32,
    input: &FpInput,
) -> (Vec3, Mat4) {
    let speed = if input.sprint { move_speed * 2.0 } else { move_speed };
    let new_pos = position + input.move_delta * speed;

    let forward = fp_forward(yaw, pitch);
    let right = fp_right(forward);

    let view = Mat4::from_rotation_translation(
        Quat::from_rotation_y(-yaw) * Quat::from_rotation_x(-pitch),
        -new_pos,
    );
    (new_pos, view)
}

pub fn fp_forward(yaw: f32, pitch: f32) -> Vec3 {
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    Vec3::new(cos_pitch * sin_yaw, sin_pitch, cos_pitch * cos_yaw).normalize()
}

pub fn fp_right(forward: Vec3) -> Vec3 {
    forward.cross(Vec3::Y).normalize()
}

pub fn orbit_update(
    focus: Vec3,
    radius: f32,
    yaw: f32,
    pitch: f32,
    min_radius: f32,
    max_radius: f32,
    zoom_speed: f32,
    sensitivity: f32,
    input: &OrbitInput,
) -> (Vec3, f32, f32, f32, Mat4) {
    let new_radius = (radius - input.zoom_delta * zoom_speed).clamp(min_radius, max_radius);
    let new_yaw = yaw + input.rotate_delta.x * sensitivity;
    let new_pitch = (pitch + input.rotate_delta.y * sensitivity).clamp(-1.5, 1.5);
    let new_focus = focus + input.pan_delta;

    let eye = orbit_eye_position(focus, new_radius, new_yaw, new_pitch);
    let view = Mat4::look_at_rh(eye, focus, Vec3::Y);

    (new_focus, new_radius, new_yaw, new_pitch, view)
}

pub fn orbit_eye_position(focus: Vec3, radius: f32, yaw: f32, pitch: f32) -> Vec3 {
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    focus
        + Vec3::new(
            radius * cos_pitch * sin_yaw,
            radius * sin_pitch,
            radius * cos_pitch * cos_yaw,
        )
}
