//! Universal abilities - usable pickups for all factions.
//! Think tactical items that any class/faction can pick up and use.

use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum UniversalAbility {
    Radar,
    SpeedBoost,
    DamageBoost,
    Invisibility,
    DoubleJump,
    RapidFire,
    ShieldBubble,
    NightVision,
    Adrenaline,
    ResurrectionToken,
    DeployableTurret,
    Medkit,
    AmmoPack,
    ArmorPlate,
    GrenadePack,
}

impl UniversalAbility {
    pub fn cooldown(&self) -> f32 {
        match self {
            UniversalAbility::Radar => 45.0,
            UniversalAbility::SpeedBoost => 30.0,
            UniversalAbility::DamageBoost => 40.0,
            UniversalAbility::Invisibility => 60.0,
            UniversalAbility::DoubleJump => 20.0,
            UniversalAbility::RapidFire => 35.0,
            UniversalAbility::ShieldBubble => 50.0,
            UniversalAbility::NightVision => 90.0,
            UniversalAbility::Adrenaline => 25.0,
            UniversalAbility::ResurrectionToken => 120.0,
            UniversalAbility::DeployableTurret => 60.0,
            UniversalAbility::Medkit => 15.0,
            UniversalAbility::AmmoPack => 20.0,
            UniversalAbility::ArmorPlate => 25.0,
            UniversalAbility::GrenadePack => 30.0,
        }
    }

    pub fn duration(&self) -> f32 {
        match self {
            UniversalAbility::Radar => 10.0,
            UniversalAbility::SpeedBoost => 8.0,
            UniversalAbility::DamageBoost => 10.0,
            UniversalAbility::Invisibility => 5.0,
            UniversalAbility::DoubleJump => 0.0,
            UniversalAbility::RapidFire => 8.0,
            UniversalAbility::ShieldBubble => 6.0,
            UniversalAbility::NightVision => 30.0,
            UniversalAbility::Adrenaline => 0.0,
            UniversalAbility::ResurrectionToken => 0.0,
            UniversalAbility::DeployableTurret => 20.0,
            UniversalAbility::Medkit => 0.0,
            UniversalAbility::AmmoPack => 0.0,
            UniversalAbility::ArmorPlate => 0.0,
            UniversalAbility::GrenadePack => 0.0,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            UniversalAbility::Radar => "Tactical Radar",
            UniversalAbility::SpeedBoost => "Speed Stim",
            UniversalAbility::DamageBoost => "Damage Amplifier",
            UniversalAbility::Invisibility => "Cloaking Device",
            UniversalAbility::DoubleJump => "Jump Booster",
            UniversalAbility::RapidFire => "Overcharge Module",
            UniversalAbility::ShieldBubble => "Shield Generator",
            UniversalAbility::NightVision => "NVG Module",
            UniversalAbility::Adrenaline => "Adrenaline Shot",
            UniversalAbility::ResurrectionToken => " revival Token",
            UniversalAbility::DeployableTurret => "Deployable Turret",
            UniversalAbility::Medkit => "Medkit",
            UniversalAbility::AmmoPack => "Ammo Pack",
            UniversalAbility::ArmorPlate => "Armor Plate",
            UniversalAbility::GrenadePack => "Grenade Bundle",
        }
    }

