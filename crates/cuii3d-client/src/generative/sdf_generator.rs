//! Procedural SDF-based asset generation system.
//!
//! This module provides tools for creating "organic" and "morphable" assets using
//! Constructive Solid Geometry (CSG) operations on SDF primitives.
//!
//! Rust guideline compliant 2026-02-21

use crate::game::weapons::WeaponAttachment;
use cuii3d_render::{MapSdfScene, SdfKind, SdfLayer, SdfOp, SdfPrimitiveDef, SdfPrimitiveKind};
use glam::Vec3;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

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

    /// Applies visual modifications based on weapon attachments.
    pub fn apply_visual_attachment(
        &mut self,
        scene: &mut MapSdfScene,
        attachment: &WeaponAttachment,
        faction: FactionProfile,
    ) {
        match attachment {
            WeaponAttachment::Barrel(barrel_type) => {
                let offset = Vec3::new(
                    0.0,
                    0.2 * faction.chunky_factor,
                    1.2 * faction.chunky_factor,
                );
                let radius = 0.1 * faction.chunky_factor;
                let length = match barrel_type {
                    crate::game::weapons::BarrelType::Short => 0.2,
                    crate::game::weapons::BarrelType::Long => 0.6,
                    crate::game::weapons::BarrelType::Suppressed => 0.8,
                    crate::game::weapons::BarrelType::Compensator => 0.3,
                } * faction.chunky_factor;

                let mut prim =
                    SdfPrimitiveDef::cylinder(offset.into(), radius, length * 0.5, faction.emissive_color.into());
                prim = prim.with_op(SdfOp::SmoothUnion);
                prim.center[3] = faction.base_blend_k * 0.5;
                scene.push(SdfLayer::World, prim);
            }
            WeaponAttachment::Scope(_scope_type) => {
                let offset = Vec3::new(
                    0.0,
                    0.5 * faction.chunky_factor,
                    0.3 * faction.chunky_factor,
                );
                let size = Vec3::new(0.1, 0.1, 0.2) * faction.chunky_factor;
                let radius = 0.05 * faction.chunky_factor;

                let mut prim =
                    SdfPrimitiveDef::round_box(offset.into(), size.into(), radius, faction.emissive_color.into());
                prim = prim.with_op(SdfOp::SmoothUnion);
                prim.center[3] = faction.base_blend_k * 0.3;
                scene.push(SdfLayer::World, prim);
            }
            _ => {}
        }
    }

    /// Generates a procedural weapon based on faction and tier.
    pub fn generate_weapon(&mut self, faction: FactionProfile, tier: f32) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        // 1. Grip
        let grip_center = Vec3::new(0.0, -0.5 * faction.chunky_factor, 0.0);
        let grip_radius = 0.2 * faction.chunky_factor;
        let grip_half_h = 0.4 * faction.chunky_factor;
        scene.push(
            SdfLayer::World,
            SdfPrimitiveDef::capsule(
                grip_center.into(),
                (grip_center + Vec3::new(0.0, grip_half_h, 0.0)).into(),
                grip_radius,
                faction.emissive_color.into(),
            ),
        );

        // 2. Body
        let body_center = Vec3::new(0.0, 0.2 * faction.chunky_factor, 0.0);
        let body_half = Vec3::new(
            0.3 * faction.chunky_factor,
            0.2 * faction.chunky_factor,
            0.2 * faction.chunky_factor,
        );
        let body_radius = 0.1 * faction.chunky_factor;
        let body_blend = faction.base_blend_k * (1.0 + self.rng.gen::<f32>() * 0.2);

        let mut body =
            SdfPrimitiveDef::round_box(body_center.into(), body_half.into(), body_radius, faction.emissive_color.into());
        body = body.with_op(SdfOp::SmoothUnion);
        body.center[3] = body_blend;
        scene.push(SdfLayer::World, body);

        // 3. Barrel
        let barrel_center = Vec3::new(
            0.0,
            0.2 * faction.chunky_factor,
            0.8 * faction.chunky_factor,
        );
        let barrel_radius = 0.1 * faction.chunky_factor;
        let barrel_len = (1.0 + self.rng.gen::<f32>() * 0.5 * tier) * 0.5;
        let barrel_blend = faction.base_blend_k * 0.5;

        let mut barrel = SdfPrimitiveDef::cylinder(
            barrel_center.into(),
            barrel_radius,
            barrel_len,
            faction.emissive_color.into(),
        );
        barrel = barrel.with_op(SdfOp::SmoothUnion);
        barrel.center[3] = barrel_blend;
        scene.push(SdfLayer::World, barrel);

        // 4. Organic detail spheres
        let detail_count = (5.0 * tier) as usize;
        for _ in 0..detail_count {
            let offset = Vec3::new(
                self.rng.gen_range(-0.3..0.3),
                self.rng.gen_range(-0.5..0.5),
                self.rng.gen_range(-0.3..0.3),
            ) * faction.chunky_factor;

            let mut sphere = SdfPrimitiveDef::sphere(
                offset.into(),
                0.05 * faction.chunky_factor,
                faction.emissive_color.into(),
            );
            sphere = sphere.with_op(SdfOp::SmoothUnion);
            sphere.center[3] = faction.base_blend_k * 0.3;
            scene.push(SdfLayer::World, sphere);
        }

        scene
    }

    /// Loads a predefined SDF weapon "blueprint".
    pub fn load_preset_weapon(&self, weapon_id: &str, faction: FactionProfile) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        match weapon_id {
            "common_pistol" => {
                scene.push(
                    SdfLayer::World,
                     SdfPrimitiveDef::capsule(
                         Vec3::new(0.0, -0.3, 0.0).into(),
                         Vec3::new(0.0, -0.3 + 0.2, 0.0).into(),
                         0.15,
                         faction.emissive_color.into(),
                     ),
                );
                scene.push(
                    SdfLayer::World,
                    SdfPrimitiveDef::round_box(
                        Vec3::new(0.0, 0.1, 0.1).into(),
                        Vec3::new(0.2, 0.2, 0.4).into(),
                        0.1,
                        faction.emissive_color.into(),
                    )
                    .with_op(SdfOp::SmoothUnion),
                );
            }
            "common_rifle" => {
                scene.push(
                    SdfLayer::World,
                     SdfPrimitiveDef::capsule(
                         Vec3::new(0.0, -0.3, 0.0).into(),
                         Vec3::new(0.0, -0.3 + 0.3, 0.0).into(),
                         0.15,
                         faction.emissive_color.into(),
                     ),
                );
                scene.push(
                    SdfLayer::World,
                    SdfPrimitiveDef::round_box(
                        Vec3::new(0.0, 0.1, 0.2).into(),
                        Vec3::new(0.2, 0.2, 0.6).into(),
                        0.1,
                        faction.emissive_color.into(),
                    )
                    .with_op(SdfOp::SmoothUnion),
                );
                scene.push(
                    SdfLayer::World,
                    SdfPrimitiveDef::cylinder(
                        Vec3::new(0.0, 0.1, 0.8).into(),
                        0.1,
                        0.6,
                        faction.emissive_color.into(),
                    )
                    .with_op(SdfOp::SmoothUnion),
                );
            }
            _ => {}
        }
        scene
    }

    /// Generates a procedural grenade.
    pub fn generate_grenade(&mut self, faction: FactionProfile) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        scene.push(
            SdfLayer::World,
            SdfPrimitiveDef::sphere(
                Vec3::ZERO.into(),
                0.3 * faction.chunky_factor,
                faction.emissive_color.into(),
            ),
        );

        let spikes = 6;
        for i in 0..spikes {
            let angle = (i as f32) * std::f32::consts::TAU / (spikes as f32);
            let offset = Vec3::new(angle.cos(), 0.0, angle.sin()) * 0.3 * faction.chunky_factor;

            let mut capsule = SdfPrimitiveDef::capsule(
                offset.into(),
                (offset + Vec3::new(0.0, 0.2 * faction.chunky_factor, 0.0)).into(),
                0.05 * faction.chunky_factor,
                faction.emissive_color.into(),
            );
            capsule = capsule.with_op(SdfOp::SmoothUnion);
            capsule.center[3] = faction.base_blend_k;
            scene.push(SdfLayer::World, capsule);
        }

        scene
    }

    /// Generates a procedural melee weapon (e.g., sword, mace).
    pub fn generate_melee(&mut self, faction: FactionProfile) -> MapSdfScene {
        let mut scene = MapSdfScene::new();

        let handle_center = Vec3::new(0.0, -0.2 * faction.chunky_factor, 0.0);
        let handle_radius = 0.08 * faction.chunky_factor;
        let handle_half_h = 0.4 * faction.chunky_factor;

        let handle = SdfPrimitiveDef::capsule(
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
            SdfPrimitiveDef::round_box(head_center.into(), head_half.into(), head_radius, faction.emissive_color.into());
        head = head.with_op(SdfOp::SmoothUnion);
        head.center[3] = head_blend;

        scene.push(SdfLayer::World, head);

        scene
    }

    /// Applies a "melt" effect to a scene.
    pub fn apply_melt(&mut self, scene: &mut MapSdfScene, amount: f32) {
        for prim in scene.primitives_mut() {
            prim.center[1] -= amount * 0.1;
            if prim.op == SdfOp::SmoothUnion {
                prim.center[3] *= 1.0 + amount * 2.0;
            }
            if matches!(prim.kind, SdfPrimitiveKind::Sphere { .. } | SdfPrimitiveKind::Capsule { .. }) {
                prim.params[1] *= 1.0 - amount * 0.5;
            }
        }
    }

    /// Applies a "decay" effect.
    pub fn apply_decay(&mut self, scene: &mut MapSdfScene, intensity: f32) {
        let decay_count = (intensity * 20.0) as usize;
        for _ in 0..decay_count {
            let offset = Vec3::new(
                self.rng.gen_range(-1.0..1.0),
                self.rng.gen_range(-1.0..1.0),
                self.rng.gen_range(-1.0..1.0),
            );

            scene.push(
                SdfLayer::World,
                SdfPrimitiveDef::sphere(offset.into(), self.rng.gen_range(0.02..0.1), Vec3::ZERO.into())
                    .with_op(SdfOp::Subtract),
            );
        }
    }
}
