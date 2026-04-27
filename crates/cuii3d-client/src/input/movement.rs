//! Movement system - bridges input to velocity, velocity to position/rotation
//!
//! Pipeline:
//!   InputComponent → MovementSystem → Velocity → PhysicsSystem → Transform

use glam::{Quat, Vec3};
use cuii3d_world::Entity;
use cuii3d_world::World;

use crate::input::{InputComponent, InputState};

/// Movement settings for an entity
#[derive(Debug, Clone, Copy)]
pub struct MovementSettings {
    /// Base movement speed (units per second)
    pub move_speed: f32,
    /// Sprint multiplier
    pub sprint_multiplier: f32,
    /// Jump velocity (units per second)
    pub jump_velocity: f32,
    /// Mouse sensitivity (radians per pixel)
    pub mouse_sensitivity: f32,
    /// Mouse Y inversion
    pub invert_mouse_y: bool,
    /// Gravity (units per second squared)
    pub gravity: f32,
    /// Damping factor (0 = no damping, 1 = instant stop)
    pub damping: f32,
    /// Is this entity grounded?
    pub grounded: bool,
}

impl Default for MovementSettings {
    fn default() -> Self {
        Self {
            move_speed: 8.0,
            sprint_multiplier: 1.8,
            jump_velocity: 8.0,
            mouse_sensitivity: 0.002,
            invert_mouse_y: false,
            gravity: -20.0,
            damping: 0.85,
            grounded: true,
        }
    }
}

/// View angles for camera/aim control
#[derive(Debug, Clone, Copy)]
pub struct ViewAngles {
    /// Horizontal angle (yaw) in radians
    pub yaw: f32,
    /// Vertical angle (pitch) in radians
    pub pitch: f32,
    /// Roll (usually 0 for FPS)
    pub roll: f32,
}

impl Default for ViewAngles {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
        }
    }
}

impl ViewAngles {
    /// Convert to quaternion rotation
    pub fn to_quat(&self) -> Quat {
        Quat::from_euler(glam::EulerRot::YXZ, self.yaw, self.pitch, self.roll)
    }

    /// Get forward direction vector
    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            -self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        )
        .normalize()
    }

    /// Get right direction vector
    pub fn right(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin()).normalize()
    }

    /// Clamp pitch to prevent gimbal lock
    pub fn clamp_pitch(&mut self) {
        let limit = std::f32::consts::FRAC_PI_2 - 0.01;
        self.pitch = self.pitch.clamp(-limit, limit);
    }
}

/// Movement system - processes input and updates velocity/view angles
pub struct MovementSystem {
    settings: MovementSettings,
}

impl MovementSystem {
    pub fn new() -> Self {
        Self {
            settings: MovementSettings::default(),
        }
    }

    pub fn with_settings(settings: MovementSettings) -> Self {
        Self { settings }
    }

    /// Get mutable settings
    pub fn settings_mut(&mut self) -> &mut MovementSettings {
        &mut self.settings
    }

    /// Process input → velocity for a single entity
    pub fn process_input(
        &self,
        input: &InputComponent,
        view_angles: &mut ViewAngles,
        velocity: &mut Velocity,
        input_state: &InputState,
        _transform: &cuii3d_render::Transform,
        dt: f32,
    ) {
        // ─── Movement Direction ──────────────────────────────────
        let forward = view_angles.forward();
        let right = view_angles.right();

        // Flatten forward for ground movement (ignore pitch)
        let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        let flat_right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

        let mut move_dir = Vec3::ZERO;

        if input.move_forward {
            move_dir += flat_forward;
        }
        if input.move_backward {
            move_dir -= flat_forward;
        }
        if input.move_left {
            move_dir -= flat_right;
        }
        if input.move_right {
            move_dir += flat_right;
        }

        // Normalize and apply speed
        if move_dir.length_squared() > 0.0 {
            move_dir = move_dir.normalize();
            let speed = if input.sprint {
                self.settings.move_speed * self.settings.sprint_multiplier
            } else {
                self.settings.move_speed
            };
            velocity.linear[0] = move_dir.x * speed;
            velocity.linear[2] = move_dir.z * speed;
        } else {
            // Apply damping when no input
            velocity.linear[0] *= self.settings.damping;
            velocity.linear[2] *= self.settings.damping;
        }

        // ─── Jump ────────────────────────────────────────────────
        if input.jump && self.settings.grounded {
            velocity.linear[1] = self.settings.jump_velocity;
        }

        // ─── Gravity ─────────────────────────────────────────────
        if !self.settings.grounded {
            velocity.linear[1] += self.settings.gravity * dt;
        }

        // ─── Mouse Look (View Angles) ────────────────────────────
        let (mouse_x, mouse_y) = input_state.mouse_delta;
        let sensitivity = self.settings.mouse_sensitivity;

        view_angles.yaw += mouse_x * sensitivity;
        let pitch_delta = if self.settings.invert_mouse_y {
            -mouse_y * sensitivity
        } else {
            mouse_y * sensitivity
        };
        view_angles.pitch += pitch_delta;
        view_angles.clamp_pitch();

        // Normalize yaw to [-PI, PI]
        view_angles.yaw = view_angles.yaw.rem_euclid(std::f32::consts::TAU);
        if view_angles.yaw > std::f32::consts::PI {
            view_angles.yaw -= std::f32::consts::TAU;
        }
    }

    /// Apply velocity to transform (position + rotation)
    pub fn apply_velocity(
        &self,
        velocity: &Velocity,
        transform: &mut cuii3d_render::Transform,
        view_angles: &ViewAngles,
        dt: f32,
    ) {
        // Update position from velocity
        let current_pos = Vec3::from(transform.position);
        let new_pos = current_pos + glam::Vec3::from(velocity.linear) * dt;
        transform.position = new_pos.into();

        // Update rotation from view angles
        transform.rotation = view_angles.to_quat().into();
    }

