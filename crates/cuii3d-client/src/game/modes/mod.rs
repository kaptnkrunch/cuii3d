//! Game modes: Deathmatch, TeamDeathmatch, CaptureTheFlag, PvEDefense, FreeForAll CHAOS.
//! Also contains MatchTimer for match flow control.
// Rust guideline compliant 2026-02-21

pub mod chaos_events;

use cuii3d_ai::cellular_automata::{CellState, CellularAutomaton, LivingBeing};
use cuii3d_gateway::common::Faction;
use crate::game::modes::chaos_events::{ChaosEventManager, ChaosPhase};
use glam::Vec3;
use cuii3d_world::{Entity, World};
use cuii3d_world::OvertimeType;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::time::Instant;

// ─── GameMode trait ───────────────────────────────────────────────────────────

pub trait GameMode: Send + Sync {
    fn tick(&mut self, world: &mut World, dt: f32);
    fn on_player_death(&mut self, player: Entity, killer: Entity, world: &mut World);
    fn get_spawn_point(&self, faction: Faction) -> Vec3;
    fn is_round_over(&self) -> bool;
    fn mode_name(&self) -> &'static str;
}

// ─── Deathmatch ───────────────────────────────────────────────────────────────

pub struct Deathmatch {
    pub score_limit: u32,
    pub scores: Vec<(Entity, u32)>,
    pub time_elapsed: f32,
}

impl Deathmatch {
    pub fn new(score_limit: u32) -> Self {
        Self {
            score_limit,
            scores: Vec::new(),
            time_elapsed: 0.0,
        }
    }
}

impl GameMode for Deathmatch {
    fn tick(&mut self, _world: &mut World, dt: f32) {
        self.time_elapsed += dt;
    }
    fn on_player_death(&mut self, _player: Entity, killer: Entity, _world: &mut World) {
        if let Some(entry) = self.scores.iter_mut().find(|(e, _)| *e == killer) {
            entry.1 += 1;
        } else {
            self.scores.push((killer, 1));
        }
    }
    fn get_spawn_point(&self, _faction: Faction) -> Vec3 {
        Vec3::new(0.0, 2.0, 0.0)
    }
    fn is_round_over(&self) -> bool {
        self.scores.iter().any(|(_, s)| *s >= self.score_limit)
    }
    fn mode_name(&self) -> &'static str {
        "Deathmatch"
    }
}

// ─── Free For All CHAOS ──────────────────────────────────────────────────────

pub struct FreeForAll {
    pub score_limit: u32,
    pub scores: Vec<(Entity, u32)>,
    pub time_elapsed: f32,
    pub spawn_radius: f32,
    pub chaos_manager: ChaosEventManager,
    pub instant_respawn: bool,
    pub spawn_protection: f32,
}

impl FreeForAll {
    pub fn new() -> Self {
        Self {
            score_limit: 30,
            scores: Vec::new(),
            time_elapsed: 0.0,
            spawn_radius: 50.0,
            chaos_manager: ChaosEventManager::new(Vec3::new(0.0, 0.0, 0.0)),
            instant_respawn: true,
            spawn_protection: 2.0,
        }
    }

    pub fn with_map_center(mut self, center: Vec3) -> Self {
        self.chaos_manager = ChaosEventManager::new(center);
        self
    }

    pub fn get_event_messages(&mut self) -> Vec<String> {
        self.chaos_manager.get_messages()
    }

    pub fn current_event(&self) -> Option<&'static str> {
        self.chaos_manager.current_event_name()
    }

    pub fn chaos_phase(&self) -> ChaosPhase {
        self.chaos_manager.phase()
    }

    pub fn time_until_next_event(&self) -> f32 {
        self.chaos_manager.time_until_next_event()
    }
}

impl Default for FreeForAll {
    fn default() -> Self {
        Self::new()
    }
}

impl GameMode for FreeForAll {
    fn tick(&mut self, _world: &mut World, dt: f32) {
        self.time_elapsed += dt;

        let player_positions: Vec<(u64, Vec3)> = Vec::new();
        self.chaos_manager.update(player_positions, dt);
    }

    fn on_player_death(&mut self, _player: Entity, killer: Entity, _world: &mut World) {
        if let Some(entry) = self.scores.iter_mut().find(|(e, _)| *e == killer) {
            entry.1 += 1;
        } else {
            self.scores.push((killer, 1));
        }
    }

