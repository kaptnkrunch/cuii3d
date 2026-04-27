//! Phase 5 — Animation System
//!
//! Provides GPU dual-quaternion skinning, FABRIK IK solver,
//! hierarchical animation state machine, skeleton retargeting,
//! and ragdoll blending.
//!
//! # Quick start
//! ```no_run
//! // 1. Build a Skeleton from joint data
//! // 2. Create an AnimController with blend layers
//! // 3. Each frame: controller.update(dt) → Pose
//! // 4. skeleton.pose_to_local_matrices(&pose) → local Mat4s
//! // 5. skeleton.skinning_matrices(&world_mats) → skinning palette
//! // 6. GpuSkinner::dispatch(encoder, queue, &palette, ...)
//! ```

pub mod ik;
pub mod skeleton;
pub mod skinning;
pub mod state_machine;

pub use ik::{FabrikConfig, FabrikSolver, IkJoint, IkResult, JointConstraint, solve_two_bone};
pub use skeleton::{Joint, RagdollBlend, RetargetMap, Retargeter, Skeleton};
pub use skinning::{DualQuat, GpuSkinner, JointPalette, SkinVertex, SkinnedVertex, MAX_JOINTS};
pub use state_machine::{
    AnimClip, AnimController, AnimParams, AnimState, AnimStateMachine,
    BlendLayer, BlendMode, Condition, JointPose, Pose, SpringBone, Transition,
    apply_look_at,
};
