//! Weapon definitions and database.

use super::{Weapon, WeaponAttachment, WeaponCategory, WeaponFaction};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: &'static str,
    pub name: &'static str,
    pub damage: f32,
    pub fire_rate: f32,
    pub range: f32,
    pub ammo: u32,
    pub speed: f32,
    pub category: WeaponCategory,
    pub faction: WeaponFaction,
}

pub struct WeaponDatabase;

impl WeaponDatabase {
    pub fn get_weapon(id: &str) -> Option<Weapon> {
        match id {
            "stormguard_smg" => Some(Weapon::stormguard_smg()),
            "ironclad_shotgun" => Some(Weapon::ironclad_shotgun()),
            "shadowtech_sniper" => Some(Weapon::shadowtech_sniper()),
            "combat_knife" => Some(Weapon::combat_knife()),
            "wrench" => Some(Weapon::wrench()),
            "energy_blade" => Some(Weapon::energy_blade()),
            _ => None,
        }
    }

    pub fn all_weapons() -> Vec<WeaponDef> {
        vec![
            WeaponDef {
                id: "stormguard_smg",
                name: "VX-7 Storm SMG",
                damage: 18.0,
                fire_rate: 10.0,
                range: 40.0,
                ammo: 30,
                speed: 80.0,
                category: WeaponCategory::Primary,
                faction: WeaponFaction::Stormguard,
            },
            WeaponDef {
                id: "ironclad_shotgun",
                name: "VK-12 Breacher",
                damage: 55.0,
                fire_rate: 1.5,
                range: 15.0,
                ammo: 8,
                speed: 30.0,
                category: WeaponCategory::Primary,
                faction: WeaponFaction::Ironclad,
            },
            WeaponDef {
                id: "shadowtech_sniper",
                name: "Spectre-7",
                damage: 95.0,
                fire_rate: 0.6,
                range: 200.0,
                ammo: 5,
                speed: 200.0,
                category: WeaponCategory::Primary,
                faction: WeaponFaction::Shadowtech,
            },
            WeaponDef {
                id: "combat_knife",
                name: "Combat Knife",
                damage: 45.0,
                fire_rate: 2.0,
                range: 2.0,
                ammo: 0,
                speed: 100.0,
                category: WeaponCategory::Melee,
                faction: WeaponFaction::Stormguard,
            },
            WeaponDef {
                id: "wrench",
                name: "Heavy Wrench",
                damage: 65.0,
                fire_rate: 1.0,
                range: 2.0,
                ammo: 0,
                speed: 60.0,
                category: WeaponCategory::Melee,
                faction: WeaponFaction::Ironclad,
            },
            WeaponDef {
                id: "energy_blade",
                name: "Energy Blade",
                damage: 55.0,
                fire_rate: 1.5,
                range: 2.0,
                ammo: 0,
                speed: 80.0,
                category: WeaponCategory::Melee,
                faction: WeaponFaction::Shadowtech,
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentDef {
    pub id: &'static str,
    pub name: &'static str,
}

pub struct AttachmentDatabase;

impl AttachmentDatabase {
    pub fn barrel_attachments() -> Vec<AttachmentDef> {
        vec![
            AttachmentDef {
                id: "barrel_short",
                name: "Short Barrel",
            },
            AttachmentDef {
                id: "barrel_long",
                name: "Long Barrel",
            },
            AttachmentDef {
                id: "barrel_suppressed",
                name: "Suppressor",
            },
            AttachmentDef {
                id: "barrel_compensator",
                name: "Compensator",
            },
        ]
    }

    pub fn scope_attachments() -> Vec<AttachmentDef> {
        vec![
            AttachmentDef {
                id: "scope_iron",
                name: "Iron Sights",
            },
            AttachmentDef {
                id: "scope_reddot",
                name: "Red Dot",
            },
            AttachmentDef {
                id: "scope_holo",
                name: "Holographic",
            },
            AttachmentDef {
                id: "scope_acog",
                name: "ACOG 4x",
            },
            AttachmentDef {
                id: "scope_sniper",
                name: "8x Sniper",
            },
        ]
    }

    pub fn magazine_attachments() -> Vec<AttachmentDef> {
        vec![
            AttachmentDef {
                id: "mag_standard",
                name: "Standard Mag",
            },
            AttachmentDef {
                id: "mag_extended",
                name: "Extended Mag",
            },
            AttachmentDef {
                id: "mag_drum",
                name: "Drum Mag",
            },
        ]
    }

    pub fn grip_attachments() -> Vec<AttachmentDef> {
        vec![
            AttachmentDef {
                id: "grip_standard",
                name: "Standard Grip",
            },
            AttachmentDef {
                id: "grip_angled",
                name: "Angled Grip",
            },
            AttachmentDef {
                id: "grip_vertical",
                name: "Vertical Grip",
            },
            AttachmentDef {
                id: "grip_tactical",
                name: "Tactical Grip",
            },
        ]
    }

    pub fn camos() -> Vec<AttachmentDef> {
        vec![
            AttachmentDef {
                id: "camo_default",
                name: "Default",
            },
            AttachmentDef {
                id: "camo_woodland",
                name: "Woodland",
            },
            AttachmentDef {
                id: "camo_desert",
                name: "Desert",
            },
            AttachmentDef {
                id: "camo_arctic",
                name: "Arctic",
            },
            AttachmentDef {
                id: "camo_urban",
                name: "Urban",
            },
            AttachmentDef {
                id: "camo_gold",
                name: "Gold",
            },
        ]
    }

    pub fn is_compatible(_weapon_id: &str, _attachment: &WeaponAttachment) -> bool {
        true
    }
}