    fn get_spawn_point(&self, _faction: Faction) -> Vec3 {
        use std::f32::consts::TAU;
        let angle = rand::random::<f32>() * TAU;
        let radius = self.spawn_radius * rand::random::<f32>().sqrt();
        let x = angle.cos() * radius;
        let z = angle.sin() * radius;
        Vec3::new(x, 2.0, z)
    }

    fn is_round_over(&self) -> bool {
        self.scores.iter().any(|(_, s)| *s >= self.score_limit)
    }

    fn mode_name(&self) -> &'static str {
        "FreeForAll"
    }
}

// ─── Team Deathmatch ──────────────────────────────────────────────────────────

pub struct TeamDeathmatch {
    pub score_limit: u32,
    pub team_scores: [u32; 3],
    pub time_elapsed: f32,
}

impl TeamDeathmatch {
    pub fn new(score_limit: u32) -> Self {
        Self {
            score_limit,
            team_scores: [0; 3],
            time_elapsed: 0.0,
        }
    }
}

impl GameMode for TeamDeathmatch {
    fn tick(&mut self, _world: &mut World, dt: f32) {
        self.time_elapsed += dt;
    }
    fn on_player_death(&mut self, _player: Entity, _killer: Entity, _world: &mut World) {
        // team attribution handled by FactionManager
    }
    fn get_spawn_point(&self, faction: Faction) -> Vec3 {
        match faction {
            Faction::Stormguard => Vec3::new(-30.0, 2.0, 0.0),
            Faction::Ironclad => Vec3::new(30.0, 2.0, 0.0),
            Faction::Shadowtech => Vec3::new(0.0, 2.0, 30.0),
            Faction::TheLattice => Vec3::new(0.0, 6.0, 60.0),
        }
    }
    fn is_round_over(&self) -> bool {
        self.team_scores.iter().any(|&s| s >= self.score_limit)
    }
    fn mode_name(&self) -> &'static str {
        "TeamDeathmatch"
    }
}

// ─── Capture the Flag ─────────────────────────────────────────────────────────

pub struct CaptureTheFlag {
    pub captures_to_win: u32,
    pub team_captures: [u32; 3],
    pub flag_positions: [Vec3; 3],
    pub time_elapsed: f32,
}

impl CaptureTheFlag {
    pub fn new(captures: u32) -> Self {
        Self {
            captures_to_win: captures,
            team_captures: [0; 3],
            flag_positions: [
                Vec3::new(-40.0, 1.0, 0.0),
                Vec3::new(40.0, 1.0, 0.0),
                Vec3::new(0.0, 1.0, 40.0),
            ],
            time_elapsed: 0.0,
        }
    }
}

impl GameMode for CaptureTheFlag {
    fn tick(&mut self, _world: &mut World, dt: f32) {
        self.time_elapsed += dt;
    }
    fn on_player_death(&mut self, _player: Entity, _killer: Entity, _world: &mut World) {}
    fn get_spawn_point(&self, faction: Faction) -> Vec3 {
        match faction {
            Faction::Stormguard => Vec3::new(-35.0, 2.0, 0.0),
            Faction::Ironclad => Vec3::new(35.0, 2.0, 0.0),
            Faction::Shadowtech => Vec3::new(0.0, 2.0, 35.0),
            Faction::TheLattice => Vec3::new(0.0, 6.0, 65.0),
        }
    }
    fn is_round_over(&self) -> bool {
        self.team_captures
            .iter()
            .any(|&c| c >= self.captures_to_win)
    }
    fn mode_name(&self) -> &'static str {
        "CaptureTheFlag"
    }
}

// ─── PvE Defense ─────────────────────────────────────────────────────────────

pub struct PvEDefense {
    pub wave: u32,
    pub enemies_alive: u32,
    pub base_health: f32,
    pub time_elapsed: f32,
}

impl PvEDefense {
    pub fn new() -> Self {
        Self {
            wave: 0,
            enemies_alive: 0,
            base_health: 1000.0,
            time_elapsed: 0.0,
        }
    }