    /// Full update: input → velocity → transform
    pub fn update(
        &self,
        input: &InputComponent,
        view_angles: &mut ViewAngles,
        velocity: &mut Velocity,
        transform: &mut cuii3d_render::Transform,
        input_state: &InputState,
        dt: f32,
    ) {
        self.process_input(input, view_angles, velocity, input_state, transform, dt);
        self.apply_velocity(velocity, transform, view_angles, dt);
    }
}

impl Default for MovementSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Velocity component (re-export from shared types for convenience)
pub use cuii3d_physics::Velocity;

/// Input-to-velocity system for batch processing
pub struct InputVelocitySystem {
    movement: MovementSystem,
}

impl InputVelocitySystem {
    pub fn new() -> Self {
        Self {
            movement: MovementSystem::new(),
        }
    }

    pub fn with_settings(settings: MovementSettings) -> Self {
        Self {
            movement: MovementSystem::with_settings(settings),
        }
    }

    /// Process all entities with InputComponent + Velocity + Transform
    ///
    /// Uses a two-pass approach to avoid borrow checker issues:
    /// Pass 1: Read input + current state, compute new velocity/view angles
    /// Pass 2: Apply velocity to transform
    pub fn update(&self, world: &mut World, input_state: &InputState, dt: f32) {
        let entities: Vec<Entity> = world.entities().to_vec();

        // Pass 1: Compute new velocities from input
        let mut updates: Vec<(Entity, Velocity, ViewAngles)> = Vec::new();

        for entity in &entities {
            let has_input = world.get::<InputComponent>(*entity).is_some();
            let has_velocity = world.get::<Velocity>(*entity).is_some();
            let has_transform = world
                .get::<cuii3d_render::Transform>(*entity)
                .is_some();

            if has_input && has_velocity && has_transform {
                     if let (Some(input), Some(velocity), Some(transform)) = (
                         world.get::<InputComponent>(*entity),
                         world.get::<Velocity>(*entity),
                         world.get::<cuii3d_render::Transform>(*entity),
                     ) {
                         let rotation_quat = Quat::from_array(transform.rotation);
                         let euler = rotation_quat.to_euler(glam::EulerRot::YXZ);
                         let mut view_angles = ViewAngles {
                             yaw: euler.0,
                             pitch: euler.1,
                             roll: euler.2,
                         };

                    let mut new_velocity = *velocity;
                    self.movement.process_input(
                        input,
                        &mut view_angles,
                        &mut new_velocity,
                        input_state,
                        transform,
                        dt,
                    );

                    updates.push((*entity, new_velocity, view_angles));
                }
            }
        }

        // Pass 2: Apply velocity to transform
        for (entity, velocity, view_angles) in updates {
            if let Some(mut transform) =
                world.get_mut::<cuii3d_render::Transform>(entity)
            {
                self.movement
                    .apply_velocity(&velocity, &mut transform, &view_angles, dt);
            }
            if let Some(vel_comp) = world.get_mut::<Velocity>(entity) {
                *vel_comp = velocity;
            }
        }
    }
}

impl Default for InputVelocitySystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Camera controller for free-look and orbit modes
#[derive(Debug, Clone, Copy)]
pub enum CameraMode {
    /// First-person: camera at entity position, mouse controls view
    FirstPerson,
    /// Third-person: camera behind entity, mouse orbits around
    ThirdPerson,
    /// Free camera: no entity attachment, WASD moves camera
    FreeCamera,
    /// Orbit: camera orbits around a target point
    Orbit,
}

/// Camera controller state
pub struct CameraController {
    pub mode: CameraMode,
    pub view_angles: ViewAngles,
    pub orbit_distance: f32,
    pub orbit_target: Vec3,
    pub min_distance: f32,
    pub max_distance: f32,
}

impl CameraController {
    pub fn new(mode: CameraMode) -> Self {
        Self {
            mode,
            view_angles: ViewAngles::default(),
            orbit_distance: 5.0,
            orbit_target: Vec3::ZERO,
            min_distance: 1.0,
            max_distance: 50.0,
        }
    }

    /// Update camera from input
    pub fn update(&mut self, input_state: &InputState, _dt: f32) {
        // Mouse look
        let (mouse_x, mouse_y) = input_state.mouse_delta;
        let sensitivity = 0.002;

        self.view_angles.yaw += mouse_x * sensitivity;
        self.view_angles.pitch -= mouse_y * sensitivity;
        self.view_angles.clamp_pitch();

        // Scroll to zoom (orbit mode)
        if input_state.scroll_delta != 0.0 {
            self.orbit_distance -= input_state.scroll_delta * 0.5;
            self.orbit_distance = self
                .orbit_distance
                .clamp(self.min_distance, self.max_distance);
        }
    }

    /// Get camera position for current mode
    pub fn camera_position(&self, entity_position: Vec3) -> Vec3 {
        match self.mode {
            CameraMode::FirstPerson => entity_position,
            CameraMode::ThirdPerson => {
                let forward = self.view_angles.forward();
                entity_position - forward * self.orbit_distance + Vec3::new(0.0, 2.0, 0.0)
            }
            CameraMode::FreeCamera => entity_position,
            CameraMode::Orbit => {
                let forward = self.view_angles.forward();
                self.orbit_target - forward * self.orbit_distance
            }
        }
    }

    /// Get camera rotation
    pub fn camera_rotation(&self) -> Quat {
        self.view_angles.to_quat()
    }
}
