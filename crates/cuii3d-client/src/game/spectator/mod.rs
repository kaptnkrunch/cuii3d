//! Spectator mode — free-camera and follow-player spectating.
//!
//! Two sub-modes
//! -------------
//! • `Free`   — WASD/mouse-look free-fly camera, speed scaling with scroll-wheel.
//! • `Follow` — smooth-follow a chosen player's entity; press Next/Prev to cycle targets.
//!
//! The spectator camera outputs a `SpectatorView` every frame: a view matrix and
//! projection params compatible with the existing `RenderLoop`.  The client feeds
//! this directly into the render graph when the local player is dead/spectating.

use cuii3d_world::Entity;
use glam::{Mat4, Quat, Vec2, Vec3};

// ─── Mode ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpectatorSubMode {
    Free,
    Follow,
}

// ─── Spectator camera output ──────────────────────────────────────────────────

/// What the render graph needs to draw a spectator frame.
#[derive(Debug, Clone, Copy)]
pub struct SpectatorView {
    /// Camera world position.
    pub position: Vec3,
    /// View matrix (world → camera space).
    pub view: Mat4,
    /// Vertical FoV in radians.
    pub fov_y_rad: f32,
    /// Near / far clip planes.
    pub near: f32,
    pub far: f32,
    /// Currently followed entity (None = free-cam).
    pub target: Option<Entity>,
}

// ─── SpectatorCamera ──────────────────────────────────────────────────────────

/// Input snapshot handed to `SpectatorCamera::update()` each frame.
#[derive(Debug, Default, Clone)]
pub struct SpectatorInput {
    /// WASD movement in camera-local space (already delta-scaled by dt).
    pub move_delta: Vec3,
    /// Mouse look delta in radians (yaw, pitch).
    pub look_delta: Vec2,
    /// Scroll-wheel notches (positive = faster).
    pub scroll: f32,
    /// Cycle to next target.
    pub next_target: bool,
    /// Cycle to previous target.
    pub prev_target: bool,
    /// Toggle free/follow mode.
    pub toggle_mode: bool,
}

/// Position of a spectatable player, updated each frame from the ECS snapshot.
#[derive(Debug, Clone)]
pub struct TargetInfo {
    pub entity: Entity,
    pub position: Vec3,
    pub forward: Vec3,
}

pub struct SpectatorCamera {
    pub mode: SpectatorSubMode,

    // Free-cam state
    pub position: Vec3,
    pub yaw: f32,        // radians
    pub pitch: f32,      // radians, clamped ±89°
    pub move_speed: f32, // m/s

    // Follow state
    pub target_idx: usize,
    /// Smooth-follow offset in target-local space.
    follow_offset: Vec3,
    /// Smooth position (lerped toward target each frame).
    follow_pos: Vec3,

    // Projection
    pub fov_y_rad: f32,
    pub near: f32,
    pub far: f32,
}

impl SpectatorCamera {
    pub fn new(start_position: Vec3) -> Self {
        Self {
            mode: SpectatorSubMode::Free,
            position: start_position,
            yaw: 0.0,
            pitch: -0.3,
            move_speed: 12.0,
            target_idx: 0,
            follow_offset: Vec3::new(0.0, 2.0, -5.0),
            follow_pos: start_position,
            fov_y_rad: std::f32::consts::FRAC_PI_3, // 60°
            near: 0.1,
            far: 1000.0,
        }
    }

    /// Update the spectator camera from input and current target list.
    ///
    /// `dt` — frame delta in seconds.
    /// `targets` — all spectatable players this frame (may be empty).
    pub fn update(&mut self, input: &SpectatorInput, targets: &[TargetInfo], dt: f32) {
        // ── Mode toggle ────────────────────────────────────────────────────
        if input.toggle_mode {
            self.mode = match self.mode {
                SpectatorSubMode::Free => SpectatorSubMode::Follow,
                SpectatorSubMode::Follow => SpectatorSubMode::Free,
            };
        }

        // ── Scroll → speed ─────────────────────────────────────────────────
        self.move_speed = (self.move_speed + input.scroll * 2.0).clamp(2.0, 80.0);

        match self.mode {
            SpectatorSubMode::Free => self.update_free(input, dt),
            SpectatorSubMode::Follow => self.update_follow(input, targets, dt),
        }
    }

