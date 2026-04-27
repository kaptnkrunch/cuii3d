//! Loadout system - player loadout management.

use serde::{Deserialize, Serialize};

use crate::game::weapons::grenades::{GrenadeInventory, GrenadeType};
use crate::game::weapons::{Weapon, WeaponFaction};

/// Player loadout
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Loadout {
    pub primary: Weapon,
    pub secondary: Weapon,
    pub melee: Weapon,
    pub tactical: TacticalAbility,
    pub ultimate: UltimateAbility,
    pub slot_index: u8,
    pub grenade_inventory: GrenadeInventory,
}

impl Default for Loadout {
    fn default() -> Self {
        Self::new(
            Weapon::stormguard_smg(),
            Weapon::ironclad_shotgun(),
            Weapon::combat_knife(),
            TacticalAbility::Grenade(GrenadeType::Frag),
            UltimateAbility::Swarm,
        )
    }
}

impl Loadout {
    pub fn new(
        primary: Weapon,
        secondary: Weapon,
        melee: Weapon,
        tactical: TacticalAbility,
        ultimate: UltimateAbility,
    ) -> Self {
        Self {
            primary,
            secondary,
            melee,
            tactical,
            ultimate,
            slot_index: 0,
            grenade_inventory: GrenadeInventory::new(),
        }
    }

    pub fn for_faction(faction: WeaponFaction) -> Self {
        let (primary, secondary, melee, tactical, ultimate) = match faction {
            WeaponFaction::Stormguard => (
                Weapon::stormguard_smg(),
                Weapon::ironclad_shotgun(),
                Weapon::combat_knife(),
                TacticalAbility::Dash,
                UltimateAbility::Swarm,
            ),
            WeaponFaction::Ironclad => (
                Weapon::ironclad_shotgun(),
                Weapon::shadowtech_sniper(),
                Weapon::wrench(),
                TacticalAbility::ShieldWall,
                UltimateAbility::Fortress,
            ),
            WeaponFaction::Shadowtech => (
                Weapon::shadowtech_sniper(),
                Weapon::stormguard_smg(),
                Weapon::energy_blade(),
                TacticalAbility::Cloak,
                UltimateAbility::Replicate,
            ),
            WeaponFaction::Universal => (
                Weapon::stormguard_smg(),
                Weapon::ironclad_shotgun(),
                Weapon::combat_knife(),
                TacticalAbility::Medkit,
                UltimateAbility::Swarm,
            ),
        };
        Self::new(primary, secondary, melee, tactical, ultimate)
    }

    pub fn throw_grenade(&mut self, grenade_type: GrenadeType) -> bool {
        self.grenade_inventory.use_grenade(grenade_type)
    }

    pub fn has_grenade(&self, grenade_type: GrenadeType) -> bool {
        self.grenade_inventory.count(grenade_type) > 0
    }

    pub fn grenade_types_available(&self) -> Vec<GrenadeType> {
        let mut types = Vec::new();
        if self.has_grenade(GrenadeType::Frag) {
            types.push(GrenadeType::Frag);
        }
        if self.has_grenade(GrenadeType::Flash) {
            types.push(GrenadeType::Flash);
        }
        if self.has_grenade(GrenadeType::Smoke) {
            types.push(GrenadeType::Smoke);
        }
        if self.has_grenade(GrenadeType::Incendiary) {
            types.push(GrenadeType::Incendiary);
        }
        if self.has_grenade(GrenadeType::Lattice) {
            types.push(GrenadeType::Lattice);
        }
        types
    }

    pub fn set_slot(&mut self, slot: u8) {
        self.slot_index = slot;
    }
}

/// Tactical abilities per faction
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum TacticalAbility {
    Dash,
    ShieldWall,
    Cloak,
    Medkit,
    Grenade(GrenadeType),
}

impl TacticalAbility {
    pub fn cooldown(&self) -> f32 {
        match self {
            TacticalAbility::Dash => 8.0,
            TacticalAbility::ShieldWall => 15.0,
            TacticalAbility::Cloak => 20.0,
            TacticalAbility::Medkit => 25.0,
            TacticalAbility::Grenade(_) => 0.5,
        }
    }

    pub fn for_faction(faction: WeaponFaction) -> Self {
        match faction {
            WeaponFaction::Stormguard => TacticalAbility::Dash,
            WeaponFaction::Ironclad => TacticalAbility::ShieldWall,
            WeaponFaction::Shadowtech => TacticalAbility::Cloak,
            WeaponFaction::Universal => TacticalAbility::Medkit,
        }
    }

    pub fn is_grenade(&self) -> bool {
        matches!(self, TacticalAbility::Grenade(_))
    }

    pub fn grenade_type(&self) -> Option<GrenadeType> {
        match self {
            TacticalAbility::Grenade(gt) => Some(*gt),
            _ => None,
        }
    }
}

/// Ultimate abilities per faction
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum UltimateAbility {
    Swarm,
    Fortress,
    Replicate,
    Orbital,
    Nuke,
}

impl UltimateAbility {
    pub fn charge_required(&self) -> u32 {
        match self {
            UltimateAbility::Swarm => 1000,
            UltimateAbility::Fortress => 1500,
            UltimateAbility::Replicate => 1200,
            UltimateAbility::Orbital => 2000,
            UltimateAbility::Nuke => 3000,
        }
    }

    pub fn for_faction(faction: WeaponFaction) -> Self {
        match faction {
            WeaponFaction::Stormguard => UltimateAbility::Swarm,
            WeaponFaction::Ironclad => UltimateAbility::Fortress,
            WeaponFaction::Shadowtech => UltimateAbility::Replicate,
            WeaponFaction::Universal => UltimateAbility::Orbital,
        }
    }
}

/// Loadout slot index
pub const MAX_LOADOUT_SLOTS: u8 = 4;

/// Loadout manager for CRUD operations
#[derive(Debug, Default)]
pub struct LoadoutManager {
    loadouts: Vec<Loadout>,
    active_slot: u8,
}

impl LoadoutManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_loadout(&mut self, loadout: Loadout) {
        if self.loadouts.len() < MAX_LOADOUT_SLOTS as usize {
            self.loadouts.push(loadout);
        }
    }

    pub fn get_loadout(&self, slot: u8) -> Option<&Loadout> {
        self.loadouts.get(slot as usize)
    }

    pub fn get_loadout_mut(&mut self, slot: u8) -> Option<&mut Loadout> {
        self.loadouts.get_mut(slot as usize)
    }

    pub fn remove_loadout(&mut self, slot: u8) {
        if slot < self.loadouts.len() as u8 {
            self.loadouts.remove(slot as usize);
        }
    }

    pub fn set_active(&mut self, slot: u8) {
        if slot < self.loadouts.len() as u8 {
            self.active_slot = slot;
        }
    }

    pub fn active(&self) -> Option<&Loadout> {
        self.loadouts.get(self.active_slot as usize)
    }

    pub fn count(&self) -> u8 {
        self.loadouts.len() as u8
    }

    pub fn export_code(&self, slot: u8) -> Option<String> {
        self.get_loadout(slot).map(|l| format!("LOADOUT:{:?}", l))
    }

    pub fn import_code(&mut self, _code: &str) -> bool {
        false
    }
}
