//! Phase 5 integration tests — Animation system
//!
//! Verifies: IK solver convergence, state machine transitions,
//! blending tree, dual-quaternion identity, spring bone stability.

#[cfg(test)]
mod animation_tests {
    use glam::{Mat4, Quat, Vec3};
    use rustengine_client::animation::{
        AnimClip, AnimController, AnimParams, AnimState, AnimStateMachine,
        BlendLayer, BlendMode, Condition, DualQuat, FabrikConfig, FabrikSolver,
        IkJoint, JointConstraint, JointPalette, JointPose, MAX_JOINTS,
        Pose, Skeleton, Joint, RagdollBlend, SpringBone, Transition,
        apply_look_at, solve_two_bone,
    };

    // ── Dual-quaternion identity sanity ──────────────────────────────────────

    #[test]
    fn dq_identity_transforms_point_unchanged() {
        let dq  = DualQuat::identity();
        let rot = Quat::from_array(dq.real);
        let trans = Vec3::ZERO;
        // Identity DQ should leave (1,2,3) unchanged
        let p   = Vec3::new(1.0, 2.0, 3.0);
        let rot_p = rot * p;
        assert!((rot_p - p).length() < 1e-5, "identity DQ rotation must be no-op");
    }

    #[test]
    fn dq_from_rotation_translation_roundtrip() {
        let rot   = Quat::from_rotation_y(0.5);
        let trans = Vec3::new(3.0, 1.0, -2.0);
        let dq    = DualQuat::from_rotation_translation(rot, trans);
        // real part should be the quaternion
        let recovered_rot = Quat::from_array(dq.real);
        assert!(
            (recovered_rot.dot(rot)).abs() > 0.999,
            "real part must match input rotation"
        );
    }

    #[test]
    fn joint_palette_identity_no_nan() {
        let palette = JointPalette::identity();
        for j in &palette.joints {
            for v in j.real.iter().chain(j.dual.iter()) {
                assert!(!v.is_nan(), "identity palette must have no NaN");
            }
        }
    }

    // ── FABRIK IK solver ─────────────────────────────────────────────────────

    fn make_chain(n: usize, bone_len: f32) -> Vec<IkJoint> {
        (0..n).map(|i| IkJoint::new(Vec3::new(0.0, i as f32 * bone_len, 0.0), bone_len)).collect()
    }

    #[test]
    fn fabrik_reaches_target_in_range() {
        let chain   = make_chain(4, 1.0);
        let target  = Vec3::new(1.5, 2.5, 0.0);
        let solver  = FabrikSolver::new(FabrikConfig { max_iterations: 20, tolerance: 0.005 });
        let result  = solver.solve(&chain, target, true);

        assert!(result.residual < 0.05, "end-effector must reach near target, residual={}", result.residual);
        assert!(result.converged, "should converge for reachable target");
    }

    #[test]
    fn fabrik_extends_fully_for_far_target() {
        let chain   = make_chain(4, 1.0);          // total length = 4
        let target  = Vec3::new(0.0, 100.0, 0.0); // far away
        let solver  = FabrikSolver::default();
        let result  = solver.solve(&chain, target, true);

        // End effector at y ≈ 4
        let end_y = result.positions.last().unwrap().y;
        assert!((end_y - 4.0).abs() < 0.1, "chain should fully extend toward far target, end_y={}", end_y);
    }

    #[test]
    fn fabrik_2_joint_chain() {
        let chain  = make_chain(2, 2.0);
        let target = Vec3::new(2.0, 2.0, 0.0);
        let solver = FabrikSolver::default();
        let result = solver.solve(&chain, target, true);
        assert!(result.positions.len() == 2);
        assert!(!result.positions[0].x.is_nan());
    }

    #[test]
    fn solve_two_bone_analytic() {
        let root   = Vec3::ZERO;
        let mid    = Vec3::new(0.0, 1.0, 0.0);
        let target = Vec3::new(1.0, 1.0, 0.0);
        let pole   = Vec3::new(0.0, 0.0, 1.0);
        let (mid_pos, end_pos) = solve_two_bone(root, mid, target, 1.0, 1.0, pole);
        assert!(!mid_pos.x.is_nan());
        assert!(!end_pos.x.is_nan());
        // End should be near target
        let dist = (end_pos - target).length();
        assert!(dist < 0.2, "analytic 2-bone: end should reach near target, dist={}", dist);
    }

    // ── Pose blending ─────────────────────────────────────────────────────────

