//! Animation type definitions for the Cuii3D engine.

/// Metadata for a specific animation clip.
#[derive(Debug, Clone, Copy)]
pub struct AnimationClip {
    pub duration: f32,
    pub looping: bool,
}

/// Current playback state of a single animation.
#[derive(Debug, Clone, Copy)]
pub struct AnimationState {
    pub clip_id: u32,
    pub time: f32,
    pub speed: f32,
    pub playing: bool,
}

/// Controller managing multiple simultaneous animation states.
#[derive(Debug, Clone, Copy)]
pub struct AnimationController {
    pub state_count: u32,
}
