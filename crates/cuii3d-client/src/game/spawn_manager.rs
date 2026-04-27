//! SpawnManager — team-aware spawn selection with anti-camp radius.
//!
//! Algorithm
//! ---------
//! 1. Filter candidates to the active map's `SpawnCluster` for the requesting faction.
//! 2. Exclude any position within `ANTICAMP_RADIUS` of any *living* enemy player.
//! 3. Exclude any position within `REUSE_RADIUS` of the player's *own* last 3 spawns (anti-farm).
//! 4. Score remaining candidates: maximise min-distance to all enemy positions.
//! 5. If all candidates are blocked (full camp), fall back to the furthest candidate
//!    regardless of enemy proximity (guarantees liveness).
//!
//! The manager is server-side authoritative; clients only receive the chosen position
//! via the snapshot replication layer.

use cuii3d_gateway::common::Faction;
use crate::game::maps::MapDef;
use cuii3d_world::Entity;
use glam::Vec3;
use std::collections::HashMap;

/// World-space radius around a living enemy that blocks a spawn point.
pub const ANTICAMP_RADIUS: f32 = 18.0;
/// Radius around the player's own recent spawn positions to avoid (anti-farm).
pub const REUSE_RADIUS: f32 = 5.0;
/// How many of the player's past spawn positions to remember.
const HISTORY_LEN: usize = 3;

/// Live position of a player tracked by SpawnManager each tick.
#[derive(Debug, Clone)]
pub struct PlayerState {
    pub entity: Entity,
    pub faction: Faction,
    pub position: Vec3,
    pub alive: bool,
}

/// Per-player spawn history.
#[derive(Debug, Default)]
struct SpawnHistory {
    positions: [Vec3; HISTORY_LEN],
    cursor: usize,
    count: usize,
}

impl SpawnHistory {
    fn push(&mut self, p: Vec3) {
        self.positions[self.cursor] = p;
        self.cursor = (self.cursor + 1) % HISTORY_LEN;
        if self.count < HISTORY_LEN {
            self.count += 1;
        }
    }

    fn recent(&self) -> &[Vec3] {
        &self.positions[..self.count]
    }
}

// ─── SpawnManager ─────────────────────────────────────────────────────────────

pub struct SpawnManager {
    history: HashMap<Entity, SpawnHistory>,
    /// Cached player states updated each server tick.
    player_states: Vec<PlayerState>,
}

impl SpawnManager {
    pub fn new() -> Self {
        Self {
            history: HashMap::new(),
            player_states: Vec::new(),
        }
    }

    /// Called each server tick with the current positions of all connected players.
    pub fn update_player_states(&mut self, states: Vec<PlayerState>) {
        self.player_states = states;
    }

    /// Select a spawn position for `requester` on `faction` using `map`.
    ///
    /// Returns `(position, facing_radians)`.
    pub fn pick_spawn(
        &mut self,
        requester: Entity,
        faction: Faction,
        map: &dyn MapDef,
    ) -> (Vec3, f32) {
        let cluster = map.spawn_clusters().iter().find(|c| c.faction == faction);

        let cluster = match cluster {
            Some(c) => c,
            None => {
                // No cluster for this faction on this map — safe default.
                log::warn!(
                    "[SpawnManager] No spawn cluster for {:?} on {:?}",
                    faction,
                    map.id()
                );
                return (Vec3::new(0.0, 2.0, 0.0), 0.0);
            }
        };

        let facing = cluster.facing_rad;

        // Positions of alive enemy players.
        let enemy_positions: Vec<Vec3> = self
            .player_states
            .iter()
            .filter(|ps| ps.alive && ps.faction != faction)
            .map(|ps| ps.position)
            .collect();

        // Player's own recent spawn history.
        let history = self.history.entry(requester).or_default();
        let recent = history.recent().to_vec(); // snapshot before mutable borrow later

        // 1. Filter out positions too close to enemies (Anti-Camp).
        let mut valid_candidates: Vec<Vec3> = cluster
            .positions
            .iter()
            .filter(|&&candidate| {
                enemy_positions
                    .iter()
                    .all(|ep| ep.distance(candidate) >= ANTICAMP_RADIUS)
            })
            .cloned()
            .collect();

        // 2. Filter out positions too close to recent spawns (Anti-Farm).
        valid_candidates.retain(|candidate| {
            recent
                .iter()
                .all(|hp| hp.distance(*candidate) >= REUSE_RADIUS)
        });

        // 3. If we have valid candidates, pick the one furthest from enemies.
        if !valid_candidates.is_empty() {
            let mut best_pos = valid_candidates[0];
            let mut best_score = f32::NEG_INFINITY;

            for candidate in valid_candidates {
                // Compute min distance to enemies.
                let min_enemy_dist = enemy_positions
                    .iter()
                    .map(|ep| {
                        let dx = ep.x - candidate.x;
                        let dy = ep.y - candidate.y;
                        let dz = ep.z - candidate.z;
                        (dx * dx + dy * dy + dz * dz).sqrt()
                    })
                    .fold(f32::INFINITY, f32::min);

                if min_enemy_dist > best_score {
                    best_score = min_enemy_dist;
                    best_pos = candidate;
                }
            }
            let chosen = best_pos;
            self.history.entry(requester).or_default().push(chosen);
            return (chosen, facing);
        }

        // 4. Fallback: All positions are either camped or recently used.
        // Pick the candidate that is furthest from enemies, but strictly avoid exact repeats of the last 3.
        let mut best_pos: Option<Vec3> = None;
        let mut best_score = f32::NEG_INFINITY;

        for &candidate in &cluster.positions {
            // Exact match to recent spawns is strictly forbidden in fallback if others exist.
            if recent.iter().any(|hp| hp == &candidate) {
                continue;
            }

            let min_enemy_dist = enemy_positions
                .iter()
                .map(|ep| ep.distance(candidate))
                .fold(f32::INFINITY, f32::min);

            if min_enemy_dist > best_score {
                best_score = min_enemy_dist;
                best_pos = Some(candidate);
            }
        }

        let chosen = best_pos.unwrap_or_else(|| cluster.positions[0]);
        self.history.entry(requester).or_default().push(chosen);
        (chosen, facing)
    }

