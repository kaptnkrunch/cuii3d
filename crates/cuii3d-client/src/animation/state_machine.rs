//! Hierarchical Animation State Machine + Blending Tree
//!
//! Features:
//! - Named states with entry/exit transitions
//! - Additive, override, and masked blend layers
//! - Transition crossfade with configurable duration
//! - Condition-driven triggers (bool, float threshold, event)
//! - Procedural look-at and spring-bone secondary motion

use glam::{Quat, Vec3};
use std::collections::HashMap;

// ─── Pose ─────────────────────────────────────────────────────────────────────

/// Per-joint pose sample.
#[derive(Clone, Debug)]
pub struct JointPose {
    pub translation: Vec3,
    pub rotation:    Quat,
    pub scale:       Vec3,
}

impl JointPose {
    pub fn identity() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation:    Quat::IDENTITY,
            scale:       Vec3::ONE,
        }
    }

    /// Linear blend between two poses.
    pub fn blend(a: &JointPose, b: &JointPose, t: f32) -> JointPose {
        JointPose {
            translation: a.translation.lerp(b.translation, t),
            rotation:    a.rotation.slerp(b.rotation, t),
            scale:       a.scale.lerp(b.scale, t),
        }
    }

    /// Additive blend: apply `b` on top of `a`.
    pub fn additive(base: &JointPose, add: &JointPose, weight: f32) -> JointPose {
        JointPose {
            translation: base.translation + add.translation * weight,
            rotation:    base.rotation * Quat::IDENTITY.slerp(add.rotation, weight),
            scale:       base.scale + (add.scale - Vec3::ONE) * weight,
        }
    }
}

/// Full-skeleton pose.
#[derive(Clone, Debug)]
pub struct Pose {
    pub joints: Vec<JointPose>,
}

impl Pose {
    pub fn new(joint_count: usize) -> Self {
        Self { joints: vec![JointPose::identity(); joint_count] }
    }

    pub fn blend(a: &Pose, b: &Pose, t: f32) -> Pose {
        assert_eq!(a.joints.len(), b.joints.len());
        Pose {
            joints: a.joints.iter().zip(&b.joints)
                .map(|(ja, jb)| JointPose::blend(ja, jb, t))
                .collect(),
        }
    }

    pub fn additive(base: &Pose, add: &Pose, weight: f32, mask: &[f32]) -> Pose {
        assert_eq!(base.joints.len(), add.joints.len());
        Pose {
            joints: base.joints.iter().zip(&add.joints).enumerate()
                .map(|(i, (jb, ja))| {
                    let w = weight * mask.get(i).copied().unwrap_or(1.0);
                    JointPose::additive(jb, ja, w)
                })
                .collect(),
        }
    }
}

// ─── Animation Clip ───────────────────────────────────────────────────────────

/// A single animation clip: named keyframe sequences per joint.
#[derive(Clone, Debug)]
pub struct AnimClip {
    pub name:     String,
    pub duration: f32,
    pub looping:  bool,
    /// keyframes[joint_idx] → Vec<(time, JointPose)>
    pub keyframes: Vec<Vec<(f32, JointPose)>>,
}

impl AnimClip {
    /// Sample the clip at `time`, returning a full Pose.
    pub fn sample(&self, time: f32) -> Pose {
        let t = if self.looping {
            time % self.duration
        } else {
            time.clamp(0.0, self.duration)
        };

        let joints: Vec<JointPose> = self.keyframes.iter().map(|kfs| {
            if kfs.is_empty() { return JointPose::identity(); }
            if kfs.len() == 1 { return kfs[0].1.clone(); }

            // Find surrounding keyframes
            let idx = kfs.partition_point(|(kt, _)| *kt <= t);
            if idx == 0 { return kfs[0].1.clone(); }
            if idx >= kfs.len() { return kfs.last().unwrap().1.clone(); }

            let (t0, ref p0) = kfs[idx - 1];
            let (t1, ref p1) = kfs[idx];
            let alpha = if (t1 - t0).abs() < 1e-6 { 0.0 } else { (t - t0) / (t1 - t0) };
            JointPose::blend(p0, p1, alpha)
        }).collect();

        Pose { joints }
    }
}

// ─── Transition ───────────────────────────────────────────────────────────────

