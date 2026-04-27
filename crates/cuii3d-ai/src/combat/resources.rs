//! Combat resource management
//!
//! Implements ammo consumption, reload cycles, and tactical equipment.

use cuii3d_ecs::world::World;
use cuii3d_math::ai_math;

/// Weapon state component for ECS
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WeaponComponent {
    pub current_ammo: u32,
    pub max_ammo: u32,
    pub reserve_ammo: u32,
    pub reload_time: f32,
    pub is_reloading: bool,
    pub reload_progress: f32,
}

/// Health and armor component for ECS
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct HealthComponent {
    pub current_health: f32,
    pub max_health: f32,
    pub current_armor: f32,
    pub max_armor: f32,
    pub regen_rate: f32,
}

/// Tactical equipment component for ECS
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TacticalComponent {
    pub grenade_count: u32,
    pub cooldown: f32,
}

/// Grenade entity component
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GrenadeComponent {
    pub timer: f32,
    pub damage: f32,
    pub radius: f32,
}

/// System for managing combat resource logic
pub struct CombatSystem;

impl CombatSystem {
    pub fn new() -> Self {
        Self
    }

    /// Handles firing a weapon and consuming ammo
    pub fn fire_weapon(&self, world: &mut World, entity: u32) {
        if let Some(weapon) = world.get_mut::<WeaponComponent>(entity) {
            if weapon.current_ammo > 0 && !weapon.is_reloading {
                weapon.current_ammo = ai_math::consume_resource(weapon.current_ammo, 1);
            }
        }
    }

    /// Starts the reload process for a weapon
    pub fn start_reload(&self, world: &mut World, entity: u32) {
        if let Some(weapon) = world.get_mut::<WeaponComponent>(entity) {
            if weapon.current_ammo < weapon.max_ammo && weapon.reserve_ammo > 0 {
                weapon.is_reloading = true;
                weapon.reload_progress = 0.0;
            }
        }
    }

    /// Applies damage to an entity, considering armor
    pub fn apply_damage(&self, world: &mut World, entity: u32, amount: f32) {
        if let Some(health) = world.get_mut::<HealthComponent>(entity) {
            let mut remaining_damage = amount;

            if health.current_armor > 0.0 {
                let absorbed = remaining_damage.min(health.current_armor);
                health.current_armor -= absorbed;
                remaining_damage -= absorbed;
            }

            health.current_health = ai_math::apply_damage(health.current_health, remaining_damage, 0.0);
        }
    }

    /// Throws a grenade and creates a grenade entity
    pub fn throw_grenade(&self, world: &mut World, entity: u32) -> Option<u32> {
        if let Some(tactical) = world.get_mut::<TacticalComponent>(entity) {
            if tactical.grenade_count > 0 && tactical.cooldown <= 0.0 {
                tactical.grenade_count = ai_math::consume_resource(tactical.grenade_count, 1);
                tactical.cooldown = 2.0; // Fixed cooldown for now

                let grenade = world.spawn();
                world.insert(
                    grenade,
                    GrenadeComponent {
                        timer: 3.0,
                        damage: 50.0,
                        radius: 5.0,
                    },
                );

                return Some(grenade);
            }
        }
        None
    }

    /// Updates combat-related systems (reload progress, health regen, grenade timers)
    pub fn update(&self, world: &mut World, delta_time: f32) {
        // Update weapon reloading
        if let Some(storage) = world.storage_mut::<WeaponComponent>() {
            for (_entity, weapon) in storage.iter_mut() {
                if weapon.is_reloading {
                    weapon.reload_progress = ai_math::update_progress(weapon.reload_progress, delta_time);
                    if weapon.reload_progress >= weapon.reload_time {
                        let (taken, remaining_reserve) = ai_math::calculate_ammo_gain(weapon.max_ammo, weapon.current_ammo, weapon.reserve_ammo);

                        weapon.current_ammo += taken;
                        weapon.reserve_ammo = remaining_reserve;
                        weapon.is_reloading = false;
                        weapon.reload_progress = 0.0;
                    }
                }
            }
        }

        // Update health regeneration
        if let Some(storage) = world.storage_mut::<HealthComponent>() {
            for (_entity, health) in storage.iter_mut() {
                if health.current_health < health.max_health {
                    health.current_health = ai_math::apply_regen(health.current_health, health.regen_rate, delta_time).min(health.max_health);
                }
            }
        }

        // Update tactical cooldowns
        if let Some(storage) = world.storage_mut::<TacticalComponent>() {
            for (_entity, tactical) in storage.iter_mut() {
                if tactical.cooldown > 0.0 {
                    tactical.cooldown = ai_math::apply_damage(tactical.cooldown, delta_time, 0.0);
                }
            }
        }

        // Update grenade timers and handle explosions
        let mut exploded_grenades = Vec::new();
        if let Some(storage) = world.storage::<GrenadeComponent>() {
            for (_entity, _grenade) in storage.iter() {}
        }

        // Correct way to update grenade timers and collect those that explode
        if let Some(storage) = world.storage_mut::<GrenadeComponent>() {
            for (entity, grenade) in storage.iter_mut() {
                grenade.timer = ai_math::apply_damage(grenade.timer, delta_time, -f32::INFINITY);
                if grenade.timer <= 0.0 {
                    exploded_grenades.push((entity, grenade.damage, grenade.radius));
                }
            }
        }

        // Handle explosions
        for (grenade_entity, damage, _radius) in exploded_grenades {
            // In a real engine, we'd use physics to find entities in radius.
            // For this TDD, we'll just apply damage to all entities that have HealthComponent.
            if let Some(health_storage) = world.storage_mut::<HealthComponent>() {
                for (_entity, health) in health_storage.iter_mut() {
                    let mut remaining_damage = damage;
                    if health.current_armor > 0.0 {
                        let absorbed = remaining_damage.min(health.current_armor);
                        health.current_armor -= absorbed;
                        remaining_damage -= absorbed;
                    }
                    health.current_health = ai_math::apply_damage(health.current_health, remaining_damage, 0.0);
                }
            }
            world.remove::<GrenadeComponent>(grenade_entity);
        }
    }
}

// Rust guideline compliant 2026-02-21
