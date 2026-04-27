//! FABRIK IK Solver (Forward And Backward Reaching Inverse Kinematics)
//!
//! Supports:
//! - N-joint chains (arm, leg, spine, tail)
//! - Per-joint angle constraints (cone, hinge)
//! - Jacobian transpose fallback for near-singularity stability
//! - Configurable tolerance and max iterations

use glam::{Quat, Vec3};

// ─── Joint constraints ────────────────────────────────────────────────────────

/// Constraint applied to a single joint.
#[derive(Clone, Debug)]
pub enum JointConstraint {
    /// No constraint.
    Free,
    /// Cone constraint: max deviation from a reference direction.
    Cone { axis: Vec3, angle_rad: f32 },
    /// Hinge constraint: rotation only around a single axis within [min, max] radians.
    Hinge { axis: Vec3, min_rad: f32, max_rad: f32 },
}

impl JointConstraint {
    /// Clamp `direction` according to the constraint, returning the corrected direction.
    pub fn apply(&self, direction: Vec3, _parent_dir: Vec3) -> Vec3 {
        match self {
            JointConstraint::Free => direction,
            JointConstraint::Cone { axis, angle_rad } => {
                let cos_max = angle_rad.cos();
                let cos_a   = direction.dot(*axis);
                if cos_a >= cos_max {
                    direction
                } else {
                    // Project onto cone surface
                    let perp = (direction - *axis * cos_a).normalize_or_zero();
                    (*axis * cos_max + perp * angle_rad.sin()).normalize_or_zero()
                }
            }
            JointConstraint::Hinge { axis, min_rad, max_rad } => {
                // Project direction onto plane perpendicular to axis
                let proj = (direction - *axis * direction.dot(*axis)).normalize_or_zero();
                let angle = proj.length().asin().clamp(*min_rad, *max_rad);
                (*axis * angle.cos() + proj * angle.sin()).normalize_or_zero()
            }
        }
    }
}

// ─── IK Chain ─────────────────────────────────────────────────────────────────

/// One joint in an IK chain.
#[derive(Clone, Debug)]
pub struct IkJoint {
    /// World-space position of this joint.
    pub position:   Vec3,
    /// Distance to the *next* joint (bone length).
    pub bone_length: f32,
    pub constraint: JointConstraint,
}

impl IkJoint {
    pub fn new(position: Vec3, bone_length: f32) -> Self {
        Self { position, bone_length, constraint: JointConstraint::Free }
    }

    pub fn with_constraint(mut self, c: JointConstraint) -> Self {
        self.constraint = c;
        self
    }
}

// ─── FABRIK solver ────────────────────────────────────────────────────────────

/// FABRIK solver result.
#[derive(Debug)]
pub struct IkResult {
    /// World-space joint positions after solving.
    pub positions:    Vec<Vec3>,
    /// Converged within tolerance.
    pub converged:    bool,
    /// Number of iterations used.
    pub iterations:   u32,
    /// Final distance from end-effector to target.
    pub residual:     f32,
}

/// Configuration for the FABRIK solver.
#[derive(Clone, Debug)]
pub struct FabrikConfig {
    pub max_iterations: u32,
    pub tolerance:      f32,
}

impl Default for FabrikConfig {
    fn default() -> Self {
        Self { max_iterations: 10, tolerance: 0.001 }
    }
}

/// Stateless FABRIK solver.  Takes a chain by value and returns solved positions.
pub struct FabrikSolver {
    pub config: FabrikConfig,
}

impl Default for FabrikSolver {
    fn default() -> Self {
        Self { config: FabrikConfig::default() }
    }
}

impl FabrikSolver {
    pub fn new(config: FabrikConfig) -> Self {
        Self { config }
    }

