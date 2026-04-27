//! Offline batch trainer for RL agents.

use super::{
    NPRewardConfig, QLearningAgent, RLAction, RLAgentSnapshot, RLConfig, RLState, RewardEvent,
};
use std::collections::VecDeque;

pub struct RLTrainer {
    config: RLConfig,
    reward_config: NPRewardConfig,
    episodes: Vec<Episode>,
    best_snapshot: Option<RLAgentSnapshot>,
    current_episode: Episode,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Episode {
    pub states: Vec<RLState>,
    pub actions: Vec<RLAction>,
    pub rewards: Vec<f32>,
    pub total_reward: f32,
    pub outcome: EpisodeOutcome,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum EpisodeOutcome {
    Win,
    Loss,
    Draw,
    Timeout,
}

impl RLTrainer {
    pub fn new(config: RLConfig, reward_config: NPRewardConfig) -> Self {
        Self {
            config,
            reward_config,
            episodes: Vec::new(),
            best_snapshot: None,
            current_episode: Episode::new(),
        }
    }

    pub fn with_default() -> Self {
        Self::new(RLConfig::default(), NPRewardConfig::default())
    }

    pub fn start_episode(&mut self) {
        self.current_episode = Episode::new();
    }

    pub fn record_step(&mut self, state: RLState, action: RLAction) {
        self.current_episode.states.push(state);
        self.current_episode.actions.push(action);
    }

    pub fn add_reward(&mut self, event: RewardEvent) {
        let reward = self.reward_config.calculate_reward(&event);
        self.current_episode.rewards.push(reward);
    }

    pub fn end_episode(&mut self, outcome: EpisodeOutcome) {
        self.current_episode.outcome = outcome;
        self.current_episode.total_reward = self.current_episode.rewards.iter().sum();
        self.episodes.push(self.current_episode.clone());

        if self.current_episode.total_reward
            > self
                .best_snapshot
                .as_ref()
                .and_then(|s| {
                    self.episodes
                        .iter()
                        .find(|e| e.total_reward > self.calculate_snapshot_reward(s))
                })
                .map(|e| e.total_reward)
                .unwrap_or(f32::MIN)
        {
            if let Some(best) = self.best_snapshot.clone() {
                let best_reward = self.calculate_snapshot_reward(&best);
                if self.current_episode.total_reward > best_reward {
                    self.best_snapshot = Some(RLAgentSnapshot {
                        q_table: Default::default(),
                        config: self.config.clone(),
                        total_steps: self.episodes.len(),
                        learning_phase: Default::default(),
                    });
                }
            } else {
                self.best_snapshot = Some(RLAgentSnapshot {
                    q_table: Default::default(),
                    config: self.config.clone(),
                    total_steps: self.episodes.len(),
                    learning_phase: Default::default(),
                });
            }
        }

        self.current_episode = Episode::new();
    }

    fn calculate_snapshot_reward(&self, snapshot: &RLAgentSnapshot) -> f32 {
        self.episodes
            .iter()
            .filter(|e| e.total_reward > snapshot.config.exploration_rate as f32 * 100.0)
            .map(|e| e.total_reward)
            .sum::<f32>()
            / self.episodes.len().max(1) as f32
    }

    pub fn train_batch(&mut self, agent: &mut QLearningAgent) {
        if self.episodes.len() < self.config.batch_size {
            return;
        }

        let batch: Vec<_> = self
            .episodes
            .iter()
            .rev()
            .take(self.config.batch_size)
            .collect();

        for episode in batch {
            for i in 0..episode.states.len().saturating_sub(1) {
                let state = &episode.states[i];
                let action = episode.actions[i];
                let reward = episode.rewards.get(i).copied().unwrap_or(0.0);
                let next_state = episode.states.get(i + 1).unwrap_or(state);

                agent.update(state, action, reward, next_state);
            }
        }
    }

    pub fn get_best_snapshot(&self) -> Option<&RLAgentSnapshot> {
        self.best_snapshot.as_ref()
    }

    pub fn episode_count(&self) -> usize {
        self.episodes.len()
    }

    pub fn average_reward(&self) -> f32 {
        if self.episodes.is_empty() {
            return 0.0;
        }
        self.episodes.iter().map(|e| e.total_reward).sum::<f32>() / self.episodes.len() as f32
    }

    pub fn win_rate(&self) -> f32 {
        let wins = self
            .episodes
            .iter()
            .filter(|e| e.outcome == EpisodeOutcome::Win)
            .count();
        let total = self.episodes.len();
        if total == 0 {
            return 0.0;
        }
        wins as f32 / total as f32
    }

    pub fn recent_episodes(&self, count: usize) -> &[Episode] {
        let start = self.episodes.len().saturating_sub(count);
        &self.episodes[start..]
    }

    pub fn prune_old_episodes(&mut self, keep_last: usize) {
        if self.episodes.len() > keep_last {
            let keep = self.episodes.len() - keep_last;
            self.episodes.drain(0..keep);
        }
    }

    pub fn export_training_data(&self) -> TrainingData {
        TrainingData {
            episodes: self.episodes.clone(),
            average_reward: self.average_reward(),
            win_rate: self.win_rate(),
            episode_count: self.episodes.len(),
        }
    }
}

impl Default for RLTrainer {
    fn default() -> Self {
        Self::with_default()
    }
}

impl Episode {
    pub fn new() -> Self {
        Self {
            states: Vec::new(),
            actions: Vec::new(),
            rewards: Vec::new(),
            total_reward: 0.0,
            outcome: EpisodeOutcome::Timeout,
        }
    }
}

impl Default for Episode {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TrainingData {
    pub episodes: Vec<Episode>,
    pub average_reward: f32,
    pub win_rate: f32,
    pub episode_count: usize,
}

pub struct TrainingMonitor {
    window_size: usize,
    recent_rewards: VecDeque<f32>,
    recent_outcomes: VecDeque<EpisodeOutcome>,
}

impl TrainingMonitor {
    pub fn new(window_size: usize) -> Self {
        Self {
            window_size,
            recent_rewards: VecDeque::with_capacity(window_size),
            recent_outcomes: VecDeque::with_capacity(window_size),
        }
    }

    pub fn record(&mut self, episode: &Episode) {
        if self.recent_rewards.len() >= self.window_size {
            self.recent_rewards.pop_front();
        }
        self.recent_rewards.push_back(episode.total_reward);

        if self.recent_outcomes.len() >= self.window_size {
            self.recent_outcomes.pop_front();
        }
        self.recent_outcomes.push_back(episode.outcome.clone());
    }

    pub fn average_reward(&self) -> f32 {
        if self.recent_rewards.is_empty() {
            return 0.0;
        }
        self.recent_rewards.iter().sum::<f32>() / self.recent_rewards.len() as f32
    }

    pub fn win_rate(&self) -> f32 {
        let wins = self
            .recent_outcomes
            .iter()
            .filter(|o| **o == EpisodeOutcome::Win)
            .count();
        if self.recent_outcomes.is_empty() {
            return 0.0;
        }
        wins as f32 / self.recent_outcomes.len() as f32
    }

    pub fn is_converged(&self, threshold: f32) -> bool {
        if self.recent_rewards.len() < self.window_size {
            return false;
        }
        let avg = self.average_reward();
        let variance = self
            .recent_rewards
            .iter()
            .map(|r| (r - avg).powi(2))
            .sum::<f32>()
            / self.recent_rewards.len() as f32;
        variance < threshold
    }
}

impl Default for TrainingMonitor {
    fn default() -> Self {
        Self::new(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_episode_tracking() {
        let mut trainer = RLTrainer::with_default();

        trainer.start_episode();
        trainer.record_step(RLState::default(), RLAction::Attack);
        trainer.add_reward(RewardEvent::DamageDealt(10.0));
        trainer.end_episode(EpisodeOutcome::Win);

        assert_eq!(trainer.episode_count(), 1);
        assert_eq!(trainer.average_reward(), 10.0);
        assert_eq!(trainer.win_rate(), 1.0);
    }

    fn calculate_snapshot_reward(s: &RLAgentSnapshot) -> f32 {
        s.total_steps as f32
    }

    #[test]
    fn test_training_batch() {
        let mut trainer = RLTrainer::with_default();
        let mut agent = QLearningAgent::with_default_config();

        for _ in 0..100 {
            trainer.start_episode();
            trainer.record_step(RLState::default(), RLAction::Attack);
            trainer.add_reward(RewardEvent::Kill);
            trainer.end_episode(EpisodeOutcome::Win);
        }

        let initial_avg = trainer.average_reward();
        trainer.train_batch(&mut agent);
        assert!(trainer.episode_count() >= 32);
    }

    #[test]
    fn test_monitor_convergence() {
        let mut monitor = TrainingMonitor::new(10);

        for _ in 0..10 {
            let episode = Episode {
                states: vec![],
                actions: vec![],
                rewards: vec![],
                total_reward: 50.0,
                outcome: EpisodeOutcome::Win,
            };
            monitor.record(&episode);
        }

        assert!(monitor.is_converged(0.1));
    }
}
