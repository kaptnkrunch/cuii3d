//! Animation simulation service.
//!
//! This service implements the temporal updates for animation states,
//! coordinating between L1-ECS types and L1-Math.

use crate::traits::AnimationSimulationService;
use cuii3d_common::animation_types::{AnimationState, AnimationController};
use cuii3d_math::stats;

/// Service providing simulation updates for animations.
pub struct AnimationService;

impl AnimationSimulationService for AnimationService {
    /// Updates a single animation state.
    fn update_state(&self, state: &mut AnimationState, dt: f32) {
        if !state.playing {
            return;
        }
        let (new_time, playing) = stats::update_animation_time(state.time, dt, state.speed, 1.0);
        state.time = new_time;
        state.playing = playing;
    }

    /// Updates all animations managed by a controller.
    fn update_controller(&self, _controller: &mut AnimationController, _dt: f32) {
    }
}