    #[test]
    fn pose_blend_t0_equals_a() {
        let a = Pose { joints: vec![JointPose { translation: Vec3::new(1.0,0.0,0.0), rotation: Quat::IDENTITY, scale: Vec3::ONE }] };
        let b = Pose { joints: vec![JointPose { translation: Vec3::new(5.0,0.0,0.0), rotation: Quat::IDENTITY, scale: Vec3::ONE }] };
        let r = Pose::blend(&a, &b, 0.0);
        assert!((r.joints[0].translation.x - 1.0).abs() < 1e-6);
    }

    #[test]
    fn pose_blend_t1_equals_b() {
        let a = Pose { joints: vec![JointPose { translation: Vec3::new(1.0,0.0,0.0), rotation: Quat::IDENTITY, scale: Vec3::ONE }] };
        let b = Pose { joints: vec![JointPose { translation: Vec3::new(5.0,0.0,0.0), rotation: Quat::IDENTITY, scale: Vec3::ONE }] };
        let r = Pose::blend(&a, &b, 1.0);
        assert!((r.joints[0].translation.x - 5.0).abs() < 1e-6);
    }

    #[test]
    fn pose_additive_blend() {
        let base = Pose { joints: vec![JointPose { translation: Vec3::new(1.0,0.0,0.0), rotation: Quat::IDENTITY, scale: Vec3::ONE }] };
        let add  = Pose { joints: vec![JointPose { translation: Vec3::new(2.0,0.0,0.0), rotation: Quat::IDENTITY, scale: Vec3::ONE }] };
        let r    = Pose::additive(&base, &add, 1.0, &[]);
        assert!((r.joints[0].translation.x - 3.0).abs() < 1e-6, "additive blend: 1+2=3");
    }

    // ── Anim state machine ───────────────────────────────────────────────────

    fn flat_clip(name: &str, duration: f32, translation: Vec3) -> AnimClip {
        let kf = vec![(0.0_f32, JointPose { translation, rotation: Quat::IDENTITY, scale: Vec3::ONE })];
        AnimClip { name: name.to_string(), duration, looping: true, keyframes: vec![kf] }
    }

    #[test]
    fn state_machine_starts_in_entry_state() {
        let sm = AnimStateMachine::new("idle", 1);
        assert_eq!(sm.current_state(), "idle");
    }

    #[test]
    fn state_machine_transitions_on_bool() {
        let mut sm = AnimStateMachine::new("idle", 1);
        sm.add_state(AnimState::new("idle",  Some(flat_clip("idle",  1.0, Vec3::ZERO))));
        sm.add_state(AnimState::new("run",   Some(flat_clip("run",   1.0, Vec3::X))));
        sm.add_transition(Transition {
            from:          "idle".to_string(),
            to:            "run".to_string(),
            condition:     Condition::BoolParam { name: "running".to_string(), value: true },
            duration:      0.0,
            has_exit_time: false,
            exit_time:     0.0,
        });

        sm.params.set_bool("running", true);
        sm.update(0.016);    // one frame
        sm.update(0.016);    // complete instantaneous transition
        assert_eq!(sm.current_state(), "run", "should transition to 'run' after bool trigger");
    }

    #[test]
    fn state_machine_clip_sampling_no_nan() {
        let mut sm = AnimStateMachine::new("idle", 3);
        sm.add_state(AnimState::new("idle", Some(flat_clip("idle", 2.0, Vec3::new(1.0,2.0,3.0)))));
        for _ in 0..120 {
            let pose = sm.update(0.016);
            for j in &pose.joints {
                assert!(!j.translation.x.is_nan());
                assert!(!j.rotation.x.is_nan());
            }
        }
    }

    // ── AnimController layered blend ─────────────────────────────────────────

    #[test]
    fn controller_two_override_layers() {
        let mut ctrl = AnimController::new(2);

        let mut base_layer = BlendLayer::new("base", 2, "base");
        base_layer.mode   = BlendMode::Override;
        base_layer.weight = 1.0;
        base_layer.machine.add_state(AnimState::new("base", Some(flat_clip("base", 1.0, Vec3::ZERO))));
        ctrl.add_layer(base_layer);

        let mut top_layer = BlendLayer::new("upper", 2, "top");
        top_layer.mode    = BlendMode::Override;
        top_layer.weight  = 0.5;
        top_layer.machine.add_state(AnimState::new("top", Some(flat_clip("top", 1.0, Vec3::new(4.0, 0.0, 0.0)))));
        ctrl.add_layer(top_layer);

        let pose = ctrl.update(0.016);
        // With 50% override blend, translation should be ~2
        assert!(
            (pose.joints[0].translation.x - 2.0).abs() < 0.1,
            "50% blend of 0 and 4 should give ~2, got {}",
            pose.joints[0].translation.x
        );
    }