    fn update_free(&mut self, input: &SpectatorInput, dt: f32) {
        const LOOK_SENSITIVITY: f32 = 1.0;
        const PITCH_CLAMP: f32 = std::f32::consts::FRAC_PI_2 - 0.01;

        // Look
        self.yaw -= input.look_delta.x * LOOK_SENSITIVITY;
        self.pitch =
            (self.pitch - input.look_delta.y * LOOK_SENSITIVITY).clamp(-PITCH_CLAMP, PITCH_CLAMP);

        // Orientation
        let rot = self.rotation_quat();
        let right = rot * Vec3::X;
        let up = Vec3::Y;
        let fwd = rot * Vec3::NEG_Z;

        // Movement (camera-local axes)
        let mv = input.move_delta;
        let world_delta = fwd * mv.z + right * mv.x + up * mv.y;
        self.position += world_delta * self.move_speed * dt;
    }

    fn update_follow(&mut self, input: &SpectatorInput, targets: &[TargetInfo], dt: f32) {
        if targets.is_empty() {
            // Fall back to free-cam hover.
            return;
        }

        // Cycle targets.
        if input.next_target {
            self.target_idx = (self.target_idx + 1) % targets.len();
        }
        if input.prev_target && targets.len() > 0 {
            self.target_idx = (self.target_idx + targets.len() - 1) % targets.len();
        }

        self.target_idx = self.target_idx.min(targets.len() - 1);
        let target = &targets[self.target_idx];

        // Compute desired follow position: offset behind + above target.
        let target_fwd = if target.forward.length_squared() > 1e-6 {
            target.forward.normalize()
        } else {
            Vec3::NEG_Z
        };
        let right = target_fwd.cross(Vec3::Y).normalize();
        let desired = target.position
            + target_fwd * self.follow_offset.z  // negative = behind
            + Vec3::Y     * self.follow_offset.y
            + right       * self.follow_offset.x;

        // Smooth position with exponential decay.
        let alpha = 1.0 - (-8.0 * dt).exp();
        self.follow_pos = self.follow_pos.lerp(desired, alpha);
        self.position = self.follow_pos;

        // Point camera at target head.
        let look_dir = (target.position + Vec3::Y * 1.6 - self.position).normalize();
        if look_dir.length_squared() > 1e-6 {
            self.yaw = look_dir.x.atan2(look_dir.z);
            self.pitch = -look_dir.y.asin().clamp(
                -std::f32::consts::FRAC_PI_2 + 0.01,
                std::f32::consts::FRAC_PI_2 - 0.01,
            );
        }
    }

    /// Build the `SpectatorView` to hand to the render graph.
    pub fn view(&self, targets: &[TargetInfo]) -> SpectatorView {
        let rot = self.rotation_quat();
        let fwd = rot * Vec3::NEG_Z;
        let up = rot * Vec3::Y;

        let view = Mat4::look_at_rh(self.position, self.position + fwd, up);

        let target = if self.mode == SpectatorSubMode::Follow && !targets.is_empty() {
            let idx = self.target_idx.min(targets.len() - 1);
            Some(targets[idx].entity)
        } else {
            None
        };

        SpectatorView {
            position: self.position,
            view,
            fov_y_rad: self.fov_y_rad,
            near: self.near,
            far: self.far,
            target,
        }
    }

    // ── Helpers ───────────────────────────────────────────────────────────────

    fn rotation_quat(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }

    /// Switch to follow mode and lock onto a specific entity.
    pub fn follow_entity(&mut self, entity: Entity, targets: &[TargetInfo]) {
        self.mode = SpectatorSubMode::Follow;
        if let Some(idx) = targets.iter().position(|t| t.entity == entity) {
            self.target_idx = idx;
        }
    }

    /// Reset to free-cam hovering above a world position.
    pub fn reset_free(&mut self, position: Vec3) {
        self.mode = SpectatorSubMode::Free;
        self.position = position;
        self.yaw = 0.0;
        self.pitch = -0.4;
    }
}

// ─── SpectatorSystem ──────────────────────────────────────────────────────────

/// Thin wrapper that owns the camera and manages the target list.
pub struct SpectatorSystem {
    pub camera: SpectatorCamera,
    pub active: bool,
    targets: Vec<TargetInfo>,
}