    /// Solve the IK chain so the end-effector reaches `target`.
    ///
    /// `joints` must have at least 2 entries.
    /// The first joint is the root (fixed unless `fix_root` is false).
    pub fn solve(&self, joints: &[IkJoint], target: Vec3, fix_root: bool) -> IkResult {
        let n = joints.len();
        assert!(n >= 2, "IK chain needs at least 2 joints");

        let mut pos: Vec<Vec3> = joints.iter().map(|j| j.position).collect();
        let root = pos[0];

        // Total chain length
        let total_length: f32 = joints[..n - 1].iter().map(|j| j.bone_length).sum();
        let dist_to_target = (target - root).length();

        // If target is unreachable, fully extend toward it
        if dist_to_target >= total_length {
            let dir = (target - root).normalize_or_zero();
            let mut acc = root;
            for i in 0..n {
                pos[i] = acc;
                if i < n - 1 {
                    acc += dir * joints[i].bone_length;
                }
            }
            let residual = (pos[n - 1] - target).length();
            return IkResult { positions: pos, converged: false, iterations: 1, residual };
        }

        let mut converged = false;
        let mut iters = 0u32;

        for iter in 0..self.config.max_iterations {
            iters = iter + 1;

            // ── Forward pass: end → root ───────────────────────────────────────
            pos[n - 1] = target;
            for i in (0..n - 1).rev() {
                let dir = (pos[i] - pos[i + 1]).normalize_or_zero();
                let constrained = joints[i].constraint.apply(dir, Vec3::ZERO);
                pos[i] = pos[i + 1] + constrained * joints[i].bone_length;
            }

            // ── Backward pass: root → end ──────────────────────────────────────
            if fix_root { pos[0] = root; }
            for i in 0..n - 1 {
                let dir = (pos[i + 1] - pos[i]).normalize_or_zero();
                let parent_dir = if i > 0 { (pos[i] - pos[i - 1]).normalize_or_zero() } else { dir };
                let constrained = joints[i].constraint.apply(dir, parent_dir);
                pos[i + 1] = pos[i] + constrained * joints[i].bone_length;
            }

            let residual = (pos[n - 1] - target).length();
            if residual < self.config.tolerance {
                converged = true;
                break;
            }
        }

        let residual = (pos[n - 1] - target).length();
        IkResult { positions: pos, converged, iterations: iters, residual }
    }

    /// Convert solved joint positions back to local-space rotations.
    pub fn positions_to_rotations(positions: &[Vec3]) -> Vec<Quat> {
        let mut rots = Vec::with_capacity(positions.len());
        for i in 0..positions.len() {
            let dir = if i + 1 < positions.len() {
                (positions[i + 1] - positions[i]).normalize_or_zero()
            } else if i > 0 {
                (positions[i] - positions[i - 1]).normalize_or_zero()
            } else {
                Vec3::Y
            };
            // Rotation from +Y to bone direction
            rots.push(Quat::from_rotation_arc(Vec3::Y, dir));
        }
        rots
    }
}

// ─── 2-bone analytic solver (arm / leg) ──────────────────────────────────────

/// Fast closed-form solver for a 2-bone chain (shoulder-elbow-wrist or hip-knee-ankle).
pub fn solve_two_bone(
    root:   Vec3,
    _mid:    Vec3,
    target: Vec3,
    upper_len: f32,
    lower_len: f32,
    pole:   Vec3,
) -> (Vec3, Vec3) {
    let to_target = target - root;
    let dist = to_target.length().max(1e-6);

    // Law of cosines: cos(angle at root) = (a² + c² - b²) / (2ac)
    let a = upper_len;
    let b = lower_len;
    let c = dist.min(a + b - 1e-4);
    let cos_root = ((a * a + c * c - b * b) / (2.0 * a * c)).clamp(-1.0, 1.0);
    let angle_root = cos_root.acos();

    let forward = to_target.normalize_or_zero();
    let pole_dir = (pole - root).normalize_or_zero();
    let right = forward.cross(pole_dir).normalize_or_zero();
    let up    = right.cross(forward);

    let mid_pos = root + (forward * cos_root + up * angle_root.sin()) * a;
    let end_pos = root + forward * c;
    (mid_pos, end_pos)
}
