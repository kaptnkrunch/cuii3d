//! Procedural SDF-based asset generation system.
//!
//! This module provides tools for creating "organic" and "morphable" assets using
//! Constructive Solid Geometry (CSG) operations on SDF primitives.

use cuii3d_common::sdf_types::{SdfKind, SdfLayer, SdfOp, SdfPrimitiveDef, SdfPrimitiveKind};
use cuii3d_world::sdf::scene::MapSdfScene;
use cuii3d_world::sdf_utils::SdfUtils;
use cuii3d_math::basic;
use glam::Vec3;
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

pub mod service;

/// Defines the aesthetic profile for a faction's generative assets.
#[derive(Debug, Clone, Copy)]
pub struct FactionProfile {
    pub base_blend_k: f32,
    pub noise_amplitude: f32,
    pub noise_frequency: f32,
    pub chunky_factor: f32, // 1.0 = standard, >1.0 = bulky, <1.0 = sleek
    pub emissive_color: Vec3,
}

impl FactionProfile {
    pub fn stormguard() -> Self {
        Self {
            base_blend_k: 0.8,     // Very smooth/organic
            noise_amplitude: 0.05, // Subtle noise
            noise_frequency: 2.0,
            chunky_factor: 0.7, // Sleek
            emissive_color: Vec3::new(0.0, 0.8, 1.0),
        }
    }

    pub fn ironclad() -> Self {
        Self {
            base_blend_k: 0.2,    // Sharp edges, industrial
            noise_amplitude: 0.1, // Rougher surface
            noise_frequency: 5.0,
            chunky_factor: 1.5, // Bulky
            emissive_color: Vec3::new(1.0, 0.4, 0.0),
        }
    }

    pub fn shadowtech() -> Self {
        Self {
            base_blend_k: 0.4,    // Moderate blending
            noise_amplitude: 0.2, // High "void" noise
            noise_frequency: 10.0,
            chunky_factor: 0.9, // Lean
            emissive_color: Vec3::new(0.6, 0.2, 1.0),
        }
    }
}

pub struct SdfGenerator {
    rng: StdRng,
}

