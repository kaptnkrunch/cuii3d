//! Items system - consumables and world pickups.

pub mod abilities;
pub mod spawn;

use crate::game::weapons::WeaponFaction;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AmmoType {
    Light,
    Heavy,
    Sniper,
    Energy,
}

impl AmmoType {
    pub fn name(&self) -> &'static str {
        match self {
            AmmoType::Light => "Light Ammo",
            AmmoType::Heavy => "Heavy Ammo",
            AmmoType::Sniper => "Sniper Ammo",
            AmmoType::Energy => "Energy Cell",
        }
    }

    pub fn pickup_amount(&self) -> u32 {
        match self {
            AmmoType::Light => 30,
            AmmoType::Heavy => 8,
            AmmoType::Sniper => 5,
            AmmoType::Energy => 20,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConsumableType {
    Health,
    Ammo(AmmoType),
    Armor,
    Grenade,
}

impl ConsumableType {
    pub fn is_pickup(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmmoInventory {
    pub light: u32,
    pub heavy: u32,
    pub sniper: u32,
    pub energy: u32,
    pub max_light: u32,
    pub max_heavy: u32,
    pub max_sniper: u32,
    pub max_energy: u32,
}

impl Default for AmmoInventory {
    fn default() -> Self {
        Self::new()
    }
}

impl AmmoInventory {
    pub fn new() -> Self {
        Self {
            light: 120,
            heavy: 32,
            sniper: 20,
            energy: 60,
            max_light: 240,
            max_heavy: 64,
            max_sniper: 40,
            max_energy: 120,
        }
    }

    pub fn current(&self, ammo_type: AmmoType) -> u32 {
        match ammo_type {
            AmmoType::Light => self.light,
            AmmoType::Heavy => self.heavy,
            AmmoType::Sniper => self.sniper,
            AmmoType::Energy => self.energy,
        }
    }

    pub fn max(&self, ammo_type: AmmoType) -> u32 {
        match ammo_type {
            AmmoType::Light => self.max_light,
            AmmoType::Heavy => self.max_heavy,
            AmmoType::Sniper => self.max_sniper,
            AmmoType::Energy => self.max_energy,
        }
    }

    pub fn add(&mut self, ammo_type: AmmoType, amount: u32) -> u32 {
        let max = self.max(ammo_type);
        let current = self.current(ammo_type);
        let to_add = amount.min(max - current);

        match ammo_type {
            AmmoType::Light => self.light += to_add,
            AmmoType::Heavy => self.heavy += to_add,
            AmmoType::Sniper => self.sniper += to_add,
            AmmoType::Energy => self.energy += to_add,
        }

        to_add
    }

    pub fn consume(&mut self, ammo_type: AmmoType, amount: u32) -> bool {
        let current = self.current(ammo_type);
        if current >= amount {
            match ammo_type {
                AmmoType::Light => self.light -= amount,
                AmmoType::Heavy => self.heavy -= amount,
                AmmoType::Sniper => self.sniper -= amount,
                AmmoType::Energy => self.energy -= amount,
            }
            true
        } else {
            false
        }
    }

    pub fn refill_all(&mut self) {
        self.light = self.max_light;
        self.heavy = self.max_heavy;
        self.sniper = self.max_sniper;
        self.energy = self.max_energy;
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ArmorType {
    Light,
    Medium,
    Heavy,
}

impl ArmorType {
    pub fn max_armor(&self) -> f32 {
        match self {
            ArmorType::Light => 50.0,
            ArmorType::Medium => 100.0,
            ArmorType::Heavy => 150.0,
        }
    }

    pub fn regen_rate(&self) -> f32 {
        match self {
            ArmorType::Light => 8.0,
            ArmorType::Medium => 5.0,
            ArmorType::Heavy => 3.0,
        }
    }

    pub fn regen_delay(&self) -> f32 {
        match self {
            ArmorType::Light => 3.0,
            ArmorType::Medium => 5.0,
            ArmorType::Heavy => 8.0,
        }
    }

    pub fn damage_reduction(&self) -> f32 {
        match self {
            ArmorType::Light => 0.15,
            ArmorType::Medium => 0.25,
            ArmorType::Heavy => 0.40,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ArmorType::Light => "Light Armor",
            ArmorType::Medium => "Medium Armor",
            ArmorType::Heavy => "Heavy Armor",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArmorComponent {
    pub armor_type: ArmorType,
    pub current_armor: f32,
    pub time_since_damage: f32,
}

impl Default for ArmorComponent {
    fn default() -> Self {
        Self::new(ArmorType::Medium)
    }
}

impl ArmorComponent {
    pub fn new(armor_type: ArmorType) -> Self {
        Self {
            armor_type,
            current_armor: armor_type.max_armor(),
            time_since_damage: f32::MAX,
        }
    }

    pub fn max_armor(&self) -> f32 {
        self.armor_type.max_armor()
    }

    pub fn damage_reduction(&self) -> f32 {
        let base = self.armor_type.damage_reduction();

        if self.current_armor < self.max_armor() * 0.2 {
            base * 0.5
        } else {
            base
        }
    }

    pub fn take_damage(&mut self, damage: f32) -> f32 {
        let reduction = self.damage_reduction();
        let actual_damage = damage * (1.0 - reduction);

        self.current_armor -= damage * reduction;
        self.current_armor = self.current_armor.max(0.0);
        self.time_since_damage = 0.0;

        actual_damage
    }

    pub fn update(&mut self, dt: f32) {
        self.time_since_damage += dt;

        if self.time_since_damage >= self.armor_type.regen_delay() {
            let regen = self.armor_type.regen_rate() * dt;
            self.current_armor = (self.current_armor + regen).min(self.max_armor());
        }
    }

    pub fn is_broken(&self) -> bool {
        self.current_armor <= 0.0
    }

    pub fn repair(&mut self, amount: f32) {
        self.current_armor = (self.current_armor + amount).min(self.max_armor());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthComponent {
    pub max_health: f32,
    pub current_health: f32,
    pub regen_rate: f32,
    pub regen_delay: f32,
    pub time_since_damage: f32,
}

impl Default for HealthComponent {
    fn default() -> Self {
        Self::new(100.0)
    }
}

impl HealthComponent {
    pub fn new(max_health: f32) -> Self {
        Self {
            max_health,
            current_health: max_health,
            regen_rate: 2.0,
            regen_delay: 5.0,
            time_since_damage: f32::MAX,
        }
    }

    pub fn take_damage(&mut self, damage: f32) -> bool {
        self.current_health -= damage;
        self.time_since_damage = 0.0;
        self.current_health <= 0.0
    }

    pub fn heal(&mut self, amount: f32) -> f32 {
        let old_health = self.current_health;
        self.current_health = (self.current_health + amount).min(self.max_health);
        self.current_health - old_health
    }

    pub fn update(&mut self, dt: f32) {
        self.time_since_damage += dt;

        if self.time_since_damage >= self.regen_delay && self.current_health < self.max_health {
            self.current_health = (self.current_health + self.regen_rate * dt).min(self.max_health);
        }
    }

    pub fn is_alive(&self) -> bool {
        self.current_health > 0.0
    }

    pub fn health_percent(&self) -> f32 {
        self.current_health / self.max_health
    }

    pub fn armor_percent(&self) -> f32 {
        0.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldPickup {
    pub spawn_id: u64,
    pub pickup_type: ConsumableType,
    pub position: Vec3,
    pub is_active: bool,
    pub respawn_time: f32,
    pub respawn_timer: f32,
    pub faction_locked: Option<WeaponFaction>,
    pub class_locked: Option<String>,
}

impl WorldPickup {
    pub fn new(
        spawn_id: u64,
        pickup_type: ConsumableType,
        position: Vec3,
        respawn_time: f32,
    ) -> Self {
        Self {
            spawn_id,
            pickup_type,
            position,
            is_active: true,
            respawn_time,
            respawn_timer: 0.0,
            faction_locked: None,
            class_locked: None,
        }
    }

    pub fn with_faction_lock(mut self, faction: WeaponFaction) -> Self {
        self.faction_locked = Some(faction);
        self
    }

    pub fn with_class_lock(mut self, class: &str) -> Self {
        self.class_locked = Some(class.to_string());
        self
    }

    pub fn can_pickup(&self, player_faction: WeaponFaction, player_class: Option<&str>) -> bool {
        if let Some(ref locked_faction) = self.faction_locked {
            if *locked_faction != player_faction {
                return false;
            }
        }

        if let Some(ref locked_class) = self.class_locked {
            if let Some(class) = player_class {
                if class != locked_class {
                    return false;
                }
            } else {
                return false;
            }
        }

        true
    }

    pub fn pickup(&mut self) {
        self.is_active = false;
        self.respawn_timer = self.respawn_time;
    }

    pub fn update(&mut self, dt: f32) {
        if !self.is_active {
            self.respawn_timer -= dt;
            if self.respawn_timer <= 0.0 {
                self.is_active = true;
            }
        }
    }

    pub fn is_in_range(&self, position: Vec3, range: f32) -> bool {
        self.is_active && self.position.distance(position) <= range
    }
}

pub struct WorldItemManager {
    pickups: Vec<WorldPickup>,
    next_id: u64,
    pickup_range: f32,
}

impl Default for WorldItemManager {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldItemManager {
    pub fn new() -> Self {
        Self {
            pickups: Vec::new(),
            next_id: 0,
            pickup_range: 2.0,
        }
    }

    pub fn spawn(&mut self, pickup_type: ConsumableType, position: Vec3, respawn_time: f32) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let pickup = WorldPickup::new(id, pickup_type, position, respawn_time);
        self.pickups.push(pickup);
        id
    }

    pub fn spawn_faction_locked(
        &mut self,
        pickup_type: ConsumableType,
        position: Vec3,
        respawn_time: f32,
        faction: WeaponFaction,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let pickup =
            WorldPickup::new(id, pickup_type, position, respawn_time).with_faction_lock(faction);
        self.pickups.push(pickup);
        id
    }

    pub fn try_pickup(
        &mut self,
        position: Vec3,
        player_faction: WeaponFaction,
        player_class: Option<&str>,
        health: &mut HealthComponent,
        armor: &mut ArmorComponent,
        ammo: &mut AmmoInventory,
    ) -> Option<ConsumableType> {
        for pickup in &mut self.pickups {
            if pickup.is_in_range(position, self.pickup_range)
                && pickup.can_pickup(player_faction, player_class)
            {
                match pickup.pickup_type {
                    ConsumableType::Health => {
                        let healed = health.heal(50.0);
                        if healed > 0.0 {
                            pickup.pickup();
                            return Some(ConsumableType::Health);
                        }
                    }
                    ConsumableType::Armor => {
                        armor.repair(50.0);
                        pickup.pickup();
                        return Some(ConsumableType::Armor);
                    }
                    ConsumableType::Ammo(ammo_type) => {
                        let added = ammo.add(ammo_type, ammo_type.pickup_amount());
                        if added > 0 {
                            pickup.pickup();
                            return Some(ConsumableType::Ammo(ammo_type));
                        }
                    }
                    ConsumableType::Grenade => {
                        pickup.pickup();
                        return Some(ConsumableType::Grenade);
                    }
                }
            }
        }
        None
    }

    pub fn update(&mut self, dt: f32) {
        for pickup in &mut self.pickups {
            pickup.update(dt);
        }
    }

    pub fn get_pickups(&self) -> &[WorldPickup] {
        &self.pickups
    }

    pub fn get_active_pickups(&self) -> Vec<&WorldPickup> {
        self.pickups.iter().filter(|p| p.is_active).collect()
    }

    pub fn clear(&mut self) {
        self.pickups.clear();
    }

    pub fn count(&self) -> usize {
        self.pickups.len()
    }
}