/// Trigger condition for state transitions.
#[derive(Clone, Debug)]
pub enum Condition {
    Always,
    BoolParam { name: String, value: bool },
    FloatAbove { name: String, threshold: f32 },
    FloatBelow { name: String, threshold: f32 },
    Event { name: String },
}

/// A directed edge in the state graph.
#[derive(Clone, Debug)]
pub struct Transition {
    pub from:          String,
    pub to:            String,
    pub condition:     Condition,
    pub duration:      f32,
    pub has_exit_time: bool,
    pub exit_time:     f32,
}

// ─── AnimState ────────────────────────────────────────────────────────────────

/// One node in the state machine.
#[derive(Clone, Debug)]
pub struct AnimState {
    pub name:  String,
    pub clip:  Option<AnimClip>,
    pub speed: f32,
}

impl AnimState {
    pub fn new(name: impl Into<String>, clip: Option<AnimClip>) -> Self {
        Self { name: name.into(), clip, speed: 1.0 }
    }
}

// ─── State Machine ────────────────────────────────────────────────────────────

/// Parameters used to evaluate conditions.
#[derive(Default, Debug, Clone)]
pub struct AnimParams {
    pub bools:  HashMap<String, bool>,
    pub floats: HashMap<String, f32>,
    pub events: Vec<String>,
}

impl AnimParams {
    pub fn set_bool(&mut self, name: &str, v: bool)  { self.bools.insert(name.into(), v); }
    pub fn set_float(&mut self, name: &str, v: f32)  { self.floats.insert(name.into(), v); }
    pub fn trigger(&mut self, name: &str)            { self.events.push(name.into()); }
}

struct ActiveTransition {
    to_state: String,
    progress: f32,   // 0..1
    duration: f32,
}

/// Hierarchical animation state machine.
pub struct AnimStateMachine {
    states:      HashMap<String, AnimState>,
    transitions: Vec<Transition>,

    current:     String,
    time:        f32,
    blend_from:  Option<(String, f32)>,  // (state, time) of the source during crossfade
    active_xfade: Option<ActiveTransition>,
    pub params:  AnimParams,

    joint_count: usize,
}

impl AnimStateMachine {
    pub fn new(entry_state: &str, joint_count: usize) -> Self {
        let mut sm = Self {
            states:       HashMap::new(),
            transitions:  Vec::new(),
            current:      entry_state.to_string(),
            time:         0.0,
            blend_from:   None,
            active_xfade: None,
            params:       AnimParams::default(),
            joint_count,
        };
        // Ensure entry state exists
        sm.states.insert(entry_state.to_string(), AnimState::new(entry_state, None));
        sm
    }

    pub fn add_state(&mut self, state: AnimState) {
        self.states.insert(state.name.clone(), state);
    }

    pub fn add_transition(&mut self, t: Transition) {
        self.transitions.push(t);
    }

    /// Advance the state machine by `dt` seconds, return the evaluated pose.
    pub fn update(&mut self, dt: f32) -> Pose {
        // Advance crossfade
        if let Some(ref mut xf) = self.active_xfade {
            xf.progress += dt / xf.duration;
            if xf.progress >= 1.0 {
                self.current = xf.to_state.clone();
                self.time    = 0.0;
                self.blend_from  = None;
                self.active_xfade = None;
            }
        }

        // Advance current state time
        let speed = self.states.get(&self.current).map(|s| s.speed).unwrap_or(1.0);
        self.time += dt * speed;

        // Check transitions
        let mut triggered: Option<(String, f32)> = None;
        for trans in &self.transitions {
            if trans.from != self.current { continue; }
            if self.active_xfade.is_some() { continue; }
            let cond_met = match &trans.condition {
                Condition::Always => true,
                Condition::BoolParam { name, value } =>
                    self.params.bools.get(name).copied().unwrap_or(false) == *value,
                Condition::FloatAbove { name, threshold } =>
                    self.params.floats.get(name).copied().unwrap_or(0.0) > *threshold,
                Condition::FloatBelow { name, threshold } =>
                    self.params.floats.get(name).copied().unwrap_or(0.0) < *threshold,
                Condition::Event { name } =>
                    self.params.events.contains(name),
            };
            if cond_met {
                triggered = Some((trans.to.clone(), trans.duration));
                break;
            }
        }
        self.params.events.clear();

        if let Some((to, dur)) = triggered {
            self.blend_from   = Some((self.current.clone(), self.time));
            self.active_xfade = Some(ActiveTransition { to_state: to, progress: 0.0, duration: dur.max(0.0001) });
        }

        self.evaluate_pose()
    }

