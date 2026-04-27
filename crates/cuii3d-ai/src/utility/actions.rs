//! Utility AI Actions — Actions with consideration scores.

use super::{considerations::Score, UtilityConsideration};
use crate::behavior_tree::{BTContext, NodeResult};

pub struct UtilityAction {
    pub name: String,
    pub score: f32,
    pub considerations: Vec<Box<dyn UtilityConsideration>>,
    pub modifiers: Vec<super::considerations::Modifier>,
    pub execute_fn: Box<dyn Fn(&mut BTContext) -> NodeResult + Send + Sync>,
}

impl UtilityAction {
    pub fn new<F>(name: &str, execute: F) -> Self
    where
        F: Fn(&mut BTContext) -> NodeResult + 'static + Send + Sync,
    {
        Self {
            name: name.to_string(),
            score: 0.0,
            considerations: Vec::new(),
            modifiers: Vec::new(),
            execute_fn: Box::new(execute),
        }
    }

    pub fn with_consideration<C>(mut self, consideration: C) -> Self
    where
        C: UtilityConsideration + 'static,
    {
        self.considerations.push(Box::new(consideration));
        self
    }

    pub fn with_modifier(mut self, modifier: super::considerations::Modifier) -> Self {
        self.modifiers.push(modifier);
        self
    }

    pub fn calculate_score(&mut self, ctx: &BTContext) -> Score {
        if self.considerations.is_empty() {
            return Score::new(0.5);
        }

        let mut total_score = Score::new(0.0);
        let mut count = 0.0;

        for consideration in &self.considerations {
            let score = consideration.score(ctx);
            total_score = total_score.add(score);
            count += 1.0;
        }

        let base_score = if count > 0.0 {
            total_score.value / count
        } else {
            0.5
        };

        let mut final_score = base_score;
        for modifier in &self.modifiers {
            final_score = modifier.apply(final_score);
        }

        self.score = final_score;
        Score::new(final_score)
    }

    pub fn execute(&self, ctx: &mut BTContext) -> NodeResult {
        (self.execute_fn)(ctx)
    }
}

pub struct CombatActions;

impl CombatActions {
    pub fn attack() -> UtilityAction {
        UtilityAction::new("Attack", |ctx| {
            ctx.set_state(crate::behavior_tree::context::NPCState::Combat);
            NodeResult::Success
        })
        .with_consideration(super::considerations::EnemyDistanceConsideration::new())
        .with_consideration(super::considerations::AmmoConsideration::new())
    }

    pub fn take_cover() -> UtilityAction {
        UtilityAction::new("TakeCover", |ctx| {
            ctx.set_state(crate::behavior_tree::context::NPCState::Combat);
            NodeResult::Running
        })
        .with_consideration(super::considerations::CoverConsideration::new())
        .with_consideration(super::considerations::HealthConsideration::new())
    }

    pub fn reload() -> UtilityAction {
        UtilityAction::new("Reload", |_ctx| NodeResult::Success)
            .with_consideration(super::considerations::AmmoConsideration::new())
    }

    pub fn heal() -> UtilityAction {
        UtilityAction::new("Heal", |_ctx| NodeResult::Success)
            .with_consideration(super::considerations::HealthConsideration::new())
            .with_consideration(super::considerations::CoverConsideration::new())
    }

    pub fn flee() -> UtilityAction {
        UtilityAction::new("Flee", |ctx| {
            ctx.set_state(crate::behavior_tree::context::NPCState::Fleeing);
            NodeResult::Running
        })
        .with_consideration(super::considerations::HealthConsideration::new())
        .with_consideration(super::considerations::EnemyDistanceConsideration::new())
    }

    pub fn pursue() -> UtilityAction {
        UtilityAction::new("Pursue", |ctx| {
            ctx.set_state(crate::behavior_tree::context::NPCState::Combat);
            NodeResult::Running
        })
        .with_consideration(super::considerations::EnemyDistanceConsideration::new())
    }

    pub fn search() -> UtilityAction {
        UtilityAction::new("Search", |ctx| {
            ctx.set_state(crate::behavior_tree::context::NPCState::Searching);
            NodeResult::Running
        })
        .with_consideration(super::considerations::EnemyDistanceConsideration::new())
    }
}

pub struct MovementActions;

impl MovementActions {
    pub fn move_to_objective() -> UtilityAction {
        UtilityAction::new("MoveToObjective", |_ctx| NodeResult::Running)
            .with_consideration(super::considerations::ObjectiveProximityConsideration::new())
    }

    pub fn support_ally() -> UtilityAction {
        UtilityAction::new("SupportAlly", |_ctx| NodeResult::Running)
            .with_consideration(super::considerations::AllyProximityConsideration::new())
    }

    pub fn patrol() -> UtilityAction {
        UtilityAction::new("Patrol", |ctx| {
            ctx.set_state(crate::behavior_tree::context::NPCState::Patrolling);
            NodeResult::Running
        })
        .with_consideration(super::considerations::ObjectiveProximityConsideration::new())
        .with_consideration(super::considerations::EnemyDistanceConsideration::new())
    }

    pub fn idle() -> UtilityAction {
        UtilityAction::new("Idle", |ctx| {
            ctx.set_state(crate::behavior_tree::context::NPCState::Idle);
            NodeResult::Success
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combat_actions() {
        let action = CombatActions::attack();
        assert_eq!(action.name, "Attack");
    }

    #[test]
    fn test_movement_actions() {
        let action = MovementActions::patrol();
        assert_eq!(action.name, "Patrol");
    }
}
