//! Wolfram-style CA rule sets per faction.

use super::CellState;

/// Per-faction rule set: B/S notation + infection + chaos + faction modifier.
#[derive(Clone, Debug)]
pub struct CARuleSet {
    pub birth: Vec<u8>,    // neighbour counts that birth a dead cell
    pub survival: Vec<u8>, // neighbour counts that keep a live cell alive
    pub infection_threshold: u8,
    pub chaos_factor: f32, // Rule-30-style random perturbation chance
    pub faction_modifier: fn(CellState, u8, u64) -> CellState,
}

impl CARuleSet {
    /// Apply the rule to produce the next cell state.
    pub fn apply(&self, current: CellState, neighbors: u8, tick: u64) -> CellState {
        let base = match current {
            CellState::Dead => {
                if self.birth.contains(&neighbors) {
                    CellState::Alive
                } else {
                    CellState::Dead
                }
            }
            CellState::Alive => {
                if self.survival.contains(&neighbors) {
                    CellState::Alive
                } else {
                    CellState::Dying
                }
            }
            CellState::Infected => {
                if neighbors > self.infection_threshold {
                    CellState::Dead
                } else {
                    CellState::Infected
                }
            }
            CellState::Dying => CellState::Dead,
            other => other,
        };

        let modified = (self.faction_modifier)(base, neighbors, tick);

        if self.chaos_factor > 0.0 && rand::random::<f32>() < self.chaos_factor {
            match modified {
                CellState::Alive => CellState::Infected,
                CellState::Dead => CellState::Alive,
                other => other,
            }
        } else {
            modified
        }
    }

    // ── Faction presets ───────────────────────────────────────────────────────

    /// Stormguard — high mobility, chaotic swarms (B2-4/S2-3, chaos 0.35)
    pub fn stormguard() -> Self {
        Self {
            birth: vec![2, 3, 4],
            survival: vec![2, 3],
            infection_threshold: 5,
            chaos_factor: 0.35,
            faction_modifier: |state, neighbors, _| {
                if matches!(state, CellState::Alive) && neighbors > 6 {
                    CellState::Swarming
                } else {
                    state
                }
            },
        }
    }

    /// Ironclad — stable tank formations, still-life like (B3/S2-4, chaos 0.05)
    pub fn ironclad() -> Self {
        Self {
            birth: vec![3],
            survival: vec![2, 3, 4],
            infection_threshold: 7,
            chaos_factor: 0.05,
            faction_modifier: |state, neighbors, _| {
                if (3..=5).contains(&neighbors) {
                    CellState::Shielded
                } else {
                    state
                }
            },
        }
    }

    /// Shadowtech — Rule-30 style chaotic spread (B1-3,5/S1,4, chaos 0.65)
    pub fn shadowtech() -> Self {
        Self {
            birth: vec![1, 2, 3, 5],
            survival: vec![1, 4],
            infection_threshold: 3,
            chaos_factor: 0.65,
            faction_modifier: |state, neighbors, tick| {
                if neighbors == 3 && (tick % 7 == 0) {
                    CellState::Cloaked
                } else {
                    state
                }
            },
        }
    }

    /// The Lattice — pure Conway B3/S23 with emergent glider detection (chaos 0.0)
    pub fn the_lattice() -> Self {
        Self {
            birth: vec![3],
            survival: vec![2, 3],
            infection_threshold: 99,
            chaos_factor: 0.0,
            faction_modifier: |state, neighbors, tick| {
                match state {
                    CellState::Dead => {
                        if neighbors == 3 {
                            CellState::Alive
                        } else {
                            CellState::Dead
                        }
                    }
                    CellState::Alive => {
                        if neighbors == 2 || neighbors == 3 {
                            // Glider / spaceship detection every 7 ticks
                            if neighbors == 3 && tick % 7 == 0 {
                                CellState::Swarming
                            } else {
                                CellState::Alive
                            }
                        } else {
                            CellState::Dying
                        }
                    }
                    CellState::Dying => CellState::Dead,
                    other => other,
                }
            },
        }
    }
}