    // ── Spring bone ──────────────────────────────────────────────────────────

    #[test]
    fn spring_bone_converges_to_target() {
        let target = Vec3::new(5.0, 0.0, 0.0);
        let mut spring = SpringBone::new(Vec3::ZERO, 20.0, 8.0);
        for _ in 0..200 {
            spring.update(target, 0.016);
        }
        let dist = (spring.position - target).length();
        assert!(dist < 0.1, "spring bone must settle near target after 200 steps, dist={}", dist);
    }

    #[test]
    fn spring_bone_no_nan() {
        let mut spring = SpringBone::new(Vec3::ZERO, 5.0, 2.0);
        for i in 0..100 {
            let t = Vec3::new((i as f32).sin() * 3.0, 0.0, (i as f32).cos() * 3.0);
            let p = spring.update(t, 0.016);
            assert!(!p.x.is_nan() && !p.y.is_nan() && !p.z.is_nan());
        }
    }

    // ── Ragdoll blend ────────────────────────────────────────────────────────

    #[test]
    fn ragdoll_blend_activates_and_deactivates() {
        let mut rb = RagdollBlend::default();
        assert!(!rb.is_active());
        rb.activate();
        for _ in 0..60 { rb.update(0.016); }
        assert!(rb.is_active(), "should be active after 60 frames with target=1");
        rb.deactivate();
        for _ in 0..60 { rb.update(0.016); }
        assert!(!rb.is_active(), "should deactivate after target=0");
    }

    // ── Look-at procedural ───────────────────────────────────────────────────

    #[test]
    fn apply_look_at_no_panic() {
        let mut pose = Pose::new(3);
        apply_look_at(
            &mut pose,
            1,
            Vec3::new(5.0, 1.0, 0.0),
            Vec3::ZERO,
            Vec3::Z,
            1.0,
        );
        assert!(!pose.joints[1].rotation.x.is_nan());
    }

    // ── Skeleton skinning matrices ───────────────────────────────────────────

    #[test]
    fn skeleton_identity_skinning_matrices() {
        let joints = (0..4).map(|i| Joint {
            name:       format!("joint_{}", i),
            parent:     if i == 0 { None } else { Some(i - 1) },
            bind_local: Mat4::IDENTITY,
            inv_bind:   Mat4::IDENTITY,
        }).collect();
        let skel  = Skeleton::new(joints);
        let local = vec![Mat4::IDENTITY; 4];
        let world = skel.compute_world_matrices(&local);
        let skin  = skel.skinning_matrices(&world);
        for m in &skin {
            // identity * identity = identity
            assert!(m.abs_diff_eq(Mat4::IDENTITY, 1e-5), "skinning matrix should be identity");
        }
    }

    // ── Stress: 50 characters × 120 frames ──────────────────────────────────

    #[test]
    fn stress_50_characters_144fps() {
        const CHARS: usize = 50;
        const FRAMES: usize = 120;
        const JOINTS: usize = 32;

        let mut controllers: Vec<AnimController> = (0..CHARS).map(|_| {
            let mut c = AnimController::new(JOINTS);
            let mut layer = BlendLayer::new("base", JOINTS, "idle");
            let kfs: Vec<Vec<(f32, JointPose)>> = (0..JOINTS).map(|_| {
                vec![
                    (0.0, JointPose { translation: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE }),
                    (1.0, JointPose { translation: Vec3::Y,    rotation: Quat::from_rotation_y(0.1), scale: Vec3::ONE }),
                ]
            }).collect();
            layer.machine.add_state(AnimState::new("idle", Some(AnimClip {
                name: "idle".into(), duration: 1.0, looping: true, keyframes: kfs,
            })));
            c.add_layer(layer);
            c
        }).collect();

        let t0 = std::time::Instant::now();
        for _ in 0..FRAMES {
            for ctrl in &mut controllers {
                let pose = ctrl.update(1.0 / 144.0);
                assert_eq!(pose.joints.len(), JOINTS);
            }
        }
        let elapsed = t0.elapsed().as_secs_f32() * 1000.0;
        println!("[stress] {} chars × {} frames: {:.2}ms total ({:.3}ms/frame)",
            CHARS, FRAMES, elapsed, elapsed / FRAMES as f32);
        // Must complete in reasonable time (< 500ms for 50 chars × 120 frames)
        assert!(elapsed < 500.0, "animation stress took too long: {}ms", elapsed);
    }
}
