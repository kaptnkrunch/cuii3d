//! Scoreboard — per-player and per-faction match statistics.
//!
//! Provides [`Scoreboard`] as the authoritative server-side record of all
//! in-match statistics. It is renderer-agnostic: any UI layer (WGPU overlay,
//! ImGui panel, HUD) calls [`Scoreboard::snapshot`] to obtain a
//! [`ScoreboardSnapshot`] for display.
//!
//! # Integration
//! ```ignore
//! // server tick
//! scoreboard.record_kill(killer, victim, headshot, faction_manager);
//! scoreboard.tick(match_timer.snapshot());
//!
//! // renderer / HUD
//! let snap = scoreboard.snapshot();
//! for row in &snap.factions {
//!     render_faction_header(row.faction, row.score, row.kills);
//!     for player in &row.players {
//!         render_player_row(player);
//!     }
//! }
//! ```
// Rust guideline compliant 2026-02-21

use cuii3d_gateway::common::Faction;
use crate::game::modes::MatchTimerSnapshot;
use cuii3d_world::Entity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── Constants ────────────────────────────────────────────────────────────────

/// Kill/death ratio denominator floor — avoids division by zero.
///
/// Set to 1 so a player with 0 deaths shows their kill count as KDR.
const KDR_DEATH_FLOOR: u32 = 1;

// ── Player record ─────────────────────────────────────────────────────────────

/// Per-player in-match statistics row.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlayerRecord {
    pub entity: Entity,
    /// Display name sent during connect.
    pub name: String,
    pub faction: Faction,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub headshots: u32,
    /// Objective-mode contribution points (captures, defuses, …).
    pub objective_score: u32,
    /// Ping in milliseconds, updated from the network layer each tick.
    pub ping_ms: u32,
    /// Whether the player is currently connected.
    pub connected: bool,
}

impl PlayerRecord {
    /// Create a new record with zero stats.
    pub fn new(entity: Entity, name: impl Into<String>, faction: Faction) -> Self {
        Self {
            entity,
            name: name.into(),
            faction,
            kills: 0,
            deaths: 0,
            assists: 0,
            headshots: 0,
            objective_score: 0,
            ping_ms: 0,
            connected: true,
        }
    }

    /// Kill/death ratio, with a minimum denominator of 1.
    ///
    /// # Examples
    /// ```ignore
    /// let rec = PlayerRecord::new(e, "Alpha", Faction::Stormguard);
    /// assert_eq!(rec.kdr(), 0.0);
    /// ```
    pub fn kdr(&self) -> f32 {
        self.kills as f32 / self.deaths.max(KDR_DEATH_FLOOR) as f32
    }

    /// Combined sort key: kills desc, then deaths asc (lower is better).
    ///
    /// Used to produce the per-faction player ordering shown in scoreboards.
    fn sort_key(&self) -> (std::cmp::Reverse<u32>, u32) {
        (std::cmp::Reverse(self.kills), self.deaths)
    }
}

// ── Faction score aggregate ───────────────────────────────────────────────────

/// Aggregated per-faction row for the scoreboard header band.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactionScore {
    pub faction: Faction,
    /// Team score from [`MatchTimer`] (kills, captures, …).
    pub score: u32,
    pub kills: u32,
    pub deaths: u32,
    /// Players sorted by [`PlayerRecord::sort_key`].
    pub players: Vec<PlayerRecord>,
}

// ── Snapshot (renderer input) ─────────────────────────────────────────────────

/// Renderer-ready scoreboard snapshot — fully serializable.
///
/// Produced by [`Scoreboard::snapshot`]; valid for the tick it was captured.
/// Factions are sorted by score descending.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreboardSnapshot {
    /// Faction rows sorted by score descending.
    pub factions: Vec<FactionScore>,
    /// Seconds remaining in the current match phase.
    pub time_remaining_secs: u32,
    /// Current match state label (e.g. `"Playing"`, `"Overtime"`).
    pub match_state_label: String,
    /// Current round index; 0 when no per-round timer is active.
    pub current_round: u32,
    /// Total rounds configured; 0 when no per-round timer is active.
    pub round_count: u32,
}

// ── Scoreboard ────────────────────────────────────────────────────────────────

/// Server-authoritative scoreboard for one match session.
///
/// Updated each tick via [`Scoreboard::tick`]; interrogated by the UI via
/// [`Scoreboard::snapshot`]. All mutation is through the typed event methods
/// ([`record_kill`], [`record_assist`], [`record_objective`], [`update_ping`])
/// to keep stats consistent.
///
/// [`record_kill`]: Scoreboard::record_kill
/// [`record_assist`]: Scoreboard::record_assist
/// [`record_objective`]: Scoreboard::record_objective
/// [`update_ping`]: Scoreboard::update_ping
pub struct Scoreboard {
    /// Team scores indexed 0–2, mirrored from [`MatchTimer`].
    team_scores: [u32; 3],
    /// Flat player table keyed by entity.
    players: HashMap<Entity, PlayerRecord>,
    /// Cached snapshot re-built each tick.
    last_snapshot: Option<ScoreboardSnapshot>,
}