    /// Spawn a Lattice CA wave — extracted from to_merge/mod.rs.
    /// Wave intensity scales with wave number; entities use LivingBeing component.
    pub fn spawn_lattice_wave(&mut self, world: &mut World, ca: &mut CellularAutomaton, wave: u32) {
        self.wave = wave;
        let intensity = (wave as f32 * 1.8).min(25.0) as usize;

        for i in 0..intensity {
            let base_x = (i as i32 % 12) * 9 - 55;
            let base_z = (i as i32 / 12) * 11 + 40;
            let pos = Vec3::new(base_x as f32, 6.0, base_z as f32);

            let e = world.spawn();
            world.insert(
                e,
                LivingBeing {
                    state: CellState::Alive,
                    faction: Faction::TheLattice,
                    health: 180.0 + wave as f32 * 45.0,
                    max_health: 180.0 + wave as f32 * 45.0,
                    age: 0,
                    energy: 80.0,
                    position: pos,
                    velocity: Vec3::ZERO,
                    last_ca_tick: 0,
                    last_known_target: None,
                },
            );

            // Seed CA grid at this position
            ca.insert_cell(base_x, 6, base_z, CellState::Alive);

            // Every 5th entity: seed a glider-like pattern (3×3 offset)
            if i % 5 == 0 {
                for &(dx, dz) in &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)] {
                    ca.insert_cell(base_x + dx, 6, base_z + dz, CellState::Swarming);
                }
            }
        }

        self.enemies_alive += intensity as u32;
        log::info!(
            "[PvEDefense] Wave {} spawned {} Lattice entities",
            wave,
            intensity
        );
    }
}

impl Default for PvEDefense {
    fn default() -> Self {
        Self::new()
    }
}

impl GameMode for PvEDefense {
    fn tick(&mut self, _world: &mut World, dt: f32) {
        self.time_elapsed += dt;
    }
    fn on_player_death(&mut self, _player: Entity, _killer: Entity, _world: &mut World) {
        self.base_health -= 50.0;
    }
    fn get_spawn_point(&self, faction: Faction) -> Vec3 {
        match faction {
            Faction::TheLattice => Vec3::new(0.0, 6.0, 80.0),
            _ => Vec3::new(0.0, 2.0, 0.0),
        }
    }
    fn is_round_over(&self) -> bool {
        self.base_health <= 0.0 || self.enemies_alive == 0
    }
    fn mode_name(&self) -> &'static str {
        "PvEDefense"
    }
}

// ─── Search and Destroy ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnDRoundState {
    Preparation,
    Active,
    Planted,
    Defused,
    RoundOver,
}

pub struct SearchAndDestroy {
    pub score_limit: u32,
    pub team_scores: [u32; 2],
    pub round_state: SnDRoundState,
    pub attacker_site: Vec3,
    pub defender_site: Vec3,
    pub current_site: Vec3,
    pub bomb_planted: bool,
    pub bomb_position: Option<Vec3>,
    pub round_time: f32,
    pub max_round_time: f32,
    pub plant_time: f32,
    pub defuse_time: f32,
    pub time_remaining: f32,
    pub round_number: u32,
}

impl SearchAndDestroy {
    pub fn new() -> Self {
        Self {
            score_limit: 5,
            team_scores: [0, 0],
            round_state: SnDRoundState::Preparation,
            attacker_site: Vec3::new(-30.0, 1.0, 0.0),
            defender_site: Vec3::new(30.0, 1.0, 0.0),
            current_site: Vec3::new(-30.0, 1.0, 0.0),
            bomb_planted: false,
            bomb_position: None,
            round_time: 120.0,
            max_round_time: 120.0,
            plant_time: 4.0,
            defuse_time: 5.0,
            time_remaining: 120.0,
            round_number: 0,
        }
    }

    pub fn start_round(&mut self, site: Vec3) {
        self.round_state = SnDRoundState::Preparation;
        self.current_site = site;
        self.bomb_planted = false;
        self.bomb_position = None;
        self.time_remaining = self.round_time;
        self.round_number += 1;
    }

    pub fn plant_bomb(&mut self, position: Vec3) -> bool {
        if self.round_state == SnDRoundState::Active && !self.bomb_planted {
            self.bomb_position = Some(position);
            self.bomb_planted = true;
            self.round_state = SnDRoundState::Planted;
            self.time_remaining = 45.0;
            true
        } else {
            false
        }
    }