    pub fn icon_hint(&self) -> &'static str {
        match self {
            UniversalAbility::Radar => "[R]",
            UniversalAbility::SpeedBoost => "[S]",
            UniversalAbility::DamageBoost => "[D]",
            UniversalAbility::Invisibility => "[I]",
            UniversalAbility::DoubleJump => "[J]",
            UniversalAbility::RapidFire => "[F]",
            UniversalAbility::ShieldBubble => "[B]",
            UniversalAbility::NightVision => "[N]",
            UniversalAbility::Adrenaline => "[A]",
            UniversalAbility::ResurrectionToken => "[X]",
            UniversalAbility::DeployableTurret => "[T]",
            UniversalAbility::Medkit => "[+]",
            UniversalAbility::AmmoPack => "[*]",
            UniversalAbility::ArmorPlate => "[#]",
            UniversalAbility::GrenadePack => "[G]",
        }
    }

    pub fn is_instant(&self) -> bool {
        self.duration() == 0.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityUse {
    pub ability: UniversalAbility,
    pub is_ready: bool,
    pub cooldown_remaining: f32,
    pub duration_remaining: f32,
    pub is_active: bool,
}

impl AbilityUse {
    pub fn new(ability: UniversalAbility) -> Self {
        Self {
            ability,
            is_ready: true,
            cooldown_remaining: 0.0,
            duration_remaining: 0.0,
            is_active: false,
        }
    }

    pub fn can_use(&self) -> bool {
        self.is_ready && self.cooldown_remaining <= 0.0 && !self.is_active
    }

    pub fn use_ability(&mut self) -> bool {
        if !self.can_use() {
            return false;
        }

        self.is_ready = false;
        self.is_active = true;
        self.duration_remaining = self.ability.duration();
        self.cooldown_remaining = self.ability.cooldown();
        true
    }

    pub fn update(&mut self, dt: f32) {
        if self.cooldown_remaining > 0.0 {
            self.cooldown_remaining -= dt;
            if self.cooldown_remaining <= 0.0 {
                self.cooldown_remaining = 0.0;
                self.is_ready = true;
            }
        }

        if self.is_active && self.duration_remaining > 0.0 {
            self.duration_remaining -= dt;
            if self.duration_remaining <= 0.0 {
                self.duration_remaining = 0.0;
                self.is_active = false;
            }
        }
    }

    pub fn reset(&mut self) {
        self.is_ready = true;
        self.cooldown_remaining = 0.0;
        self.duration_remaining = 0.0;
        self.is_active = false;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBuff {
    pub ability: UniversalAbility,
    pub duration_remaining: f32,
    pub strength: f32,
}

impl ActiveBuff {
    pub fn new(ability: UniversalAbility, strength: f32) -> Self {
        Self {
            ability,
            duration_remaining: ability.duration(),
            strength,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.duration_remaining -= dt;
    }

    pub fn is_active(&self) -> bool {
        self.duration_remaining > 0.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityStats {
    pub speed_multiplier: f32,
    pub damage_multiplier: f32,
    pub invisibility: f32,
    pub extra_jumps: i32,
    pub fire_rate_multiplier: f32,
    pub shield_health: f32,
    pub night_vision: bool,
    pub instant_health: f32,
    pub instant_ammo: u32,
    pub instant_armor: f32,
}

impl Default for AbilityStats {
    fn default() -> Self {
        Self::new()
    }
}

impl AbilityStats {
    pub fn new() -> Self {
        Self {
            speed_multiplier: 1.0,
            damage_multiplier: 1.0,
            invisibility: 0.0,
            extra_jumps: 0,
            fire_rate_multiplier: 1.0,
            shield_health: 0.0,
            night_vision: false,
            instant_health: 0.0,
            instant_ammo: 0,
            instant_armor: 0.0,
        }
    }

    pub fn from_buffs(buffs: &[ActiveBuff]) -> Self {
        let mut stats = Self::new();

        for buff in buffs {
            match buff.ability {
                UniversalAbility::SpeedBoost => {
                    stats.speed_multiplier = 1.5 * buff.strength;
                }
                UniversalAbility::DamageBoost => {
                    stats.damage_multiplier = 1.5 * buff.strength;
                }
                UniversalAbility::Invisibility => {
                    stats.invisibility = 0.9 * buff.strength;
                }
                UniversalAbility::DoubleJump => {
                    stats.extra_jumps = 1;
                }
                UniversalAbility::RapidFire => {
                    stats.fire_rate_multiplier = 2.0 * buff.strength;
                }
                UniversalAbility::ShieldBubble => {
                    stats.shield_health = 100.0 * buff.strength;
                }
                UniversalAbility::NightVision => {
                    stats.night_vision = true;
                }
                _ => {}
            }
        }

        stats
    }
}

pub struct PlayerAbilities {
    slots: Vec<AbilityUse>,
    active_buffs: Vec<ActiveBuff>,
}

impl Default for PlayerAbilities {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayerAbilities {
    pub fn new() -> Self {
        Self {
            slots: Vec::with_capacity(3),
            active_buffs: Vec::new(),
        }
    }

    pub fn add_ability(&mut self, ability: UniversalAbility) {
        if self.slots.len() < 3 && !self.has_ability(ability) {
            self.slots.push(AbilityUse::new(ability));
        }
    }

    pub fn remove_ability(&mut self, ability: UniversalAbility) {
        self.slots.retain(|s| s.ability != ability);
    }

    pub fn has_ability(&self, ability: UniversalAbility) -> bool {
        self.slots.iter().any(|s| s.ability == ability)
    }

    pub fn use_ability(&mut self, slot: usize) -> Option<UniversalAbility> {
        if let Some(ability_use) = self.slots.get_mut(slot) {
            if ability_use.use_ability() {
                let ability = ability_use.ability;

                if !ability.is_instant() {
                    let buff = ActiveBuff::new(ability, 1.0);
                    self.active_buffs.push(buff);
                }

                return Some(ability);
            }
        }
        None
    }

    pub fn use_ability_by_type(&mut self, ability: UniversalAbility) -> bool {
        if let Some(slot) = self.slots.iter().position(|s| s.ability == ability) {
            return self.use_ability(slot).is_some();
        }
        false
    }

    pub fn get_stats(&self) -> AbilityStats {
        AbilityStats::from_buffs(&self.active_buffs)
    }

    pub fn update(&mut self, dt: f32) {
        for slot in &mut self.slots {
            slot.update(dt);
        }

        for buff in &mut self.active_buffs {
            buff.update(dt);
        }

        self.active_buffs.retain(|b| b.is_active());
    }

    pub fn get_active_buffs(&self) -> &[ActiveBuff] {
        &self.active_buffs
    }

    pub fn get_slots(&self) -> &[AbilityUse] {
        &self.slots
    }

    pub fn is_buff_active(&self, ability: UniversalAbility) -> bool {
        self.active_buffs.iter().any(|b| b.ability == ability)
    }

    pub fn clear(&mut self) {
        self.slots.clear();
        self.active_buffs.clear();
    }

    pub fn reset_all(&mut self) {
        for slot in &mut self.slots {
            slot.reset();
        }
        self.active_buffs.clear();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniversalPickup {
    pub ability: UniversalAbility,
    pub position: Vec3,
    pub is_active: bool,
    pub respawn_time: f32,
    pub respawn_timer: f32,
}

impl UniversalPickup {
    pub fn new(ability: UniversalAbility, position: Vec3, respawn_time: f32) -> Self {
        Self {
            ability,
            position,
            is_active: true,
            respawn_time,
            respawn_timer: 0.0,
        }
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

pub struct UniversalPickupManager {
    pickups: Vec<UniversalPickup>,
    pickup_range: f32,
}

impl Default for UniversalPickupManager {
    fn default() -> Self {
        Self::new()
    }
}

impl UniversalPickupManager {
    pub fn new() -> Self {
        Self {
            pickups: Vec::new(),
            pickup_range: 2.0,
        }
    }

    pub fn spawn(&mut self, ability: UniversalAbility, position: Vec3, respawn_time: f32) {
        self.pickups
            .push(UniversalPickup::new(ability, position, respawn_time));
    }

    pub fn try_pickup(
        &mut self,
        position: Vec3,
        abilities: &mut PlayerAbilities,
    ) -> Option<UniversalAbility> {
        for pickup in &mut self.pickups {
            if pickup.is_in_range(position, self.pickup_range) {
                let ability = pickup.ability;
                abilities.add_ability(ability);
                pickup.pickup();
                return Some(ability);
            }
        }
        None
    }

    pub fn update(&mut self, dt: f32) {
        for pickup in &mut self.pickups {
            pickup.update(dt);
        }
    }

    pub fn get_pickups(&self) -> &[UniversalPickup] {
        &self.pickups
    }

    pub fn clear(&mut self) {
        self.pickups.clear();
    }
}