impl SpectatorSystem {
    pub fn new() -> Self {
        Self {
            camera: SpectatorCamera::new(Vec3::new(0.0, 15.0, -20.0)),
            active: false,
            targets: Vec::new(),
        }
    }

    /// Called by game-state when the local player dies.
    pub fn activate(&mut self, last_position: Vec3) {
        if !self.active {
            self.active = true;
            self.camera
                .reset_free(last_position + Vec3::new(0.0, 8.0, 0.0));
            log::info!("[Spectator] Spectator mode activated");
        }
    }

    /// Called when the local player respawns.
    pub fn deactivate(&mut self) {
        self.active = false;
        log::info!("[Spectator] Spectator mode deactivated");
    }

    /// Refresh the list of spectatable players (call each server tick).
    pub fn set_targets(&mut self, targets: Vec<TargetInfo>) {
        self.targets = targets;
    }

    /// Process input and advance the camera.
    pub fn update(&mut self, input: &SpectatorInput, dt: f32) {
        if self.active {
            self.camera.update(input, &self.targets, dt);
        }
    }

    /// Get the current view for the render graph.
    pub fn current_view(&self) -> Option<SpectatorView> {
        if self.active {
            Some(self.camera.view(&self.targets))
        } else {
            None
        }
    }
}

impl Default for SpectatorSystem {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_cam() -> SpectatorCamera {
        SpectatorCamera::new(Vec3::ZERO)
    }

    #[test]
    fn free_cam_moves_forward() {
        let mut cam = make_cam();
        let input = SpectatorInput {
            move_delta: Vec3::new(0.0, 0.0, 1.0),
            ..Default::default()
        };
        let before = cam.position;
        cam.update(&input, &[], 1.0);
        assert!(cam.position.z < before.z, "should move in -Z (forward)");
    }

    #[test]
    fn pitch_clamped() {
        let mut cam = make_cam();
        let input = SpectatorInput {
            look_delta: Vec2::new(0.0, 10.0),
            ..Default::default()
        };
        cam.update(&input, &[], 1.0);
        assert!(cam.pitch.abs() < std::f32::consts::FRAC_PI_2);
    }

    #[test]
    fn toggle_mode() {
        let mut cam = make_cam();
        assert_eq!(cam.mode, SpectatorSubMode::Free);
        let input = SpectatorInput {
            toggle_mode: true,
            ..Default::default()
        };
        cam.update(&input, &[], 0.016);
        assert_eq!(cam.mode, SpectatorSubMode::Follow);
        cam.update(&input, &[], 0.016);
        assert_eq!(cam.mode, SpectatorSubMode::Free);
    }

    #[test]
    fn follow_cycles_targets() {
        let mut cam = make_cam();
        cam.mode = SpectatorSubMode::Follow;

        let targets: Vec<TargetInfo> = (0..3)
            .map(|i| TargetInfo {
                entity: i,
                position: Vec3::new(i as f32 * 10.0, 0.0, 0.0),
                forward: Vec3::NEG_Z,
            })
            .collect();

        assert_eq!(cam.target_idx, 0);
        let next = SpectatorInput {
            next_target: true,
            ..Default::default()
        };
        cam.update(&next, &targets, 0.016);
        assert_eq!(cam.target_idx, 1);
        cam.update(&next, &targets, 0.016);
        assert_eq!(cam.target_idx, 2);
        cam.update(&next, &targets, 0.016);
        assert_eq!(cam.target_idx, 0); // wraps
    }

    #[test]
    fn spectator_system_activate_deactivate() {
        let mut sys = SpectatorSystem::new();
        assert!(!sys.active);
        sys.activate(Vec3::ZERO);
        assert!(sys.active);
        assert!(sys.current_view().is_some());
        sys.deactivate();
        assert!(!sys.active);
        assert!(sys.current_view().is_none());
    }

    #[test]
    fn speed_clamped_by_scroll() {
        let mut cam = make_cam();
        let big_scroll = SpectatorInput {
            scroll: 1000.0,
            ..Default::default()
        };
        cam.update(&big_scroll, &[], 0.016);
        assert!(cam.move_speed <= 80.0);
        let neg_scroll = SpectatorInput {
            scroll: -1000.0,
            ..Default::default()
        };
        cam.update(&neg_scroll, &[], 0.016);
        assert!(cam.move_speed >= 2.0);
    }
}
