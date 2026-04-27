//! LivingBeing AI integration with Behavior Trees.

use crate::behavior_tree::{ActionResult, BehaviorTree, BehaviorTreeBuilder, NodeResult};
use super::super::utility::UtilityDecisionMaker;
use super::living_being::LivingBeing;
use crate::behavior_tree::context::BTContext;
use cuii3d_common::Faction;
use std::collections::HashMap;

pub struct LivingBeingAI {
    pub bt_trees: HashMap<Faction, BehaviorTree>,
    pub utility_ai: HashMap<Faction, UtilityDecisionMaker>,
    pub current_target: Option<glam::Vec3>,
}

impl LivingBeingAI {
    pub fn new() -> Self {
        let mut ai = Self {
            bt_trees: HashMap::new(),
            utility_ai: HashMap::new(),
            current_target: None,
        };
        ai.create_faction_trees();
        ai
    }

    fn create_faction_trees(&mut self) {
        self.bt_trees
            .insert(Faction::Stormguard, Self::stormguard_tree());
        self.bt_trees
            .insert(Faction::Ironclad, Self::ironclad_tree());
        self.bt_trees
            .insert(Faction::Shadowtech, Self::shadowtech_tree());
        self.bt_trees
            .insert(Faction::TheLattice, Self::lattice_tree());
    }

    fn stormguard_tree() -> BehaviorTree {
        BehaviorTreeBuilder::new("Stormguard")
            .sequence()
            .check("is_alive", behaviors::condition_is_alive)
            .action("scan_enemies", |_ctx| {
                // Placeholder for scanning
                ActionResult::Success
            })
            .selector()
            .action("engage_nearest", |ctx| behaviors::action_attack(ctx))
            .action("patrol", |ctx| behaviors::action_patrol(ctx))
            .end()
            .end()
            .build()
    }

    fn ironclad_tree() -> BehaviorTree {
        BehaviorTreeBuilder::new("Ironclad")
            .sequence()
            .check("is_alive", behaviors::condition_is_alive)
            .action("hold_position", |ctx| behaviors::action_hold_position(ctx))
            .selector()
            .action("defend_chokepoint", |_| ActionResult::Success)
            .action("support_ally", |_| ActionResult::Success)
            .end()
            .end()
            .build()
    }

    fn shadowtech_tree() -> BehaviorTree {
        BehaviorTreeBuilder::new("Shadowtech")
            .sequence()
            .check("is_alive", behaviors::condition_is_alive)
            .selector()
            .action("flank_enemy", |ctx| behaviors::action_flank_enemy(ctx))
            .action("cloak_and_strike", |ctx| {
                behaviors::action_cloak_and_strike(ctx)
            })
            .action("retreat_to_cover", |_| ActionResult::Success)
            .end()
            .end()
            .build()
    }

    fn lattice_tree() -> BehaviorTree {
        BehaviorTreeBuilder::new("TheLattice")
            .sequence()
            .check("is_alive", behaviors::condition_is_alive)
            .selector()
            .action("ca_state_machine", |_| ActionResult::Success)
            .action("swarm_behavior", |_| ActionResult::Success)
            .action("regenerate", |_| ActionResult::Success)
            .end()
            .end()
            .build()
    }

    pub fn execute(&mut self, being: &LivingBeing, context: &mut BTContext) -> NodeResult {
        let faction = being.faction;

        if let Some(tree) = self.bt_trees.get_mut(&faction) {
            context.living_being = Some(being.clone());
            tree.tick(context)
        } else {
            NodeResult::Failure
        }
    }

    pub fn execute_utility(
        &mut self,
        being: &LivingBeing,
        context: &mut BTContext,
    ) -> Option<&super::super::utility::UtilityAction> {
        let faction = being.faction;

        if let Some(decision_maker) = self.utility_ai.get_mut(&faction) {
            context.living_being = Some(being.clone());
            let action_idx = decision_maker.select_index(context);
            decision_maker.get_action(action_idx?)
        } else {
            None
        }
    }

    pub fn sync_ca_state(&mut self, being: &mut LivingBeing, ca_state: super::CellState) {
        being.state = ca_state;

        match ca_state {
            super::CellState::Swarming => {
                self.current_target = None;
            }
            super::CellState::Cloaked => {}
            super::CellState::Dying => {
                self.current_target = None;
            }
            _ => {}
        }
    }

    pub fn get_behavior_for_state(&self, being: &LivingBeing) -> &str {
        match (&being.faction, &being.state) {
            (Faction::Stormguard, _) => "aggressive_assault",
            (Faction::Ironclad, _) => "defensive_posture",
            (Faction::Shadowtech, super::CellState::Cloaked) => "stealth_assassin",
            (Faction::Shadowtech, _) => "flanking_maneuver",
            (Faction::TheLattice, super::CellState::Swarming) => "lattice_swarm",
            (Faction::TheLattice, super::CellState::Infected) => "lattice_infect",
            _ => "idle",
        }
    }
}