    pub fn defuse_bomb(&mut self) -> bool {
        if self.round_state == SnDRoundState::Planted {
            self.time_remaining -= self.defuse_time;
            if self.time_remaining <= 0.0 {
                self.round_state = SnDRoundState::Defused;
                self.team_scores[1] += 1;
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn detonate_bomb(&mut self) {
        if self.round_state == SnDRoundState::Planted && self.time_remaining <= 0.0 {
            self.round_state = SnDRoundState::RoundOver;
            self.team_scores[0] += 1;
        }
    }

    pub fn end_round(&mut self, winner: u8) {
        self.round_state = SnDRoundState::RoundOver;
        if winner < 2 {
            self.team_scores[winner as usize] += 1;
        }
    }
}

impl Default for SearchAndDestroy {
    fn default() -> Self {
        Self::new()
    }
}

impl GameMode for SearchAndDestroy {
    fn tick(&mut self, _world: &mut World, dt: f32) {
        match self.round_state {
            SnDRoundState::Preparation => {
                self.time_remaining -= dt;
                if self.time_remaining <= 0.0 {
                    self.round_state = SnDRoundState::Active;
                    self.time_remaining = self.max_round_time;
                }
            }
            SnDRoundState::Active | SnDRoundState::Planted => {
                self.time_remaining -= dt;
                if self.time_remaining <= 0.0 {
                    if self.round_state == SnDRoundState::Planted {
                        self.detonate_bomb();
                    } else {
                        self.round_state = SnDRoundState::RoundOver;
                    }
                }
            }
            _ => {}
        }
    }

    fn on_player_death(&mut self, _player: Entity, _killer: Entity, _world: &mut World) {}

    fn get_spawn_point(&self, faction: Faction) -> Vec3 {
        match faction {
            Faction::Stormguard | Faction::Shadowtech => self.attacker_site,
            Faction::Ironclad => self.defender_site,
            Faction::TheLattice => Vec3::new(0.0, 6.0, 60.0),
        }
    }

    fn is_round_over(&self) -> bool {
        self.round_state == SnDRoundState::RoundOver
            || self.team_scores.iter().any(|&s| s >= self.score_limit)
    }

    fn mode_name(&self) -> &'static str {
        "SearchAndDestroy"
    }
}

// ─── Control Point ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlPoint {
    pub id: u8,
    pub position: Vec3,
    pub name: String,
    pub capture_progress: f32,
    pub contested: bool,
    pub captured_by: Option<u8>,
    pub radius: f32,
}

impl ControlPoint {
    pub fn new(id: u8, position: Vec3, name: &str) -> Self {
        Self {
            id,
            position,
            name: name.to_string(),
            capture_progress: 0.0,
            contested: false,
            captured_by: None,
            radius: 10.0,
        }
    }

    pub fn is_contested(&self) -> bool {
        self.contested
    }

    pub fn capture_percent(&self) -> f32 {
        (self.capture_progress * 100.0).clamp(0.0, 100.0)
    }
}

pub struct ControlPointMode {
    pub score_limit: u32,
    pub team_scores: [u32; 3],
    pub points: Vec<ControlPoint>,
    pub tick_rate: f32,
    pub capture_time: f32,
    pub decay_rate: f32,
    pub time_elapsed: f32,
}

impl ControlPointMode {
    pub fn new() -> Self {
        Self {
            score_limit: 500,
            team_scores: [0, 0, 0],
            points: vec![
                ControlPoint::new(0, Vec3::new(-40.0, 1.0, 0.0), "Alpha"),
                ControlPoint::new(1, Vec3::new(0.0, 1.0, 0.0), "Bravo"),
                ControlPoint::new(2, Vec3::new(40.0, 1.0, 0.0), "Charlie"),
            ],
            tick_rate: 0.5,
            capture_time: 25.0,
            decay_rate: 10.0,
            time_elapsed: 0.0,
        }
    }

    fn get_teams_near_point(_point: &ControlPoint, world: &World) -> Vec<u8> {
        let teams = Vec::new();
        let _ = world;
        teams
    }

