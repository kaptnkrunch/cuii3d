//! Item spawn system - integrates pickups with map spawn points.

use glam::Vec3;
use rand::Rng;
use serde::{Deserialize, Serialize};

use cuii3d_gateway::common::Faction;
use crate::game::items::abilities::{UniversalAbility, UniversalPickupManager};
use crate::game::items::{
    AmmoType, ConsumableType, WorldItemManager,
};
use crate::game::weapons::grenades::GrenadeType;
use crate::game::weapons::WeaponFaction;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemSpawnPoint {
    pub position: Vec3,
    pub spawn_type: ItemSpawnType,
    pub respawn_time: f32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ItemSpawnType {
    Health,
    Ammo,
    Armor,
    Grenade(GrenadeType),
    Ability(UniversalAbility),
    Random,
}

impl ItemSpawnPoint {
    pub fn new(position: Vec3, spawn_type: ItemSpawnType, respawn_time: f32) -> Self {
        Self {
            position,
            spawn_type,
            respawn_time,
            is_active: true,
        }
    }

    pub fn consume(&mut self) {
        self.is_active = false;
    }

    pub fn respawn(&mut self) {
        self.is_active = true;
    }
}

#[derive(Debug, Clone)]
pub struct ItemSpawnConfig {
    pub health_respawn: f32,
    pub ammo_respawn: f32,
    pub armor_respawn: f32,
    pub grenade_respawn: f32,
    pub ability_respawn: f32,
    pub chaos_mode_multiplier: f32,
}

impl Default for ItemSpawnConfig {
    fn default() -> Self {
        Self {
            health_respawn: 15.0,
            ammo_respawn: 20.0,
            armor_respawn: 25.0,
            grenade_respawn: 30.0,
            ability_respawn: 45.0,
            chaos_mode_multiplier: 0.5,
        }
    }
}

pub struct ItemSpawnSystem {
    spawn_points: Vec<ItemSpawnPoint>,
    world_items: WorldItemManager,
    universal_pickups: UniversalPickupManager,
    config: ItemSpawnConfig,
    is_chaos_mode: bool,
    next_spawn_id: u64,
}

impl Default for ItemSpawnSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl ItemSpawnSystem {
    pub fn new() -> Self {
        Self {
            spawn_points: Vec::new(),
            world_items: WorldItemManager::new(),
            universal_pickups: UniversalPickupManager::new(),
            config: ItemSpawnConfig::default(),
            is_chaos_mode: false,
            next_spawn_id: 0,
        }
    }

    pub fn set_chaos_mode(&mut self, enabled: bool) {
        self.is_chaos_mode = enabled;
    }

    pub fn config_mut(&mut self) -> &mut ItemSpawnConfig {
        &mut self.config
    }

    pub fn register_spawn_point(&mut self, position: Vec3, spawn_type: ItemSpawnType) -> u64 {
        let respawn_time = self.get_respawn_time(&spawn_type);
        let id = self.next_spawn_id;
        self.next_spawn_id += 1;

        self.spawn_points
            .push(ItemSpawnPoint::new(position, spawn_type, respawn_time));

        let spawn_type_clone = self.spawn_points.last().unwrap().spawn_type.clone();
        self.spawn_item(id as usize, position, spawn_type_clone, respawn_time);

        id
    }

    pub fn register_spawn_points(&mut self, positions: &[Vec3], spawn_type: ItemSpawnType) {
        for pos in positions {
            self.register_spawn_point(*pos, spawn_type.clone());
        }
    }

    fn get_respawn_time(&self, spawn_type: &ItemSpawnType) -> f32 {
        let base = match spawn_type {
            ItemSpawnType::Health => self.config.health_respawn,
            ItemSpawnType::Ammo => self.config.ammo_respawn,
            ItemSpawnType::Armor => self.config.armor_respawn,
            ItemSpawnType::Grenade(_) => self.config.grenade_respawn,
            ItemSpawnType::Ability(_) => self.config.ability_respawn,
            ItemSpawnType::Random => 20.0,
        };

        if self.is_chaos_mode {
            base * self.config.chaos_mode_multiplier
        } else {
            base
        }
    }

    fn spawn_item(
        &mut self,
        _index: usize,
        position: Vec3,
        spawn_type: ItemSpawnType,
        respawn_time: f32,
    ) {
        match spawn_type {
            ItemSpawnType::Health => {
                self.world_items
                    .spawn(ConsumableType::Health, position, respawn_time);
            }
            ItemSpawnType::Ammo => {
                let ammo_type = match rand::thread_rng().gen_range(0..4) {
                    0 => AmmoType::Light,
                    1 => AmmoType::Heavy,
                    2 => AmmoType::Sniper,
                    _ => AmmoType::Energy,
                };
                self.world_items
                    .spawn(ConsumableType::Ammo(ammo_type), position, respawn_time);
            }
            ItemSpawnType::Armor => {
                self.world_items
                    .spawn(ConsumableType::Armor, position, respawn_time);
            }
            ItemSpawnType::Grenade(_gt) => {
                self.world_items
                    .spawn(ConsumableType::Grenade, position, respawn_time);
            }
            ItemSpawnType::Ability(ua) => {
                self.universal_pickups.spawn(ua, position, respawn_time);
            }
            ItemSpawnType::Random => {
                let roll = rand::thread_rng().gen_range(0..6);
                match roll {
                    0 => {
                        self.world_items
                            .spawn(ConsumableType::Health, position, respawn_time);
                    }
                    1 => {
                        self.world_items.spawn(
                            ConsumableType::Ammo(AmmoType::Light),
                            position,
                            respawn_time,
                        );
                    }
                    2 => {
                        self.world_items
                            .spawn(ConsumableType::Armor, position, respawn_time);
                    }
                    3 => {
                        self.world_items
                            .spawn(ConsumableType::Grenade, position, respawn_time);
                    }
                    _ => {
                        let abilities = [
                            UniversalAbility::Medkit,
                            UniversalAbility::SpeedBoost,
                            UniversalAbility::DamageBoost,
                        ];
                        let ability = abilities[rand::thread_rng().gen_range(0..abilities.len())];
                        self.universal_pickups
                            .spawn(ability, position, respawn_time);
                    }
                }
            }
        }
    }

    pub fn from_spawn_clusters(
        spawn_clusters: &[(Vec3, Faction)],
        config: ItemSpawnConfig,
    ) -> Self {
        let mut system = Self::new();
        system.config = config;

        let mut rng = rand::thread_rng();

        for &(position, faction) in spawn_clusters {
            let offset = Vec3::new(rng.gen_range(-10.0..10.0), 0.0, rng.gen_range(-10.0..10.0));
            let spawn_pos = position + offset;

            system.register_spawn_point(spawn_pos, ItemSpawnType::Health);

            if rng.gen_bool(0.7) {
                system.register_spawn_point(
                    spawn_pos + Vec3::new(3.0, 0.0, 0.0),
                    ItemSpawnType::Ammo,
                );
            }

            if rng.gen_bool(0.5) {
                system.register_spawn_point(
                    spawn_pos + Vec3::new(-3.0, 0.0, 0.0),
                    ItemSpawnType::Armor,
                );
            }

            if rng.gen_bool(0.4) {
                let grenade_type = match faction {
                    Faction::Stormguard => GrenadeType::Frag,
                    Faction::Ironclad => GrenadeType::Incendiary,
                    Faction::Shadowtech => GrenadeType::Flash,
                    Faction::TheLattice => GrenadeType::Lattice,
                };
                system.register_spawn_point(
                    spawn_pos + Vec3::new(0.0, 0.0, 3.0),
                    ItemSpawnType::Grenade(grenade_type),
                );
            }

            if rng.gen_bool(0.3) {
                let ability = match faction {
                    Faction::Stormguard => UniversalAbility::SpeedBoost,
                    Faction::Ironclad => UniversalAbility::ShieldBubble,
                    Faction::Shadowtech => UniversalAbility::Invisibility,
                    Faction::TheLattice => UniversalAbility::Adrenaline,
                };
                system.register_spawn_point(
                    spawn_pos + Vec3::new(0.0, 0.0, -3.0),
                    ItemSpawnType::Ability(ability),
                );
            }
        }

        system
    }

    pub fn try_pickup(
        &mut self,
        position: Vec3,
        player_faction: WeaponFaction,
        player_class: Option<&str>,
        health: &mut crate::game::items::HealthComponent,
        armor: &mut crate::game::items::ArmorComponent,
        ammo: &mut crate::game::items::AmmoInventory,
    ) -> Option<ConsumableType> {
        self.world_items
            .try_pickup(position, player_faction, player_class, health, armor, ammo)
    }

    pub fn try_ability_pickup(
        &mut self,
        position: Vec3,
        abilities: &mut crate::game::items::abilities::PlayerAbilities,
    ) -> Option<UniversalAbility> {
        self.universal_pickups.try_pickup(position, abilities)
    }

    pub fn update(&mut self, dt: f32) {
        self.world_items.update(dt);
        self.universal_pickups.update(dt);
    }

    pub fn world_manager(&self) -> &WorldItemManager {
        &self.world_items
    }

    pub fn universal_manager(&self) -> &UniversalPickupManager {
        &self.universal_pickups
    }

    pub fn world_manager_mut(&mut self) -> &mut WorldItemManager {
        &mut self.world_items
    }

    pub fn universal_manager_mut(&mut self) -> &mut UniversalPickupManager {
        &mut self.universal_pickups
    }

    pub fn spawn_points(&self) -> &[ItemSpawnPoint] {
        &self.spawn_points
    }

    pub fn active_pickup_count(&self) -> usize {
        self.world_items.get_active_pickups().len()
            + self
                .universal_pickups
                .get_pickups()
                .iter()
                .filter(|p| p.is_active)
                .count()
    }
}
