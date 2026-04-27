//! Q-Learning Agent for adaptive NPC behavior.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RLAction {
    MoveTo,
    Attack,
    TakeCover,
    Reload,
    Heal,
    UseAbility,
    Wait,
}

impl RLAction {
    pub fn all() -> Vec<RLAction> {
        vec![
            RLAction::MoveTo,
            RLAction::Attack,
            RLAction::TakeCover,
            RLAction::Reload,
            RLAction::Heal,
            RLAction::UseAbility,
            RLAction::Wait,
        ]
    }

    pub fn index(&self) -> usize {
        match self {
            RLAction::MoveTo => 0,
            RLAction::Attack => 1,
            RLAction::TakeCover => 2,
            RLAction::Reload => 3,
            RLAction::Heal => 4,
            RLAction::UseAbility => 5,
            RLAction::Wait => 6,
        }
    }

    pub fn from_index(idx: usize) -> Option<RLAction> {
        match idx {
            0 => Some(RLAction::MoveTo),
            1 => Some(RLAction::Attack),
            2 => Some(RLAction::TakeCover),
            3 => Some(RLAction::Reload),
            4 => Some(RLAction::Heal),
            5 => Some(RLAction::UseAbility),
            6 => Some(RLAction::Wait),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RLState {
    pub health_percent: f32,
    pub ammo_ratio: f32,
    pub armor_ratio: f32,
    pub enemies_nearby: u32,
    pub allies_nearby: u32,
    pub distance_to_cover: f32,
    pub distance_to_enemy: f32,
    pub in_combat: bool,
    pub ability_ready: bool,
    pub grenade_count: u32,
}

impl RLState {
    pub fn discretize(&self, buckets: &[u32; 10]) -> Vec<u32> {
        vec![
            Self::bucket(self.health_percent, buckets[0], 0.0, 1.0),
            Self::bucket(self.ammo_ratio, buckets[1], 0.0, 1.0),
            Self::bucket(self.armor_ratio, buckets[2], 0.0, 1.0),
            Self::bucket(self.enemies_nearby as f32 / 10.0, buckets[3], 0.0, 1.0),
            Self::bucket(self.allies_nearby as f32 / 10.0, buckets[4], 0.0, 1.0),
            Self::bucket(self.distance_to_cover / 50.0, buckets[5], 0.0, 1.0),
            Self::bucket(self.distance_to_enemy / 100.0, buckets[6], 0.0, 1.0),
            Self::bucket(if self.in_combat { 1.0 } else { 0.0 }, buckets[7], 0.0, 1.0),
            Self::bucket(
                if self.ability_ready { 1.0 } else { 0.0 },
                buckets[8],
                0.0,
                1.0,
            ),
            Self::bucket(self.grenade_count as f32 / 3.0, buckets[9], 0.0, 1.0),
        ]
    }

    fn bucket(value: f32, num_buckets: u32, min: f32, max: f32) -> u32 {
        let normalized = ((value - min) / (max - min)).clamp(0.0, 1.0);
        ((normalized * num_buckets as f32) as u32).min(num_buckets - 1)
    }

    pub fn state_key(&self) -> String {
        format!(
            "{:.1}:{:.1}:{:.1}:{}:{}:{:.1}:{:.1}:{}:{}:{}",
            self.health_percent,
            self.ammo_ratio,
            self.armor_ratio,
            self.enemies_nearby.min(9),
            self.allies_nearby.min(9),
            (self.distance_to_cover / 5.0).round(),
            (self.distance_to_enemy / 10.0).round(),
            if self.in_combat { 1 } else { 0 },
            if self.ability_ready { 1 } else { 0 },
            self.grenade_count.min(3),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum LearningPhase {
    Exploration,
    Exploitation,
}

impl Default for LearningPhase {
    fn default() -> Self {
        LearningPhase::Exploration
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RLConfig {
    pub learning_rate: f32,
    pub discount_factor: f32,
    pub exploration_rate: f32,
    pub exploration_decay: f32,
    pub min_exploration: f32,
    pub batch_size: usize,
    pub replay_capacity: usize,
    pub target_update_freq: usize,
    pub state_buckets: [u32; 10],
}

impl Default for RLConfig {
    fn default() -> Self {
        Self {
            learning_rate: 0.1,
            discount_factor: 0.95,
            exploration_rate: 1.0,
            exploration_decay: 0.995,
            min_exploration: 0.1,
            batch_size: 32,
            replay_capacity: 100_000,
            target_update_freq: 100,
            state_buckets: [5, 5, 5, 5, 5, 5, 5, 2, 2, 4],
        }
    }
}

pub struct QLearningAgent {
    q_table: HashMap<String, Vec<f32>>,
    target_q_table: HashMap<String, Vec<f32>>,
    config: RLConfig,
    total_steps: usize,
    learning_phase: LearningPhase,
    action_count: usize,
}

impl QLearningAgent {
    pub fn new(config: RLConfig) -> Self {
        let action_count = RLAction::all().len();
        Self {
            q_table: HashMap::new(),
            target_q_table: HashMap::new(),
            config,
            total_steps: 0,
            learning_phase: LearningPhase::Exploration,
            action_count,
        }
    }

    pub fn with_default_config() -> Self {
        Self::new(RLConfig::default())
    }

    fn get_or_init_q(&mut self, state: &str) -> &mut Vec<f32> {
        if !self.q_table.contains_key(state) {
            let q_values = vec![0.0; self.action_count];
            self.q_table.insert(state.to_string(), q_values.clone());
            self.target_q_table.insert(state.to_string(), q_values);
        }
        self.q_table.get_mut(state).unwrap()
    }

    pub fn select_action(&mut self, state: &RLState) -> RLAction {
        let state_key = state.state_key();

        let exploration = if self.learning_phase == LearningPhase::Exploration {
            self.config.exploration_rate
        } else {
            0.0
        };

        let q_values = self.get_or_init_q(&state_key);

        if rand_simple() < exploration {
            RLAction::all().choose_random()
        } else {
            q_values
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
                .and_then(|(idx, _)| RLAction::from_index(idx))
                .unwrap_or(RLAction::Wait)
        }
    }

    pub fn update(&mut self, state: &RLState, action: RLAction, reward: f32, next_state: &RLState) {
        let state_key = state.state_key();
        let next_state_key = next_state.state_key();
        let lr = self.config.learning_rate;
        let df = self.config.discount_factor;

        let next_q_values = if let Some(next_q) = self.target_q_table.get(&next_state_key) {
            *next_q
                .iter()
                .max_by(|a, b| a.partial_cmp(b).unwrap())
                .unwrap_or(&0.0)
        } else {
            0.0
        };

        let q_values = self.get_or_init_q(&state_key);
        let action_idx = action.index();

        let target = reward + df * next_q_values;
        let current_q = q_values[action_idx];

        q_values[action_idx] = current_q + lr * (target - current_q);

        self.total_steps += 1;

        if self.total_steps % self.config.target_update_freq == 0 {
            self.target_q_table = self.q_table.clone();
        }

        if self.learning_phase == LearningPhase::Exploration {
            self.config.exploration_rate = (self.config.exploration_rate
                * self.config.exploration_decay)
                .max(self.config.min_exploration);

            if self.config.exploration_rate <= self.config.min_exploration {
                self.learning_phase = LearningPhase::Exploitation;
            }
        }
    }

    pub fn set_phase(&mut self, phase: LearningPhase) {
        self.learning_phase = phase;
    }

    pub fn get_q_value(&self, state: &RLState, action: RLAction) -> f32 {
        self.q_table
            .get(&state.state_key())
            .map(|q| q[action.index()])
            .unwrap_or(0.0)
    }

    pub fn total_steps(&self) -> usize {
        self.total_steps
    }

    pub fn exploration_rate(&self) -> f32 {
        self.config.exploration_rate
    }

    pub fn learning_phase(&self) -> LearningPhase {
        self.learning_phase
    }

    pub fn save(&self) -> RLAgentSnapshot {
        RLAgentSnapshot {
            q_table: self.q_table.clone(),
            config: self.config.clone(),
            total_steps: self.total_steps,
            learning_phase: self.learning_phase.clone(),
        }
    }

    pub fn load(&mut self, snapshot: RLAgentSnapshot) {
        self.target_q_table = snapshot.q_table.clone();
        self.q_table = snapshot.q_table;
        self.config = snapshot.config;
        self.total_steps = snapshot.total_steps;
        self.learning_phase = snapshot.learning_phase;
    }

    pub fn clear(&mut self) {
        self.q_table.clear();
        self.target_q_table.clear();
        self.total_steps = 0;
        self.config.exploration_rate = 1.0;
        self.learning_phase = LearningPhase::Exploration;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RLAgentSnapshot {
    pub q_table: HashMap<String, Vec<f32>>,
    pub config: RLConfig,
    pub total_steps: usize,
    pub learning_phase: LearningPhase,
}

fn rand_simple() -> f32 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};

    let mut hasher = DefaultHasher::new();
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .hash(&mut hasher);
    (hasher.finish() as f32 * 0.0000001).fract()
}

trait ChooseRandom {
    fn choose_random(self) -> RLAction;
}

impl ChooseRandom for Vec<RLAction> {
    fn choose_random(self) -> RLAction {
        let idx = (rand_simple() * self.len() as f32) as usize;
        self.into_iter().nth(idx).unwrap_or(RLAction::Wait)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_discretize() {
        let state = RLState {
            health_percent: 0.75,
            ammo_ratio: 0.5,
            armor_ratio: 0.3,
            enemies_nearby: 2,
            allies_nearby: 1,
            distance_to_cover: 10.0,
            distance_to_enemy: 25.0,
            in_combat: true,
            ability_ready: false,
            grenade_count: 2,
        };

        let buckets = [5u32; 10];
        let discretized = state.discretize(&buckets);

        assert_eq!(discretized.len(), 10);
        assert!(discretized[0] < 5);
    }

    #[test]
    fn test_action_selection() {
        let mut agent = QLearningAgent::with_default_config();
        let state = RLState::default();

        let action = agent.select_action(&state);
        assert!(RLAction::all().contains(&action));
    }

    #[test]
    fn test_update() {
        let mut agent = QLearningAgent::with_default_config();
        let state = RLState::default();
        let next_state = RLState::default();
        let action = RLAction::Attack;

        let initial_q = agent.get_q_value(&state, action);

        for _ in 0..1000 {
            agent.update(&state, action, 1.0, &next_state);
        }

        let updated_q = agent.get_q_value(&state, action);
        assert!(updated_q > initial_q);
    }

    #[test]
    fn test_phase_transition() {
        let mut agent = QLearningAgent::with_default_config();
        assert_eq!(agent.learning_phase(), LearningPhase::Exploration);

        for _ in 0..10000 {
            let state = RLState::default();
            let action = agent.select_action(&state);
            agent.update(&state, action, 0.0, &state);
        }

        assert_eq!(agent.learning_phase(), LearningPhase::Exploitation);
    }
}
