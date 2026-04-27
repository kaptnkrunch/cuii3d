//! Rigid body component for ECS

use rapier3d::prelude::RigidBodyType;

/// Rigid body type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RigidBodyType2 {
    Dynamic,
    Fixed,
    KinematicPositionBased,
    KinematicVelocityBased,
}

impl From<RigidBodyType2> for RigidBodyType {
    fn from(t: RigidBodyType2) -> Self {
        match t {
            RigidBodyType2::Dynamic => RigidBodyType::Dynamic,
            RigidBodyType2::Fixed => RigidBodyType::Fixed,
            RigidBodyType2::KinematicPositionBased => RigidBodyType::KinematicPositionBased,
            RigidBodyType2::KinematicVelocityBased => RigidBodyType::KinematicVelocityBased,
        }
    }
}

/// Rigid body component for ECS entities
#[derive(Debug, Clone)]
pub struct RigidBody {
    pub body_type: RigidBodyType2,
    pub mass: f32,
    pub friction: f32,
    pub restitution: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub ccd_enabled: bool,
}

impl RigidBody {
    pub fn dynamic() -> Self {
        RigidBody {
            body_type: RigidBodyType2::Dynamic,
            mass: 1.0,
            friction: 0.5,
            restitution: 0.3,
            linear_damping: 0.01,
            angular_damping: 0.01,
            ccd_enabled: false,
        }
    }

    pub fn fixed() -> Self {
        RigidBody {
            body_type: RigidBodyType2::Fixed,
            mass: 0.0,
            friction: 0.5,
            restitution: 0.3,
            linear_damping: 0.0,
            angular_damping: 0.0,
            ccd_enabled: false,
        }
    }

    pub fn with_mass(mut self, mass: f32) -> Self {
        self.mass = mass;
        self
    }

    pub fn with_friction(mut self, friction: f32) -> Self {
        self.friction = friction;
        self
    }
}

impl Default for RigidBody {
    fn default() -> Self {
        Self::dynamic()
    }
}