    fn tick_point(
        point: &mut ControlPoint,
        teams: Vec<u8>,
        decay_rate: f32,
        tick_rate: f32,
        capture_time: f32,
        team_scores: &mut [u32],
    ) {
        if teams.is_empty() {
            if point.capture_progress > 0.0 {
                point.capture_progress -= decay_rate * tick_rate;
                point.capture_progress = point.capture_progress.max(0.0);
            }
            point.contested = false;
            point.captured_by = None;
        } else if teams.len() == 1 {
            point.capture_progress += tick_rate / capture_time;
            point.captured_by = Some(teams[0]);
            point.contested = false;

            if point.capture_progress >= 1.0 {
                point.capture_progress = 1.0;
                let owner = teams[0];
                if point.captured_by != Some(owner) {
                    for (i, team_score) in team_scores.iter_mut().enumerate() {
                        if i != owner as usize {
                            *team_score = team_score.saturating_sub(10);
                        }
                    }
                }
                team_scores[owner as usize] += 1;
            }
        } else {
            point.contested = true;
            point.capture_progress = 0.0;
            point.captured_by = None;
        }
    }
}

impl Default for ControlPointMode {
    fn default() -> Self {
        Self::new()
    }
}

impl GameMode for ControlPointMode {
    fn tick(&mut self, _world: &mut World, dt: f32) {
        self.time_elapsed += dt;

        for point in &mut self.points {
            let teams = Self::get_teams_near_point(point, _world);
            Self::tick_point(
                point,
                teams,
                self.decay_rate,
                self.tick_rate,
                self.capture_time,
                &mut self.team_scores,
            );
        }
    }

    fn on_player_death(&mut self, _player: Entity, _killer: Entity, _world: &mut World) {}

    fn get_spawn_point(&self, faction: Faction) -> Vec3 {
        match faction {
            Faction::Stormguard => Vec3::new(-40.0, 2.0, 10.0),
            Faction::Ironclad => Vec3::new(40.0, 2.0, -10.0),
            Faction::Shadowtech => Vec3::new(0.0, 2.0, 20.0),
            Faction::TheLattice => Vec3::new(0.0, 6.0, 60.0),
        }
    }

    fn is_round_over(&self) -> bool {
        self.team_scores.iter().any(|&s| s >= self.score_limit)
    }

    fn mode_name(&self) -> &'static str {
        "ControlPoint"
    }
}

// ─── Downcast support ─────────────────────────────────────────────────────────