    /// Remove history when a player disconnects.
    pub fn remove_player(&mut self, entity: Entity) {
        self.history.remove(&entity);
    }
}

impl Default for SpawnManager {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::maps::{MapDef, MapId};
    use cuii3d_world::Entity;

    fn dummy_entity(id: u32) -> Entity {
        id
    }

    fn make_map() -> Box<dyn MapDef> {
        MapId::VanguardFacility.instantiate()
    }

    #[test]
    fn picks_within_cluster() {
        let mut mgr = SpawnManager::new();
        let map = make_map();
        let e = dummy_entity(1);
        let (pos, _facing) = mgr.pick_spawn(e, Faction::Stormguard, map.as_ref());

        // Must be inside the stormguard spawn zone.
        assert!(pos.x < -40.0, "should be in western spawn: {pos:?}");
    }

    #[test]
    fn avoids_camped_positions() {
        let mut mgr = SpawnManager::new();
        let map = make_map();
        let e = dummy_entity(2);

        // Place enemy players on ALL stormguard spawn candidates.
        let enemies: Vec<PlayerState> = map
            .spawn_clusters()
            .iter()
            .find(|c| c.faction == Faction::Stormguard)
            .unwrap()
            .positions
            .iter()
            .enumerate()
            .map(|(i, &p)| PlayerState {
                entity: dummy_entity(100 + i as u32),
                faction: Faction::Ironclad,
                position: p, // right on top
                alive: true,
            })
            .collect();

        mgr.update_player_states(enemies);
        let (pos, _) = mgr.pick_spawn(e, Faction::Stormguard, map.as_ref());

        // Must still return *a* position (fallback guarantee).
        assert!(pos.x < -40.0, "fallback must be in cluster: {pos:?}");
    }

    #[test]
    fn reuse_avoidance() {
        let mut mgr = SpawnManager::new();
        let map = make_map();
        let e = dummy_entity(3);

        // Spawn 3 times; the 4th should not repeat the same position as the 1st
        // (HISTORY_LEN = 3, so 1st should now be evicted and allowed again, but
        // positions 2 & 3 should be avoided if within REUSE_RADIUS).
        let mut seen = Vec::new();
        let cluster = map
            .spawn_clusters()
            .iter()
            .find(|c| c.faction == Faction::Ironclad)
            .unwrap();
        log::debug!("Cluster positions: {:?}", cluster.positions);
        for _ in 0..4 {
            let (pos, _) = mgr.pick_spawn(e, Faction::Ironclad, map.as_ref());
            seen.push(pos);
        }

        // The last spawn should not match either of the two preceding it.
        let last = seen[3];
        let prev2 = &seen[1..3];
        for &p in prev2 {
            let too_close = p.distance(last) < REUSE_RADIUS;
            assert!(!too_close, "repeated spawn too close: {last:?} vs {p:?}");
        }
    }

    #[test]
    fn fallback_for_unknown_faction() {
        let mut mgr = SpawnManager::new();
        let map = make_map();
        let e = dummy_entity(4);
        // TheLattice has a cluster on VanguardFacility.
        let (pos, _) = mgr.pick_spawn(e, Faction::TheLattice, map.as_ref());
        // Should be elevated (catwalk spawns at y=14).
        assert!(pos.y > 10.0, "lattice spawn should be elevated: {pos:?}");
    }
}
