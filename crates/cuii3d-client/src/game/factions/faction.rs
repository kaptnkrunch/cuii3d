//! Faction logic and components.

use serde::{Deserialize, Serialize};
use cuii3d_gateway::common::Faction;

// Faction enum moved to cuii3d-common

/// Per-entity faction tag stored in ECS.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FactionComponent {
    pub faction: Faction,
    pub team: u8,
}

impl FactionComponent {
    pub fn new(faction: Faction, team: u8) -> Self {
        Self { faction, team }
    }

    pub fn get_ability(&self) -> Ability {
        match self.faction {
            Faction::Stormguard => Ability::Dash {
                cooldown: 3.0,
                speed: 25.0,
            },
            Faction::Ironclad => Ability::ShieldWall {
                cooldown: 8.0,
                duration: 4.0,
            },
            Faction::Shadowtech => Ability::Cloak {
                cooldown: 6.0,
                duration: 5.0,
            },
            Faction::TheLattice => Ability::Replicate { cooldown: 1.0 },
        }
    }
}

/// Hit location for damage calculation
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum HitLocation {
    Body,
    Head,
    Legs,
    Shield,
}

impl HitLocation {
    pub fn multiplier(&self) -> f32 {
        match self {
            HitLocation::Body => 1.0,
            HitLocation::Head => 2.5,
            HitLocation::Legs => 0.75,
            HitLocation::Shield => 0.5,
        }
    }

    pub fn is_crit(&self) -> bool {
        matches!(self, HitLocation::Head)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Ability {
    Dash { cooldown: f32, speed: f32 },
    ShieldWall { cooldown: f32, duration: f32 },
    Cloak { cooldown: f32, duration: f32 },
    Replicate { cooldown: f32 },
}
