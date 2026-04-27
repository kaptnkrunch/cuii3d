//! Skeleton hierarchy + animation retargeting
//!
//! A Skeleton defines joint names and parent-child relationships.
//! Retargeting maps source skeleton joints to a target skeleton
//! using T-pose normalisation so clips authored for one rig play on another.

use glam::Mat4;
use std::collections::HashMap;

// ─── Skeleton ─────────────────────────────────────────────────────────────────

/// One bone in the hierarchy.
#[derive(Clone, Debug)]
pub struct Joint {
    pub name:        String,
    /// Parent index, or `None` for root.
    pub parent:      Option<usize>,
    /// Local bind-pose transform (T-pose, relative to parent).
    pub bind_local:  Mat4,
    /// Inverse bind-pose in world space (pre-computed, constant).
    pub inv_bind:    Mat4,
}

/// Full skeleton: ordered flat list of joints where parent index < child index.
#[derive(Clone, Debug)]
pub struct Skeleton {
    pub joints:    Vec<Joint>,
    /// Map from joint name to index for fast lookup.
    name_to_idx:   HashMap<String, usize>,
}

impl Skeleton {
    pub fn new(joints: Vec<Joint>) -> Self {
        let name_to_idx = joints.iter().enumerate()
            .map(|(i, j)| (j.name.clone(), i))
            .collect();
        Self { joints, name_to_idx }
    }

    pub fn joint_count(&self) -> usize { self.joints.len() }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.name_to_idx.get(name).copied()
    }

    /// Compute world-space matrices from local-space pose matrices.
    /// `local_poses[i]` is local to its parent.
    pub fn compute_world_matrices(&self, local_poses: &[Mat4]) -> Vec<Mat4> {
        let n = self.joints.len();
        let mut world = vec![Mat4::IDENTITY; n];
        for i in 0..n {
            world[i] = match self.joints[i].parent {
                None        => local_poses[i],
                Some(p_idx) => world[p_idx] * local_poses[i],
            };
        }
        world
    }

    /// Compute the final skinning matrices: world_joint * inv_bind.
    pub fn skinning_matrices(&self, world_matrices: &[Mat4]) -> Vec<Mat4> {
        world_matrices.iter().enumerate()
            .map(|(i, &w)| w * self.joints[i].inv_bind)
            .collect()
    }

    /// Convert a `Pose` (from the anim state machine) into local Mat4s.
    pub fn pose_to_local_matrices(
        &self,
        pose: &crate::animation::state_machine::Pose,
    ) -> Vec<Mat4> {
        pose.joints.iter().map(|jp| {
            Mat4::from_scale_rotation_translation(jp.scale, jp.rotation, jp.translation)
        }).collect()
    }
}

// ─── Retargeter ───────────────────────────────────────────────────────────────

/// Maps joint indices from a source skeleton to a target skeleton.
#[derive(Debug)]
pub struct RetargetMap {
    /// source_idx → target_idx  (None = no mapping)
    pub mapping: Vec<Option<usize>>,
}

impl RetargetMap {
    /// Build a retarget map by matching joint names.
    /// Source joints without a name match in the target are left unmapped.
    pub fn by_name(source: &Skeleton, target: &Skeleton) -> Self {
        let mapping = source.joints.iter()
            .map(|j| target.find(&j.name))
            .collect();
        Self { mapping }
    }

    /// Build from explicit name-to-name alias table (e.g. Mixamo → custom rig).
    pub fn by_alias(
        source:  &Skeleton,
        target:  &Skeleton,
        aliases: &HashMap<&str, &str>,
    ) -> Self {
        let mapping = source.joints.iter().map(|j| {
            let lookup = aliases.get(j.name.as_str())
                .copied()
                .unwrap_or(j.name.as_str());
            target.find(lookup)
        }).collect();
        Self { mapping }
    }
}

/// Retargets an animation clip from a source skeleton onto a target skeleton.
pub struct Retargeter<'a> {
    pub source:  &'a Skeleton,
    pub target:  &'a Skeleton,
    pub map:     RetargetMap,
}

impl<'a> Retargeter<'a> {
    pub fn new(source: &'a Skeleton, target: &'a Skeleton, map: RetargetMap) -> Self {
        Self { source, target, map }
    }

    /// Retarget a source `Pose` to the target skeleton joint count.
    /// Unmapped joints keep the bind-pose identity.
    pub fn retarget_pose(
        &self,
        src_pose: &crate::animation::state_machine::Pose,
    ) -> crate::animation::state_machine::Pose {
        use crate::animation::state_machine::{JointPose, Pose};

        let n = self.target.joint_count();
        let mut dst = Pose::new(n);

        for (src_idx, dst_idx_opt) in self.map.mapping.iter().enumerate() {
            if let Some(dst_idx) = dst_idx_opt {
                if src_idx < src_pose.joints.len() && *dst_idx < n {
                    let src_jp = &src_pose.joints[src_idx];
                    // T-pose normalisation: cancel source bind and apply target bind
                    let src_bind = self.source.joints[src_idx].bind_local;
                    let tgt_bind = self.target.joints[*dst_idx].bind_local;

                    let (_, src_bind_rot, _) = src_bind.to_scale_rotation_translation();
                    let (_, tgt_bind_rot, _) = tgt_bind.to_scale_rotation_translation();

                    // Normalised rotation: remove source bind, apply target bind
                    let retargeted_rot = tgt_bind_rot * src_bind_rot.inverse() * src_jp.rotation;

                    dst.joints[*dst_idx] = JointPose {
                        translation: src_jp.translation,
                        rotation:    retargeted_rot,
                        scale:       src_jp.scale,
                    };
                }
            }
        }

        dst
    }
}

// ─── Ragdoll blend ────────────────────────────────────────────────────────────

/// Blend ratio between animation pose and physics ragdoll pose (0 = full anim, 1 = full ragdoll).
#[derive(Clone, Debug)]
pub struct RagdollBlend {
    pub blend_factor:  f32,
    pub target_factor: f32,
    pub blend_speed:   f32,
}

impl Default for RagdollBlend {
    fn default() -> Self {
        Self { blend_factor: 0.0, target_factor: 0.0, blend_speed: 5.0 }
    }
}

impl RagdollBlend {
    pub fn update(&mut self, dt: f32) {
        let diff = self.target_factor - self.blend_factor;
        self.blend_factor += diff * (self.blend_speed * dt).min(1.0);
    }

    pub fn blend(
        &self,
        anim_pose:    &crate::animation::state_machine::Pose,
        ragdoll_pose: &crate::animation::state_machine::Pose,
    ) -> crate::animation::state_machine::Pose {
        crate::animation::state_machine::Pose::blend(anim_pose, ragdoll_pose, self.blend_factor)
    }

    pub fn activate(&mut self)   { self.target_factor = 1.0; }
    pub fn deactivate(&mut self) { self.target_factor = 0.0; }
    pub fn is_active(&self) -> bool { self.blend_factor > 0.01 }
}
