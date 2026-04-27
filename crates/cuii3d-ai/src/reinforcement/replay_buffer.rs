//! Experience replay buffer for RL training.

use super::{RLAction, RLState};
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experience {
    pub state: RLState,
    pub action: RLAction,
    pub reward: f32,
    pub next_state: RLState,
    pub done: bool,
}

pub struct ReplayBuffer {
    buffer: Vec<Experience>,
    capacity: usize,
    position: usize,
}

impl ReplayBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(capacity),
            capacity,
            position: 0,
        }
    }

    pub fn push(&mut self, experience: Experience) {
        if self.buffer.len() < self.capacity {
            self.buffer.push(experience);
        } else {
            self.buffer[self.position] = experience;
        }
        self.position = (self.position + 1) % self.capacity;
    }

    pub fn sample(&self, batch_size: usize) -> Vec<Experience> {
        let mut rng = rand::thread_rng();
        let available = self.buffer.len().min(batch_size);

        if available == 0 {
            return Vec::new();
        }

        let mut indices: Vec<usize> = (0..self.buffer.len()).collect();
        indices.shuffle(&mut rng);
        indices.truncate(available);

        indices
            .into_iter()
            .map(|i| self.buffer[i].clone())
            .collect()
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn fill_ratio(&self) -> f32 {
        self.buffer.len() as f32 / self.capacity as f32
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.position = 0;
    }

    pub fn iter(&self) -> impl Iterator<Item = &Experience> {
        self.buffer.iter()
    }

    pub fn sample_by_priority(&self, _batch_size: usize) -> Vec<Experience> {
        self.sample(_batch_size)
    }
}

impl Default for ReplayBuffer {
    fn default() -> Self {
        Self::new(100_000)
    }
}

pub struct PrioritizedReplayBuffer {
    buffer: Vec<PrioritizedExperience>,
    capacity: usize,
    position: usize,
    alpha: f32,
    beta: f32,
    max_priority: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrioritizedExperience {
    pub experience: Experience,
    pub priority: f32,
    pub weight: f32,
}

impl PrioritizedReplayBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(capacity),
            capacity,
            position: 0,
            alpha: 0.6,
            beta: 0.4,
            max_priority: 1.0,
        }
    }

    pub fn push(&mut self, experience: Experience) {
        let prioritized = PrioritizedExperience {
            experience,
            priority: self.max_priority,
            weight: 0.0,
        };

        if self.buffer.len() < self.capacity {
            self.buffer.push(prioritized);
        } else {
            self.buffer[self.position] = prioritized;
        }
        self.position = (self.position + 1) % self.capacity;
    }

    pub fn sample(&mut self, batch_size: usize) -> Vec<PrioritizedExperience> {
        if self.buffer.is_empty() {
            return Vec::new();
        }

        let total_priority: f32 = self
            .buffer
            .iter()
            .map(|p| p.priority.powf(self.alpha))
            .sum();

        let mut rng = rand::thread_rng();
        let mut result = Vec::with_capacity(batch_size);
        let mut selected_indices = std::collections::HashSet::new();

        while result.len() < batch_size.min(self.buffer.len()) {
            let target = rng.gen::<f32>() * total_priority;
            let mut cumulative = 0.0;

            for (idx, p) in self.buffer.iter().enumerate() {
                if selected_indices.contains(&idx) {
                    continue;
                }
                cumulative += p.priority.powf(self.alpha);
                if cumulative >= target {
                    let mut exp = p.clone();
                    let sampling_prob = p.priority.powf(self.alpha) / total_priority;
                    exp.weight = (self.buffer.len() as f32 * sampling_prob).powf(-self.beta);
                    result.push(exp);
                    selected_indices.insert(idx);
                    break;
                }
            }
        }

        self.beta = (self.beta + 0.001).min(1.0);

        result
            .into_iter()
            .map(|p| p.experience)
            .collect::<Vec<_>>()
            .into_iter()
            .enumerate()
            .map(|(i, e)| {
                let p = if i < self.buffer.len() {
                    self.buffer[i].clone()
                } else {
                    self.buffer[0].clone()
                };
                PrioritizedExperience {
                    experience: e,
                    priority: p.priority,
                    weight: p.weight,
                }
            })
            .collect()
    }

    pub fn update_priorities(&mut self, indices: &[usize], priorities: &[f32]) {
        for (idx, priority) in indices.iter().zip(priorities.iter()) {
            if *idx < self.buffer.len() {
                self.buffer[*idx].priority = priority.max(0.0001);
                self.max_priority = self.max_priority.max(*priority);
            }
        }
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }
}

impl Default for PrioritizedReplayBuffer {
    fn default() -> Self {
        Self::new(100_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_experience() -> Experience {
        Experience {
            state: RLState::default(),
            action: RLAction::Attack,
            reward: 1.0,
            next_state: RLState::default(),
            done: false,
        }
    }

    #[test]
    fn test_basic_buffer() {
        let mut buffer = ReplayBuffer::new(10);

        for i in 0..20 {
            let mut exp = default_experience();
            exp.reward = i as f32;
            buffer.push(exp);
        }

        assert_eq!(buffer.len(), 10);
        assert_eq!(buffer.fill_ratio(), 1.0);
    }

    #[test]
    fn test_sampling() {
        let mut buffer = ReplayBuffer::new(100);

        for i in 0..100 {
            let mut exp = default_experience();
            exp.reward = i as f32;
            buffer.push(exp);
        }

        let sample = buffer.sample(10);
        assert_eq!(sample.len(), 10);
    }

    #[test]
    fn test_prioritized_buffer() {
        let mut buffer = PrioritizedReplayBuffer::new(10);

        for i in 0..20 {
            let mut exp = default_experience();
            exp.reward = i as f32;
            buffer.push(exp);
        }

        assert_eq!(buffer.len(), 10);
    }
}