impl SdfGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
        }
    }

    pub fn generate_weapon(&mut self, faction: FactionProfile, tier: f32) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        // 1. Grip
        let grip_center = cuii3d_math::generative::scale_by_chunky_factor(Vec3::new(0.0, -0.5, 0.0), faction.chunky_factor);
        let grip_radius = 0.2 * faction.chunky_factor;
        let grip_half_h = 0.4 * faction.chunky_factor;
        scene.push(
            SdfLayer::World,
            SdfUtils::capsule_def(
                grip_center.into(),
                (grip_center + Vec3::new(0.0, grip_half_h, 0.0)).into(),
                grip_radius,
                faction.emissive_color.into(),
            ),
        );

        // 2. Body
        let body_center = cuii3d_math::generative::scale_by_chunky_factor(Vec3::new(0.0, 0.2, 0.0), faction.chunky_factor);
        let body_half = cuii3d_math::generative::scale_by_chunky_factor(Vec3::new(0.3, 0.2, 0.2), faction.chunky_factor);
        let body_radius = 0.1 * faction.chunky_factor;
        let body_blend = cuii3d_math::generative::calculate_body_blend(faction.base_blend_k, self.rng.gen::<f32>());

        let mut body =
            SdfUtils::round_box_def(body_center.into(), body_half.into(), body_radius, faction.emissive_color.into());
        body.op = SdfOp::SmoothUnion;
        body.center[3] = body_blend;
        scene.push(SdfLayer::World, body);

        // 3. Barrel
        let barrel_center = cuii3d_math::generative::scale_by_chunky_factor(Vec3::new(0.0, 0.2, 0.8), faction.chunky_factor);
        let barrel_radius = 0.1 * faction.chunky_factor;
        let barrel_len = cuii3d_math::generative::calculate_barrel_length(self.rng.gen::<f32>(), tier);
        let barrel_blend = faction.base_blend_k * 0.5;

        let mut barrel = SdfUtils::cylinder_def(
            barrel_center.into(),
            barrel_radius,
            barrel_len,
            faction.emissive_color.into(),
        );
        barrel.op = SdfOp::SmoothUnion;
        barrel.center[3] = barrel_blend;
        scene.push(SdfLayer::World, barrel);

        // 4. Organic detail spheres
        let detail_count = cuii3d_math::generative::calculate_detail_count(tier);
        for _ in 0..detail_count {
            let offset = cuii3d_math::generative::scale_by_chunky_factor(Vec3::new(
                self.rng.gen_range(-0.3..0.3),
                self.rng.gen_range(-0.5..0.5),
                self.rng.gen_range(-0.3..0.3),
            ), faction.chunky_factor);

            let mut sphere = SdfUtils::sphere_def(
                offset.into(),
                0.05 * faction.chunky_factor,
                faction.emissive_color.into(),
            );
            sphere.op = SdfOp::SmoothUnion;
            sphere.center[3] = faction.base_blend_k * 0.3;
            scene.push(SdfLayer::World, sphere);
        }

        scene
    }

    pub fn load_preset_weapon(&self, weapon_id: &str, faction: FactionProfile) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        match weapon_id {
            "common_pistol" => {
                scene.push(
                    SdfLayer::World,
                    SdfUtils::capsule_def(
                        Vec3::new(0.0, -0.3, 0.0).into(),
                        Vec3::new(0.0, -0.3 + 0.2, 0.0).into(),
                        0.15,
                        faction.emissive_color.into(),
                    ),
                );
                let mut box_prim = SdfUtils::round_box_def(
                    Vec3::new(0.0, 0.1, 0.1).into(),
                    Vec3::new(0.2, 0.2, 0.4).into(),
                    0.1,
                    faction.emissive_color.into(),
                );
                box_prim.op = SdfOp::SmoothUnion;
                scene.push(SdfLayer::World, box_prim);
            }
            "common_rifle" => {
                scene.push(
                    SdfLayer::World,
                    SdfUtils::capsule_def(
                        Vec3::new(0.0, -0.3, 0.0).into(),
                        Vec3::new(0.0, -0.3 + 0.3, 0.0).into(),
                        0.15,
                        faction.emissive_color.into(),
                    ),
                );
                let mut box_prim = SdfUtils::round_box_def(
                    Vec3::new(0.0, 0.1, 0.2).into(),
                    Vec3::new(0.2, 0.2, 0.6).into(),
                    0.1,
                    faction.emissive_color.into(),
                );
                box_prim.op = SdfOp::SmoothUnion;
                scene.push(SdfLayer::World, box_prim);
                let mut barrel = SdfUtils::cylinder_def(
                    Vec3::new(0.0, 0.1, 0.8).into(),
                    0.1,
                    0.6,
                    faction.emissive_color.into(),
                );
                barrel.op = SdfOp::SmoothUnion;
                scene.push(SdfLayer::World, barrel);
            }
            _ => {}
        }
        scene
    }

    pub fn generate_grenade(&mut self, faction: FactionProfile) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        scene.push(
            SdfLayer::World,
            SdfUtils::sphere_def(
                Vec3::ZERO.into(),
                0.3 * faction.chunky_factor,
                faction.emissive_color.into(),
            ),
        );

        let spikes = 6;
        for i in 0..spikes {
            let angle = (i as f32 * std::f32::consts::TAU) / spikes as f32;
            let offset = Vec3::new(angle.cos(), 0.0, angle.sin()) * (0.3 * faction.chunky_factor);

            let mut capsule = SdfUtils::capsule_def(
                offset.into(),
                (offset + Vec3::new(0.0, 0.2 * faction.chunky_factor, 0.0)).into(),
                0.05 * faction.chunky_factor,
                faction.emissive_color.into(),
            );
            capsule.op = SdfOp::SmoothUnion;
            capsule.center[3] = faction.base_blend_k;
            scene.push(SdfLayer::World, capsule);
        }

        scene
    }

    pub fn generate_melee(&mut self, faction: FactionProfile) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        let handle_center = Vec3::new(0.0, -0.2 * faction.chunky_factor, 0.0);
        let handle_radius = 0.08 * faction.chunky_factor;
        let handle_half_h = 0.4 * faction.chunky_factor;

        let handle = SdfUtils::capsule_def(
            handle_center.into(),
            (handle_center + Vec3::new(0.0, handle_half_h, 0.0)).into(),
            handle_radius,
            faction.emissive_color.into(),
        );
        scene.push(SdfLayer::World, handle);

        let head_center = Vec3::new(0.0, 0.3 * faction.chunky_factor, 0.0);
        let head_half = Vec3::new(
            0.1 * faction.chunky_factor,
            0.3 * faction.chunky_factor,
            0.1 * faction.chunky_factor,
        );
        let head_radius = 0.05 * faction.chunky_factor;
        let head_blend = faction.base_blend_k;

        let mut head =
            SdfUtils::round_box_def(head_center.into(), head_half.into(), head_radius, faction.emissive_color.into());
        head.op = SdfOp::SmoothUnion;
        head.center[3] = head_blend;
        scene.push(SdfLayer::World, head);

        scene
    }

    pub fn apply_melt(&mut self, scene: &mut MapSdfScene, amount: f32) {
        for prim in scene.primitives_mut() {
            prim.center[1] = cuii3d_math::generative::melt_center_y(prim.center[1], amount);
            if prim.op == SdfOp::SmoothUnion {
                prim.center[3] = cuii3d_math::generative::melt_center_w(prim.center[3], amount);
            }
            if matches!(prim.kind, SdfPrimitiveKind::Sphere { .. } | SdfPrimitiveKind::Capsule { .. }) {
                prim.params[1] = cuii3d_math::generative::melt_params_y(prim.params[1], amount);
            }
        }
    }

    pub fn apply_decay(&mut self, scene: &mut MapSdfScene, intensity: f32) {
        let decay_count = cuii3d_math::generative::calculate_decay_count(intensity);
        for _ in 0..decay_count {
            let offset = Vec3::new(
                self.rng.gen_range(-1.0..1.0),
                self.rng.gen_range(-1.0..1.0),
                self.rng.gen_range(-1.0..1.0),
            );

            let mut sphere = SdfUtils::sphere_def(
                offset.into(),
                self.rng.gen_range(0.02..0.1),
                Vec3::ZERO.into(),
            );
            sphere.op = SdfOp::Subtract;
            scene.push(SdfLayer::World, sphere);
        }
    }
}