pub trait AsAny {
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl AsAny for Deathmatch {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl AsAny for TeamDeathmatch {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl AsAny for CaptureTheFlag {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl AsAny for PvEDefense {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl AsAny for FreeForAll {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl AsAny for SearchAndDestroy {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl AsAny for ControlPointMode {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

// ─── Match Timer ─────────────────────────────────────────────────────────────
//
// `MatchTimer` drives match flow: PreMatch → Playing → (Halftime) →
// (Overtime | SuddenDeath) → MatchOver.
//
// Serializable fields (`config`, `state`, `scores`, flags) are separated from
// the non-serializable `Instant` handles so that snapshot replication only
// needs to touch `MatchTimerSnapshot`.

/// Serializable snapshot of match state for network replication.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchTimerSnapshot {
    pub config: MatchTimerConfig,
    pub state: MatchState,
    /// Seconds elapsed in the current phase, captured at snapshot time.
    pub elapsed_secs: u32,
    /// Seconds elapsed in the current round.
    pub round_elapsed_secs: u32,
    pub current_round: u32,
    pub scores: [u32; 3],
    pub leaderboard: Vec<(String, u32)>,
    pub overtime_active: bool,
    pub sudden_death_active: bool,
}

/// Live match timer; owns `Instant` handles and drives state transitions.
///
/// Use [`MatchTimer::snapshot`] to produce a [`MatchTimerSnapshot`] for
/// serialization or replication.
pub struct MatchTimer {
    pub config: MatchTimerConfig,
    pub state: MatchState,
    pub scores: [u32; 3],
    pub leaderboard: Vec<(String, u32)>,
    pub overtime_active: bool,
    pub sudden_death_active: bool,
    pub current_round: u32,
    /// Monotonic start of the entire match (set when entering `Playing`).
    match_start: Option<Instant>,
    /// Monotonic start of the current round.
    round_start: Option<Instant>,
}

/// Configuration for a match; fully serializable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchTimerConfig {
    /// Total match duration in seconds.
    pub match_time_secs: u32,
    /// Per-round time limit; 0 = no per-round limit.
    pub round_time_secs: u32,
    /// Number of rounds to play; 0 = single match (no rounds).
    pub round_count: u32,
    pub halftime_enabled: bool,
    /// Elapsed seconds at which halftime triggers (e.g. 300 for a 600 s match).
    pub halftime_at: u32,
    pub overtime_enabled: bool,
    pub overtime_type: OvertimeType,
    pub sudden_death_enabled: bool,
    /// Score any team must reach to end the match early.
    pub score_to_win: u32,
    /// Required lead to confirm a winner in overtime; 0 = first to `score_to_win`.
    pub win_by: u32,
    /// Pre-match countdown in seconds before `Playing` begins.
    pub pre_match_countdown: u32,
}

impl Default for MatchTimerConfig {
    fn default() -> Self {
        Self {
            match_time_secs: 600,
            round_time_secs: 0,
            round_count: 0,
            halftime_enabled: false,
            // Half of match_time_secs; must be updated if match_time_secs changes.
            halftime_at: 300,
            overtime_enabled: true,
            overtime_type: OvertimeType::Standard,
            sudden_death_enabled: true,
            // Standard TDM score cap.
            score_to_win: 50,
            win_by: 0,
            pre_match_countdown: 10,
        }
    }
}

/// Phase the match is currently in.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MatchState {
    /// Lobby — waiting for players / ready check.
    Waiting,
    /// Countdown before the first round starts.
    PreMatch,
    /// Live gameplay.
    Playing,
    /// Mid-match break (halftime swap or between rounds).
    Halftime,
    /// Timed extension after a draw.
    Overtime,
    /// Single-kill (or single-score) extension; triggers after overtime tie.
    SuddenDeath,
    /// Match concluded; use [`MatchTimer::winner`] to read the result.
    MatchOver,
}

impl Default for MatchTimer {
    fn default() -> Self {
        Self::new(MatchTimerConfig::default())
    }
}

impl MatchTimer {
    /// Create a new timer in `Waiting` state with the given config.
    pub fn new(config: MatchTimerConfig) -> Self {
        Self {
            config,
            state: MatchState::Waiting,
            scores: [0; 3],
            leaderboard: Vec::new(),
            overtime_active: false,
            sudden_death_active: false,
            current_round: 0,
            match_start: None,
            round_start: None,
        }
    }

    // ── State transitions ─────────────────────────────────────────────────────

    /// Advance from `Waiting` to `PreMatch`, beginning the countdown.
    pub fn start_prematch(&mut self) {
        self.state = MatchState::PreMatch;
        self.match_start = Some(Instant::now());
    }

    /// Advance from `PreMatch` to `Playing`, recording the match start time.
    pub fn start_match(&mut self) {
        self.state = MatchState::Playing;
        self.current_round = 1;
        let now = Instant::now();
        self.match_start = Some(now);
        self.round_start = Some(now);
    }

    // ── Per-frame update ──────────────────────────────────────────────────────

    /// Advance match state; call once per server tick.
    pub fn tick(&mut self) {
        let now = Instant::now();

        match self.state {
            MatchState::Waiting => {}

            MatchState::PreMatch => {
                if let Some(start) = self.match_start {
                    let elapsed = now.duration_since(start).as_secs() as u32;
                    if elapsed >= self.config.pre_match_countdown {
                        self.start_match();
                    }
                }
            }

            MatchState::Playing => {
                let elapsed = self.match_elapsed_secs(now);
                let round_elapsed = self.round_elapsed_secs(now);

                // Score-based early termination.
                if self.is_winner_decided() {
                    self.state = MatchState::MatchOver;
                    return;
                }

                // Per-round expiry (only when round_count > 0 and round_time_secs > 0).
                if self.config.round_count > 0
                    && self.config.round_time_secs > 0
                    && round_elapsed >= self.config.round_time_secs
                {
                    self.advance_round();
                    return;
                }

                // Halftime trigger.
                if self.config.halftime_enabled && elapsed >= self.config.halftime_at {
                    self.state = MatchState::Halftime;
                    return;
                }

                // Match time expiry.
                if elapsed >= self.config.match_time_secs {
                    self.handle_match_end();
                }
            }

            MatchState::Halftime => {
                // Resume after a brief halftime break; the round resets.
                // Halftime duration is fixed at 30 s; adjust if needed.
                const HALFTIME_DURATION_SECS: u32 = 30;
                let elapsed = self.round_elapsed_secs(now);
                if elapsed >= HALFTIME_DURATION_SECS {
                    self.round_start = Some(now);
                    self.state = MatchState::Playing;
                }
            }

            MatchState::Overtime | MatchState::SuddenDeath => {
                if self.is_winner_decided() {
                    self.state = MatchState::MatchOver;
                }
            }

            MatchState::MatchOver => {}
        }
    }

    // ── Score API ─────────────────────────────────────────────────────────────

    /// Award `points` to `team` (0, 1, or 2). Silently ignores out-of-range indices.
    pub fn add_score(&mut self, team: usize, points: u32) {
        if let Some(slot) = self.scores.get_mut(team) {
            *slot += points;
        }
    }

    // ── Queries ───────────────────────────────────────────────────────────────

    /// Seconds remaining in the current match phase.
    pub fn time_remaining(&self) -> u32 {
        let elapsed = self.match_elapsed_secs(Instant::now());
        self.config.match_time_secs.saturating_sub(elapsed)
    }

    /// Seconds remaining in the current round, or 0 if no per-round timer.
    pub fn round_time_remaining(&self) -> u32 {
        if self.config.round_time_secs == 0 {
            return 0;
        }
        let elapsed = self.round_elapsed_secs(Instant::now());
        self.config.round_time_secs.saturating_sub(elapsed)
    }

    /// Returns `true` while in overtime or sudden death.
    pub fn is_overtime(&self) -> bool {
        matches!(self.state, MatchState::Overtime | MatchState::SuddenDeath)
    }

    /// Returns `true` once the match has concluded.
    pub fn is_match_over(&self) -> bool {
        self.state == MatchState::MatchOver
    }

    /// Returns the winning team index (0–2) after the match ends, or `None`.
    pub fn winner(&self) -> Option<u8> {
        if self.state != MatchState::MatchOver {
            return None;
        }
        // Highest score wins; ties are unresolved (returns the first-indexed leader).
        let best = self
            .scores
            .iter()
            .enumerate()
            .max_by_key(|(_, &s)| s)
            .map(|(i, _)| i)
            .unwrap_or(0);
        Some(best as u8)
    }

    /// Produce a serializable snapshot for network replication.
    pub fn snapshot(&self) -> MatchTimerSnapshot {
        let now = Instant::now();
        MatchTimerSnapshot {
            config: self.config.clone(),
            state: self.state,
            elapsed_secs: self.match_elapsed_secs(now),
            round_elapsed_secs: self.round_elapsed_secs(now),
            current_round: self.current_round,
            scores: self.scores,
            leaderboard: self.leaderboard.clone(),
            overtime_active: self.overtime_active,
            sudden_death_active: self.sudden_death_active,
        }
    }

    // ── Internal helpers ──────────────────────────────────────────────────────

    fn match_elapsed_secs(&self, now: Instant) -> u32 {
        self.match_start
            .map(|s| now.duration_since(s).as_secs() as u32)
            .unwrap_or(0)
    }

    fn round_elapsed_secs(&self, now: Instant) -> u32 {
        self.round_start
            .map(|s| now.duration_since(s).as_secs() as u32)
            .unwrap_or(0)
    }

    fn advance_round(&mut self) {
        if self.current_round >= self.config.round_count {
            self.handle_match_end();
        } else {
            self.current_round += 1;
            self.round_start = Some(Instant::now());
            // Inter-round pause uses Halftime state (30 s fixed duration).
            self.state = MatchState::Halftime;
        }
    }

    fn handle_match_end(&mut self) {
        if self.is_score_tied() && self.config.overtime_enabled {
            if self.config.sudden_death_enabled && self.is_close_match() {
                self.state = MatchState::SuddenDeath;
                self.sudden_death_active = true;
            } else {
                self.state = MatchState::Overtime;
                self.overtime_active = true;
            }
        } else {
            self.state = MatchState::MatchOver;
        }
    }

    /// Returns `true` if any two factions share the highest score.
    fn is_score_tied(&self) -> bool {
        let max = self.scores.iter().copied().max().unwrap_or(0);
        self.scores.iter().filter(|&&s| s == max).count() > 1
    }

    /// Returns `true` if the top two scores are within 5 points — triggers sudden death.
    fn is_close_match(&self) -> bool {
        let mut sorted = self.scores;
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        // Difference between the top two factions.
        sorted[0].abs_diff(sorted[1]) <= 5
    }

    /// Returns `true` when a single team has met the win condition.
    fn is_winner_decided(&self) -> bool {
        let win = self.config.score_to_win;
        let by = self.config.win_by;
        if by == 0 {
            return self.scores.iter().any(|&s| s >= win);
        }
        // win_by: must lead by at least `by` over every other team.
        for (i, &si) in self.scores.iter().enumerate() {
            if si < win {
                continue;
            }
            let leads_all = self
                .scores
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .all(|(_, &sj)| si.saturating_sub(sj) >= by);
            if leads_all {
                return true;
            }
        }
        false
    }
}