impl Scoreboard {
    /// Create an empty scoreboard.
    pub fn new() -> Self {
        Self {
            team_scores: [0; 3],
            players: HashMap::new(),
            last_snapshot: None,
        }
    }

    // ── Player registry ───────────────────────────────────────────────────────

    /// Register a new player; no-op if the entity is already present.
    pub fn add_player(&mut self, entity: Entity, name: impl Into<String>, faction: Faction) {
        self.players
            .entry(entity)
            .or_insert_with(|| PlayerRecord::new(entity, name, faction));
    }

    /// Mark a player as disconnected; their record is retained for the session.
    pub fn disconnect_player(&mut self, entity: Entity) {
        if let Some(rec) = self.players.get_mut(&entity) {
            rec.connected = false;
        }
    }

    // ── Event recording ───────────────────────────────────────────────────────

    /// Record a kill event, updating both players and team scores.
    ///
    /// `headshot` increments the killer's headshot counter. Pass `team_index`
    /// as the killer's faction team slot (0–2) to credit the team score.
    ///
    /// # Panics
    /// Does not panic — silently ignores unknown entities.
    pub fn record_kill(
        &mut self,
        killer: Entity,
        victim: Entity,
        headshot: bool,
        killer_team: usize,
    ) {
        if let Some(rec) = self.players.get_mut(&killer) {
            rec.kills += 1;
            if headshot {
                rec.headshots += 1;
            }
        }
        if let Some(rec) = self.players.get_mut(&victim) {
            rec.deaths += 1;
        }
        if let Some(slot) = self.team_scores.get_mut(killer_team) {
            *slot += 1;
        }
        self.last_snapshot = None;
    }

    /// Credit an assist to `helper`.
    pub fn record_assist(&mut self, helper: Entity) {
        if let Some(rec) = self.players.get_mut(&helper) {
            rec.assists += 1;
        }
        self.last_snapshot = None;
    }

    /// Credit objective score to `player` and their team.
    ///
    /// `points` is game-mode-specific (e.g. 1 per flag capture in CTF).
    pub fn record_objective(&mut self, player: Entity, player_team: usize, points: u32) {
        if let Some(rec) = self.players.get_mut(&player) {
            rec.objective_score += points;
        }
        if let Some(slot) = self.team_scores.get_mut(player_team) {
            *slot += points;
        }
        self.last_snapshot = None;
    }

    /// Update the network ping for a player.
    pub fn update_ping(&mut self, entity: Entity, ping_ms: u32) {
        if let Some(rec) = self.players.get_mut(&entity) {
            rec.ping_ms = ping_ms;
        }
        // Ping changes do not invalidate the structural snapshot.
    }

    // ── Tick ──────────────────────────────────────────────────────────────────

    /// Synchronise team scores from the match timer and rebuild the snapshot.
    ///
    /// Call once per server tick after [`MatchTimer::tick`].
    pub fn tick(&mut self, timer: &MatchTimerSnapshot) {
        self.team_scores = timer.scores;
        // Invalidate cached snapshot so the next call to `snapshot()` rebuilds.
        self.last_snapshot = None;
        // Eagerly rebuild so the UI never reads a stale snapshot.
        let _ = self.snapshot_inner(timer);
    }

    // ── Snapshot ──────────────────────────────────────────────────────────────

    /// Produce a renderer-ready snapshot, rebuilding only when the data changed.
    ///
    /// The snapshot borrows no internal data; callers may hold it across ticks.
    pub fn snapshot(&mut self, timer: &MatchTimerSnapshot) -> ScoreboardSnapshot {
        if let Some(ref snap) = self.last_snapshot {
            return snap.clone();
        }
        self.snapshot_inner(timer).clone()
    }

