//! Ammo consumption and reload mechanics.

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
            AmmoType::Light => "Light",
            AmmoType::Heavy => "Heavy",
            AmmoType::Sniper => "Sniper",
            AmmoType::Energy => "Energy",
        }
    }

    pub fn from_weapon_category(category: &str) -> Self {
        match category {
            "smg" | "pistol" => AmmoType::Light,
            "shotgun" | "lmg" => AmmoType::Heavy,
            "sniper" => AmmoType::Sniper,
            "energy" => AmmoType::Energy,
            _ => AmmoType::Light,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmmoState {
    pub current: u32,
    pub max: u32,
    pub reserve: u32,
    pub max_reserve: u32,
    pub ammo_type: AmmoType,
}

impl AmmoState {
    pub fn new(max: u32, max_reserve: u32, ammo_type: AmmoType) -> Self {
        Self {
            current: max,
            max,
            reserve: max_reserve,
            max_reserve,
            ammo_type,
        }
    }

    pub fn can_fire(&self) -> bool {
        self.current > 0
    }

    pub fn consume_round(&mut self) -> bool {
        if self.current > 0 {
            self.current -= 1;
            true
        } else {
            false
        }
    }

    pub fn reload(&mut self) -> bool {
        if self.reserve == 0 {
            return false;
        }

        let needed = self.max - self.current;
        let available = self.reserve.min(needed);

        self.current += available;
        self.reserve -= available;

        available > 0
    }

    pub fn needs_reload(&self) -> bool {
        self.current == 0 && self.reserve > 0
    }

    pub fn add_reserve(&mut self, amount: u32) -> u32 {
        let added = amount.min(self.max_reserve - self.reserve);
        self.reserve += added;
        added
    }

    pub fn is_empty(&self) -> bool {
        self.current == 0 && self.reserve == 0
    }

    pub fn total_ammo(&self) -> u32 {
        self.current + self.reserve
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponState {
    pub weapon_id: String,
    pub ammo: AmmoState,
    pub is_reloading: bool,
    pub reload_timer: f32,
    pub last_fire_time: f32,
}

impl WeaponState {
    pub fn new(weapon_id: String, max_ammo: u32, max_reserve: u32, ammo_type: AmmoType) -> Self {
        Self {
            weapon_id,
            ammo: AmmoState::new(max_ammo, max_reserve, ammo_type),
            is_reloading: false,
            reload_timer: 0.0,
            last_fire_time: 0.0,
        }
    }

    pub fn can_fire(&self) -> bool {
        !self.is_reloading && self.ammo.can_fire()
    }

    pub fn fire(&mut self, current_time: f32, fire_rate: f32) -> bool {
        if !self.can_fire() {
            return false;
        }

        let time_since_last = current_time - self.last_fire_time;
        let fire_interval = 1.0 / fire_rate;

        if time_since_last >= fire_interval {
            if self.ammo.consume_round() {
                self.last_fire_time = current_time;
                return true;
            }
        }

        false
    }

    pub fn start_reload(&mut self, reload_time: f32) -> bool {
        if self.is_reloading || self.ammo.needs_reload() {
            return false;
        }

        if self.ammo.current == self.ammo.max {
            return false;
        }

        self.is_reloading = true;
        self.reload_timer = reload_time;
        true
    }

    pub fn update(&mut self, dt: f32) {
        if self.is_reloading {
            self.reload_timer -= dt;
            if self.reload_timer <= 0.0 {
                self.is_reloading = false;
                self.reload_timer = 0.0;
                self.ammo.reload();
            }
        }
    }

    pub fn refill(&mut self) {
        self.ammo.current = self.ammo.max;
        self.ammo.reserve = self.ammo.max_reserve;
        self.is_reloading = false;
        self.reload_timer = 0.0;
    }
}

pub struct AmmoManager {
    weapons: Vec<WeaponState>,
    active_weapon: usize,
}

impl Default for AmmoManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AmmoManager {
    pub fn new() -> Self {
        Self {
            weapons: Vec::with_capacity(3),
            active_weapon: 0,
        }
    }

    pub fn add_weapon(&mut self, state: WeaponState) {
        self.weapons.push(state);
    }

    pub fn set_active(&mut self, index: usize) {
        if index < self.weapons.len() {
            self.active_weapon = index;
        }
    }

    pub fn active_weapon(&self) -> Option<&WeaponState> {
        self.weapons.get(self.active_weapon)
    }

    pub fn active_weapon_mut(&mut self) -> Option<&mut WeaponState> {
        self.weapons.get_mut(self.active_weapon)
    }

    pub fn fire_active(&mut self, current_time: f32, fire_rate: f32) -> bool {
        if let Some(weapon) = self.active_weapon_mut() {
            weapon.fire(current_time, fire_rate)
        } else {
            false
        }
    }

    pub fn reload_active(&mut self, reload_time: f32) -> bool {
        if let Some(weapon) = self.active_weapon_mut() {
            weapon.start_reload(reload_time)
        } else {
            false
        }
    }

    pub fn update(&mut self, dt: f32) {
        for weapon in &mut self.weapons {
            weapon.update(dt);
        }
    }

    pub fn refill_all(&mut self) {
        for weapon in &mut self.weapons {
            weapon.refill();
        }
    }

    pub fn get_weapons(&self) -> &[WeaponState] {
        &self.weapons
    }
}