    fn evaluate_pose(&self) -> Pose {
        let current_pose = self.sample_state(&self.current, self.time);

        if let (Some(xf), Some((from_state, from_time))) = (&self.active_xfade, &self.blend_from) {
            let from_pose = self.sample_state(from_state, *from_time);
            Pose::blend(&from_pose, &current_pose, xf.progress)
        } else {
            current_pose
        }
    }

    fn sample_state(&self, state: &str, time: f32) -> Pose {
        match self.states.get(state).and_then(|s| s.clip.as_ref()) {
            Some(clip) => clip.sample(time),
            None       => Pose::new(self.joint_count),
        }
    }

    pub fn set_state_direct(&mut self, name: &str) {
        if self.states.contains_key(name) {
            self.current = name.to_string();
            self.time    = 0.0;
            self.blend_from   = None;
            self.active_xfade = None;
        }
    }

    pub fn current_state(&self) -> &str { &self.current }
    pub fn current_time(&self)  -> f32  { self.time }
}

// ─── Blend Layer ─────────────────────────────────────────────────────────────

/// How a layer blends onto the pose below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BlendMode {
    Override,
    Additive,
}

/// A layer in a multi-layer blending stack.
pub struct BlendLayer {
    pub name:     String,
    pub weight:   f32,
    pub mode:     BlendMode,
    /// Per-joint mask weights [0..1]. If empty, all joints are fully masked in.
    pub mask:     Vec<f32>,
    pub machine:  AnimStateMachine,
}

impl BlendLayer {
    pub fn new(name: impl Into<String>, joint_count: usize, entry_state: &str) -> Self {
        Self {
            name:    name.into(),
            weight:  1.0,
            mode:    BlendMode::Override,
            mask:    Vec::new(),
            machine: AnimStateMachine::new(entry_state, joint_count),
        }
    }
}

/// Full layered animation controller.  Maintains an ordered stack of layers.
pub struct AnimController {
    pub layers:      Vec<BlendLayer>,
    pub joint_count: usize,
}

impl AnimController {
    pub fn new(joint_count: usize) -> Self {
        Self { layers: Vec::new(), joint_count }
    }

    pub fn add_layer(&mut self, layer: BlendLayer) {
        self.layers.push(layer);
    }

    /// Update all layers and composite final pose.
    pub fn update(&mut self, dt: f32) -> Pose {
        let mut result = Pose::new(self.joint_count);
        for layer in &mut self.layers {
            let pose = layer.machine.update(dt);
            result = match layer.mode {
                BlendMode::Override => Pose::blend(&result, &pose, layer.weight),
                BlendMode::Additive => Pose::additive(&result, &pose, layer.weight, &layer.mask),
            };
        }
        result
    }
}

// ─── Procedural look-at ───────────────────────────────────────────────────────

/// Apply a look-at rotation to a single joint (e.g. head tracking).
pub fn apply_look_at(
    base_pose:     &mut Pose,
    joint_idx:     usize,
    look_target:   Vec3,
    joint_world:   Vec3,
    forward_axis:  Vec3,
    weight:        f32,
) {
    let to_target = (look_target - joint_world).normalize_or_zero();
    let desired   = Quat::from_rotation_arc(forward_axis, to_target);
    let joint     = &mut base_pose.joints[joint_idx];
    joint.rotation = joint.rotation.slerp(desired, weight);
}

// ─── Spring bone ─────────────────────────────────────────────────────────────

/// Simple spring-damper for secondary motion (hair, coat tails, tails).
pub struct SpringBone {
    pub stiffness:  f32,
    pub damping:    f32,
    velocity:       Vec3,
    pub position:   Vec3,
}

impl SpringBone {
    pub fn new(initial_position: Vec3, stiffness: f32, damping: f32) -> Self {
        Self { stiffness, damping, velocity: Vec3::ZERO, position: initial_position }
    }

    /// Update spring toward `target` and return the new position.
    pub fn update(&mut self, target: Vec3, dt: f32) -> Vec3 {
        let spring_force  = (target - self.position) * self.stiffness;
        let damping_force = self.velocity * self.damping;
        let acc           = spring_force - damping_force;
        self.velocity    += acc * dt;
        self.position    += self.velocity * dt;
        self.position
    }
}
