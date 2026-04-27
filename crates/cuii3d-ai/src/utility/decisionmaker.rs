//! Utility Decision Maker — Selects actions based on scored utility.

use super::UtilityAction;
use crate::behavior_tree::BTContext;

pub struct UtilityDecisionMaker {
    actions: Vec<UtilityAction>,
    min_score_threshold: f32,
    randomization: f32,
    last_selected: Option<String>,
}

impl Default for UtilityDecisionMaker {
    fn default() -> Self {
        Self::new()
    }
}

impl UtilityDecisionMaker {
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
            min_score_threshold: 0.1,
            randomization: 0.1,
            last_selected: None,
        }
    }

    pub fn add_action(mut self, action: UtilityAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn with_threshold(mut self, threshold: f32) -> Self {
        self.min_score_threshold = threshold;
        self
    }

    pub fn with_randomization(mut self, amount: f32) -> Self {
        self.randomization = amount;
        self
    }

    pub fn select(&mut self, ctx: &BTContext) -> Option<&UtilityAction> {
        let idx = self.select_index(ctx)?;
        self.actions.get(idx)
    }

    pub fn select_index(&mut self, ctx: &BTContext) -> Option<usize> {
        let mut best_idx = None;
        let mut best_score = self.min_score_threshold;

        for (idx, action) in self.actions.iter_mut().enumerate() {
            let score = action.calculate_score(ctx);
            let randomized = score.value + (rand_float() - 0.5) * self.randomization;

            if randomized > best_score {
                best_score = randomized;
                best_idx = Some(idx);
            }
        }

        if let Some(idx) = best_idx {
            self.last_selected = Some(self.actions[idx].name.clone());
        }

        best_idx
    }

    pub fn get_action(&self, index: usize) -> Option<&UtilityAction> {
        self.actions.get(index)
    }

    pub fn select_and_execute(&mut self, ctx: &mut BTContext) -> Option<NodeResult> {
        let idx = self.select_index(ctx)?;
        let action = &self.actions[idx];
        Some(action.execute(ctx))
    }

    pub fn get_scores(&mut self, ctx: &BTContext) -> Vec<(&str, f32)> {
        self.actions
            .iter_mut()
            .map(|a| {
                let score = a.calculate_score(ctx);
                (a.name.as_str(), score.value)
            })
            .collect()
    }

    pub fn last_selected(&self) -> Option<&str> {
        self.last_selected.as_deref()
    }

    pub fn action_count(&self) -> usize {
        self.actions.len()
    }
}

thread_local! {
    static RNG: std::cell::UnsafeCell<u64> = std::cell::UnsafeCell::new(123456789);
}

fn rand_float() -> f32 {
    RNG.with(|s| {
        let state = unsafe { &mut *s.get() };
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state % 1000000) as f32 / 1000000.0
    })
}

use crate::behavior_tree::NodeResult;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decision_maker() {
        let maker = UtilityDecisionMaker::new()
            .add_action(UtilityAction::new("Action1", |_| NodeResult::Success))
            .add_action(UtilityAction::new("Action2", |_| NodeResult::Success))
            .with_threshold(0.1);

        assert_eq!(maker.action_count(), 2);
    }

    #[test]
    fn test_select() {
        let mut maker = UtilityDecisionMaker::new()
            .add_action(UtilityAction::new("Low", |_| NodeResult::Success))
            .add_action(UtilityAction::new("High", |_| NodeResult::Success))
            .with_randomization(0.0);

        let ctx = BTContext::default();
        maker.actions[1].score = 1.0; // Force high score

        let result = maker.select_index(&ctx);
        assert!(result.is_some());
    }
}
