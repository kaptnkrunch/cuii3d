//! Wolfram-inspired 3D Cellular Automata for emergent NPC / living-being simulation.
//!
//! Architecture:
//! - Chunked sparse 3D grid (16³ chunks) for cache locality
//! - Active-cell tracking (only update cells with live neighbours)
//! - Parallel chunk updates via rayon
//! - Fixed-timestep (20 Hz) for determinism
//! - Hybrid entity-driven sync: CA state → LivingBeing ECS component

pub mod living_being;
pub mod living_being_ai;
pub mod lua;
pub mod metrics;
pub mod rules;
pub mod system;
pub mod voidborn;

pub use rules::CARuleSet;
use cuii3d_common::lattice_types::{LatticeAction, LatticeEnvironment, LatticeNeeds, LatticeResult};

pub trait LatticeEnvProvider {
    fn get_env_at(&self, pos: (i32, i32, i32)) -> LatticeEnvironment;
}

use cuii3d_common::Faction;

pub use living_being::LivingBeing;
use metrics::CAMetrics;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

// ─── Constants ────────────────────────────────────────────────────────────────

const CHUNK_SIZE: i32 = 16;

// ─── Cell State ───────────────────────────────────────────────────────────────

/// Multi-state cell — maps to Wolfram elementary CA states and faction behaviours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CellState {
    #[default]
    Dead,
    Alive,    // Healthy baseline
    Infected, // Chaotic spread (Rule-30 style)
    Swarming, // Emergent flocking (Stormguard)
    Shielded, // Stable block formation (Ironclad)
    Cloaked,  // Sparse chaotic pattern (Shadowtech)
    Dying,    // Transitional decay
}

// ─── Neighbourhood ────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct Neighborhood {
    pub kind: NeighborhoodType,
    pub radius: u8,
}

