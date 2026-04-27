use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct MovementInput {
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub crouch: bool,
    pub sprint: bool,
}

impl MovementInput {
    pub fn to_velocity(&self, move_speed: f32, sprint_multiplier: f32) -> Vec3 {
        let mut velocity = Vec3::ZERO;

        velocity.z = -self.forward * move_speed;
        velocity.x = self.strafe * move_speed;

        if self.sprint {
            velocity *= sprint_multiplier;
        }

        velocity
    }

    pub fn is_zero(&self) -> bool {
        self.forward == 0.0 && self.strafe == 0.0 && !self.jump && !self.crouch
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActionInput {
    pub attack: bool,
    pub ability: bool,
    pub interact: bool,
    pub reload: bool,
    pub use_item: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputCommand {
    pub seq: u32,
    pub client_time: f64,
    pub tick: u64,
    pub movement: MovementInput,
    pub actions: ActionInput,
    pub look: LookInput,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct LookInput {
    pub pitch: f32,
    pub yaw: f32,
}

impl LookInput {
    pub fn new(pitch: f32, yaw: f32) -> Self {
        Self { pitch, yaw }
    }
}

impl InputCommand {
    pub fn new(
        seq: u32,
        tick: u64,
        movement: MovementInput,
        actions: ActionInput,
        look: LookInput,
    ) -> Self {
        Self {
            seq,
            client_time: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64(),
            tick,
            movement,
            actions,
            look,
        }
    }

    pub fn with_seq(mut self, seq: u32) -> Self {
        self.seq = seq;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityLevel {
    Server,
    Owner,
    Proxy,
}

impl Default for AuthorityLevel {
    fn default() -> Self {
        AuthorityLevel::Server
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmedState {
    pub seq: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub tick: u64,
    pub timestamp: f64,
}

impl ConfirmedState {
    pub fn new(seq: u32, tick: u64, position: Vec3, velocity: Vec3) -> Self {
        Self {
            seq,
            tick,
            position,
            velocity,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64(),
        }
    }
}
