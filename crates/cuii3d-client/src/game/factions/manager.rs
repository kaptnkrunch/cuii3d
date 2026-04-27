//! FactionManager — tracks player→faction assignments and computes advantages.

use cuii3d_gateway::common::Faction;
use cuii3d_world::Entity;
use std::collections::HashMap;

#[derive(Default)]
pub struct FactionManager {
    pub players: HashMap<Entity, Faction>,
}

impl FactionManager {
    pub fn assign(&mut self, entity: Entity, faction: Faction) {
        self.players.insert(entity, faction);
    }

    pub fn get(&self, entity: Entity) -> Option<Faction> {
        self.players.get(&entity).copied()
    }

    pub fn damage_multiplier(&self, attacker: Entity, defender: Entity) -> f32 {
        let a = self.players.get(&attacker).copied().unwrap_or_default();
        let d = self.players.get(&defender).copied().unwrap_or_default();
        a.advantage_vs(&d)
    }
}