impl Default for Neighborhood {
    fn default() -> Self {
        Self {
            kind: NeighborhoodType::Moore,
            radius: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NeighborhoodType {
    Moore,      // 26 neighbours — rich emergence
    VonNeumann, // 6 neighbours — structured (Rule-30 style)
}

// ─── Chunk ────────────────────────────────────────────────────────────────────

#[derive(Default)]
pub struct Chunk {
    cells: HashMap<(u8, u8, u8), CellState>, // local coords 0..CHUNK_SIZE
    active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkCoord(i32, i32, i32);

// ─── Cellular Automaton ────────────────────────────────────────────────────────

pub struct CellularAutomaton {
    pub chunks: HashMap<ChunkCoord, Chunk>,
    pub active_cells: HashSet<(i32, i32, i32)>,
    pub rules: HashMap<cuii3d_common::Faction, CARuleSet>,
    pub neighborhood: Neighborhood,
    pub tick: u64,
    pub metrics: CAMetrics,
    pub lattice_needs: HashMap<(i32, i32, i32), LatticeNeeds>,
}

impl Default for CellularAutomaton {
    fn default() -> Self {
        Self::new()
    }
}

impl CellularAutomaton {
    pub fn new() -> Self {
        let mut rules = HashMap::new();
        rules.insert(cuii3d_common::Faction::Stormguard, CARuleSet::stormguard());
        rules.insert(cuii3d_common::Faction::Ironclad, CARuleSet::ironclad());
        rules.insert(cuii3d_common::Faction::Shadowtech, CARuleSet::shadowtech());
        rules.insert(cuii3d_common::Faction::TheLattice, CARuleSet::the_lattice());

        Self {
            chunks: HashMap::new(),
            active_cells: HashSet::new(),
            rules,
            neighborhood: Neighborhood::default(),
            tick: 0,
            metrics: CAMetrics::new(),
            lattice_needs: HashMap::new(),
        }
    }

    /// Insert a cell at world coordinates with the given state.
    pub fn insert_cell(&mut self, x: i32, y: i32, z: i32, state: CellState) {
        let coord = self.world_to_chunk(x, y, z);
        let local = self.world_to_local(x, y, z);
        let chunk = self.chunks.entry(coord).or_default();
        chunk.cells.insert(local, state);
        chunk.active = true;
        self.active_cells.insert((x, y, z));
    }

    /// High-performance chunked parallel update — runs at 20 Hz (every 3 engine ticks).
    pub fn tick(&mut self) {
        let start = std::time::Instant::now();
        self.tick += 1;

        if self.tick % 3 != 0 {
            return;
        }

        let default_rule = CARuleSet::stormguard();

        // Collect active chunks for parallel processing
        let active_coords: Vec<ChunkCoord> = self
            .chunks
            .iter()
            .filter(|(_, chunk)| chunk.active)
            .map(|(coord, _)| *coord)
            .collect();

        use rayon::prelude::*;

        // Compute updates in parallel
        let updates: Vec<(
            ChunkCoord,
            HashMap<(u8, u8, u8), CellState>,
            Vec<(i32, i32, i32)>,
        )> = active_coords
            .par_iter()
            .filter_map(|&coord| {
                let Some(chunk) = self.chunks.get(&coord) else {
                    return None;
                };

                let mut next_cells = HashMap::new();
                let mut changed_cells = Vec::new();
                let base = (
                    coord.0 * CHUNK_SIZE,
                    coord.1 * CHUNK_SIZE,
                    coord.2 * CHUNK_SIZE,
                );

                for (&local, &current) in &chunk.cells {
                    let gx = base.0 + local.0 as i32;
                    let gy = base.1 + local.1 as i32;
                    let gz = base.2 + local.2 as i32;

                    let neighbors = self.count_neighbors(gx, gy, gz);
                    let faction = cuii3d_common::Faction::Stormguard; // TODO: ECS spatial query
                    let rule = self.rules.get(&faction).unwrap_or(&default_rule);
                    let new_state = rule.apply(current, neighbors, self.tick);

                    if new_state != current {
                        if new_state == CellState::Dead {
                            // We'll handle removal during the sequential update phase
                            // to avoid mutating the map while iterating.
                            // For now, we just mark it as changed.
                            next_cells.insert(local, new_state);
                        } else {
                            next_cells.insert(local, new_state);
                        }
                        changed_cells.push((gx, gy, gz));
                    }
                }

                if next_cells.is_empty() {
                    None
                } else {
                    Some((coord, next_cells, changed_cells))
                }
            })
            .collect();

        let mut total_changed = 0usize;
        let mut next_active = HashSet::new();

        // Apply updates sequentially
        for (coord, next_cells, changed_cells) in updates {
            if let Some(chunk) = self.chunks.get_mut(&coord) {
                for (local, state) in next_cells {
                    if state == CellState::Dead {
                        chunk.cells.remove(&local);
                    } else {
                        chunk.cells.insert(local, state);
                    }
                }
                total_changed += changed_cells.len();
                for cell in changed_cells {
                    next_active.insert(cell);
                }

                // Prune chunk if it's now empty
                if chunk.cells.is_empty() {
                    chunk.active = false;
                }
            }
        }

        // Final cleanup: remove inactive and empty chunks
        self.chunks.retain(|_, chunk| !chunk.cells.is_empty());
        self.metrics
            .record_update(total_changed, start.elapsed().as_micros() as f32);
    }

    // ── Private helpers ───────────────────────────────────────────────────────

    fn count_neighbors(&self, x: i32, y: i32, z: i32) -> u8 {
        let mut count = 0u8;
        let r = self.neighborhood.radius as i32;
        for dx in -r..=r {
            for dy in -r..=r {
                for dz in -r..=r {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    if self.neighborhood.kind == NeighborhoodType::VonNeumann
                        && (dx.abs() + dy.abs() + dz.abs()) > 1
                    {
                        continue;
                    }
                    if let Some(s) = self.get_cell(x + dx, y + dy, z + dz) {
                        if matches!(
                            s,
                            CellState::Alive
                                | CellState::Swarming
                                | CellState::Shielded
                                | CellState::Cloaked
                        ) {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }

    fn get_cell(&self, x: i32, y: i32, z: i32) -> Option<CellState> {
        let coord = self.world_to_chunk(x, y, z);
        let local = self.world_to_local(x, y, z);
        self.chunks.get(&coord)?.cells.get(&local).copied()
    }

    fn world_to_chunk(&self, x: i32, y: i32, z: i32) -> ChunkCoord {
        ChunkCoord(
            x.div_euclid(CHUNK_SIZE),
            y.div_euclid(CHUNK_SIZE),
            z.div_euclid(CHUNK_SIZE),
        )
    }

    fn world_to_local(&self, x: i32, y: i32, z: i32) -> (u8, u8, u8) {
        (
            x.rem_euclid(CHUNK_SIZE) as u8,
            y.rem_euclid(CHUNK_SIZE) as u8,
            z.rem_euclid(CHUNK_SIZE) as u8,
        )
    }

    pub fn get_state_at(&self, x: i32, y: i32, z: i32) -> Option<CellState> {
        self.get_cell(x, y, z)
    }

    pub fn apply_state_to_entity(&self, being: &mut LivingBeing, state: CellState) {
        being.apply_state(state, self.tick)
    }

        pub fn update_lattice_needs(
            &mut self,
            env_provider: &dyn LatticeEnvProvider,
            transitions: &mut Vec<cuii3d_common::lattice_types::LatticeTransition>,
        ) -> Vec<(i32, i32, i32)> {

        let mut updates = Vec::new();
        let mut deaths = Vec::new();
        
        for (&pos, needs) in &self.lattice_needs {
            let env = env_provider.get_env_at(pos);
            let mut updated_needs = *needs;
            
            // Determine action and result (simplified for now as per design)
            let action = if updated_needs.biomass < 30.0 {
                LatticeAction::SeekBiomass
            } else {
                LatticeAction::Expand
            };
            
            let result = if action == LatticeAction::Expand {
                LatticeResult::GrowthSuccess { cells_grown: 1 }
            } else {
                LatticeResult::GrowthFailed { reason: "No biomass nearby".to_string() }
            };
            
             let reward_event = match result {
LatticeResult::GrowthSuccess { .. } => cuii3d_common::lattice_types::LatticeRewardEvent::CrystalGrown,
                  LatticeResult::GrowthFailed { .. } => cuii3d_common::lattice_types::LatticeRewardEvent::Starvation,
                  _ => cuii3d_common::lattice_types::LatticeRewardEvent::ThermalStable,
             };
             
             updated_needs.thermal = updated_needs.thermal + cuii3d_math::lattice::calculate_thermal_delta(env.temperature);
             updated_needs.replication = updated_needs.replication + cuii3d_math::lattice::calculate_aggression_delta(env.player_within_range);
             
             if updated_needs.thermal_stability <= 0.0 {
                 deaths.push(pos);
             }
             
              transitions.push(cuii3d_common::lattice_types::LatticeTransition {
                 t: self.tick as f32,
                 lattice_id: 0, // Simplification: all as one entity for now
                 needs: *needs,
                 environment: env,
                 action,
                 result,
                 reward_event: reward_event.clone(),
                 reward: 0.0, // To be calculated by reward_config in system
             });

            
            updates.push((pos, updated_needs));
        }
        
        for (pos, needs) in updates {
            self.lattice_needs.insert(pos, needs);
        }
        
        deaths
    }
}