impl Default for LivingBeingAI {
    fn default() -> Self {
        Self::new()
    }
}

pub struct CABridge {
    ca_world: super::CellularAutomaton,
    entities: HashMap<u32, BeingRef>,
    ai_system: LivingBeingAI,
}

#[allow(dead_code)]
struct BeingRef {
    entity_id: u32,
    being: LivingBeing,
}

impl CABridge {
    pub fn new(_grid_size: u32) -> Self {
        Self {
            ca_world: super::CellularAutomaton::new(),
            entities: HashMap::new(),
            ai_system: LivingBeingAI::new(),
        }
    }

    pub fn spawn_from_ca(&mut self, entity_id: u32, being: LivingBeing) {
        self.entities
            .insert(entity_id, BeingRef { entity_id, being });
    }

    pub fn despawn(&mut self, entity_id: u32) {
        self.entities.remove(&entity_id);
    }

    pub fn tick_ca(&mut self) {
        self.ca_world.tick();

        for being_ref in self.entities.values_mut() {
            let ca_state = self.ca_world.get_state_at(
                being_ref.being.position.x as i32,
                being_ref.being.position.y as i32,
                being_ref.being.position.z as i32,
            );
            if let Some(state) = ca_state {
                self.ca_world
                    .apply_state_to_entity(&mut being_ref.being, state);
            }
        }
    }

    pub fn execute_ai(&mut self, entity_id: u32, context: &mut BTContext) -> NodeResult {
        if let Some(being_ref) = self.entities.get_mut(&entity_id) {
            self.ai_system.execute(&being_ref.being, context)
        } else {
            NodeResult::Failure
        }
    }

    pub fn get_being(&self, entity_id: u32) -> Option<&LivingBeing> {
        self.entities.get(&entity_id).map(|r| &r.being)
    }

    pub fn get_being_mut(&mut self, entity_id: u32) -> Option<&mut LivingBeing> {
        self.entities.get_mut(&entity_id).map(|r| &mut r.being)
    }
}

pub mod behaviors {
    use super::*;
    use crate::behavior_tree::context::Target;
    use crate::behavior_tree::ActionResult;
    use glam::Vec3;

    pub fn action_attack(context: &BTContext) -> ActionResult {
        if let Some(being) = &context.living_being {
            if let Target::Position(target) = context.target {
                let distance = (target - being.position).length();
                if distance < 50.0 {
                    return ActionResult::Success;
                }
            }
        }
        ActionResult::Failure
    }

    pub fn action_patrol(context: &BTContext) -> ActionResult {
        if let Some(being) = &context.living_being {
            let patrol_offset = Vec3::new(
                (being.age as f32 * 0.1).sin() * 10.0,
                0.0,
                (being.age as f32 * 0.1).cos() * 10.0,
            );
            let _patrol_point = being.position + patrol_offset;
        }
        ActionResult::Success
    }

    pub fn action_hold_position(_context: &BTContext) -> ActionResult {
        ActionResult::Success
    }

    pub fn action_flank_enemy(_context: &BTContext) -> ActionResult {
        ActionResult::Success
    }

    pub fn action_cloak_and_strike(_context: &BTContext) -> ActionResult {
        ActionResult::Success
    }

    pub fn condition_is_alive(context: &BTContext) -> bool {
        context
            .living_being
            .as_ref()
             .map(|b| b.state != crate::cellular_automata::CellState::Dead && b.health > 0.0)
            .unwrap_or(false)
    }

    pub fn condition_has_enemies(context: &BTContext) -> bool {
        context.enemies_nearby().unwrap_or(0) > 0
    }

    pub fn condition_is_low_health(context: &BTContext) -> bool {
        context
            .living_being
            .as_ref()
            .map(|b| b.health < 30.0)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_faction_trees_exist() {
        let ai = LivingBeingAI::new();
        assert!(ai.bt_trees.contains_key(&Faction::Stormguard));
        assert!(ai.bt_trees.contains_key(&Faction::Ironclad));
        assert!(ai.bt_trees.contains_key(&Faction::Shadowtech));
        assert!(ai.bt_trees.contains_key(&Faction::TheLattice));
    }

    #[test]
    fn test_ca_bridge() {
        use glam::Vec3;
        let mut bridge = CABridge::new(32);
        let being = LivingBeing::new(Faction::Stormguard, Vec3::new(16.0, 0.0, 16.0));
        bridge.spawn_from_ca(1, being);

        assert!(bridge.get_being(1).is_some());

        bridge.despawn(1);
        assert!(bridge.get_being(1).is_none());
    }

    #[test]
    fn test_behavior_for_state() {
        use glam::Vec3;
        let ai = LivingBeingAI::new();
        let being = LivingBeing::new(Faction::Shadowtech, Vec3::ZERO);

        let behavior = ai.get_behavior_for_state(&being);
        assert!(!behavior.is_empty());
    }
}
