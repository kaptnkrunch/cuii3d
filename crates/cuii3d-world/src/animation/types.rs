//! Animation type definitions for the Cuii3D engine.

use serde::{Deserialize, Serialize};

/// Metadata for a specific animation clip.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationClip {
    pub name: String,
    pub duration: f32,
    pub looping: bool,
}

/// Current playback state of a single animation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationState {
    pub clip: AnimationClip,
    pub time: f32,
    pub speed: f32,
    pub playing: bool,
}

/// Controller managing multiple simultaneous animation states.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationController {
    pub states: Vec<AnimationState>,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self {
            clip: AnimationClip {
                name: "default".into(),
                duration: 1.0,
                looping: true,
            },
            time: 0.0,
            speed: 1.0,
            playing: false,
        }
    }
}

impl Default for AnimationController {
    fn default() -> Self {
        Self {
            states: Vec::new(),
        }
    }
}
