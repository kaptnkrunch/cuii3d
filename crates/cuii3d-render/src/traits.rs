//! Render and Animation simulation traits.

use cuii3d_math::sdf::scene::MapSdfScene;
use cuii3d_common::animation_types::{AnimationState, AnimationController};

pub trait SdfSimulationService: Send + Sync {
    fn tick(&self, scene: &mut MapSdfScene, time: f32);
}

pub trait AnimationSimulationService: Send + Sync {
    fn update_state(&self, state: &mut AnimationState, dt: f32);
    fn update_controller(&self, controller: &mut AnimationController, dt: f32);
}