    fn snapshot_inner(&mut self, timer: &MatchTimerSnapshot) -> &ScoreboardSnapshot {
        // Group players by faction team slot (0 = Stormguard, 1 = Ironclad, 2 = Shadowtech).
        let mut faction_map: HashMap<usize, Vec<PlayerRecord>> = HashMap::new();
        for rec in self.players.values() {
            let slot = faction_to_team_slot(rec.faction);
            faction_map.entry(slot).or_default().push(rec.clone());
        }

        // Build FactionScore rows.
        let player_factions = [Faction::Stormguard, Faction::Ironclad, Faction::Shadowtech];
        let mut faction_rows: Vec<FactionScore> = player_factions
            .iter()
            .enumerate()
            .map(|(i, &faction)| {
                let mut players = faction_map.remove(&i).unwrap_or_default();
                players.sort_unstable_by_key(PlayerRecord::sort_key);
                let kills = players.iter().map(|p| p.kills).sum();
                let deaths = players.iter().map(|p| p.deaths).sum();
                FactionScore {
                    faction,
                    score: self.team_scores.get(i).copied().unwrap_or(0),
                    kills,
                    deaths,
                    players,
                }
            })
            .collect();

        // Sort factions by score descending.
        faction_rows.sort_unstable_by(|a, b| b.score.cmp(&a.score));

        let snap = ScoreboardSnapshot {
            factions: faction_rows,
            time_remaining_secs: timer.elapsed_secs,
            match_state_label: match_state_label(timer),
            current_round: timer.current_round,
            round_count: timer.config.round_count,
        };

        self.last_snapshot = Some(snap);
        self.last_snapshot.as_ref().unwrap()
    }
}

impl Default for Scoreboard {
    fn default() -> Self {
        Self::new()
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Map a player faction to its team slot index (0–2).
///
/// `TheLattice` is NPC-only; it maps to slot 0 as a safe fallback but should
/// never appear in the player registry.
fn faction_to_team_slot(faction: Faction) -> usize {
    match faction {
        Faction::Stormguard => 0,
        Faction::Ironclad => 1,
        Faction::Shadowtech => 2,
        Faction::TheLattice => 0,
    }
}

/// Short human-readable label for the current match state.
fn match_state_label(timer: &MatchTimerSnapshot) -> String {
    use crate::game::modes::MatchState;
    match timer.state {
        MatchState::Waiting => "Waiting".into(),
        MatchState::PreMatch => "Starting…".into(),
        MatchState::Playing => {
            if timer.config.round_count > 0 {
                format!("Round {}/{}", timer.current_round, timer.config.round_count)
            } else {
                "Playing".into()
            }
        }
        MatchState::Halftime => "Halftime".into(),
        MatchState::Overtime => "Overtime".into(),
        MatchState::SuddenDeath => "Sudden Death".into(),
        MatchState::MatchOver => "Match Over".into(),
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::modes::{MatchState, MatchTimerConfig};

    fn dummy_timer() -> MatchTimerSnapshot {
        MatchTimerSnapshot {
            config: MatchTimerConfig::default(),
            state: MatchState::Playing,
            elapsed_secs: 60,
            round_elapsed_secs: 60,
            current_round: 1,
            scores: [5, 3, 2],
            leaderboard: Vec::new(),
            overtime_active: false,
            sudden_death_active: false,
        }
    }

    fn entity(id: u32) -> Entity {
        id
    }

    #[test]
    fn kdr_zero_deaths() {
        let mut rec = PlayerRecord::new(entity(0), "Ghost", Faction::Shadowtech);
        rec.kills = 10;
        assert!((rec.kdr() - 10.0).abs() < f32::EPSILON);
    }

    #[test]
    fn kdr_normal() {
        let mut rec = PlayerRecord::new(entity(1), "Tank", Faction::Ironclad);
        rec.kills = 6;
        rec.deaths = 3;
        assert!((rec.kdr() - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn scoreboard_kill_credits_team() {
        let mut sb = Scoreboard::new();
        let k = entity(0);
        let v = entity(1);
        sb.add_player(k, "Killer", Faction::Stormguard);
        sb.add_player(v, "Victim", Faction::Ironclad);

        sb.record_kill(k, v, false, 0);

        assert_eq!(sb.team_scores[0], 1);
        assert_eq!(sb.players[&k].kills, 1);
        assert_eq!(sb.players[&v].deaths, 1);
    }

    #[test]
    fn scoreboard_headshot_flag() {
        let mut sb = Scoreboard::new();
        let k = entity(10);
        let v = entity(11);
        sb.add_player(k, "Sniper", Faction::Shadowtech);
        sb.add_player(v, "Target", Faction::Stormguard);

        sb.record_kill(k, v, true, 2);
        assert_eq!(sb.players[&k].headshots, 1);
    }

    #[test]
    fn snapshot_factions_sorted_by_score() {
        let mut sb = Scoreboard::new();
        let timer = MatchTimerSnapshot {
            scores: [1, 10, 5],
            ..dummy_timer()
        };
        sb.tick(&timer);
        let snap = sb.snapshot(&timer);

        // Ironclad (slot 1, score 10) should be first.
        assert_eq!(snap.factions[0].faction, Faction::Ironclad);
        assert_eq!(snap.factions[0].score, 10);
    }

    #[test]
    fn match_state_round_label() {
        let timer = MatchTimerSnapshot {
            config: MatchTimerConfig {
                round_count: 3,
                ..MatchTimerConfig::default()
            },
            current_round: 2,
            ..dummy_timer()
        };
        assert_eq!(match_state_label(&timer), "Round 2/3");
    }
}
