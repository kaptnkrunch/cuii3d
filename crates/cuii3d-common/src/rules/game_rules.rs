//! Game rules and match configuration.
//!
//! Defines the parameters for match duration, win conditions, and overtime.


#[derive(Clone, Debug)]
pub struct GameRuleSet {
    pub team_damage: bool,
    pub score_multiplier: [f32; 3],
    pub win_condition: WinCondition,
    pub respawn_time: f32,
    pub max_players_per_faction: u32,
    pub match_config: MatchConfig,
    pub is_private: bool,
    pub password_hash: Option<u64>,
}

#[derive(Clone, Debug)]
pub enum WinCondition {
    KillLimit(u32),
    CapturePoints(u32),
    TimeLimit(f32),
    ScoreLimit(u32),
}

#[derive(Clone, Debug)]
pub struct MatchConfig {
    pub game_mode: GameMode,
    pub match_time_secs: u32,
    pub round_count: u32,
    pub round_time_secs: u32,
    pub halftime_enabled: bool,
    pub overtime_enabled: bool,
    pub overtime_type: OvertimeType,
    pub sudden_death_enabled: bool,
    pub score_to_win: u32,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum GameMode {
    TeamDeathmatch,
    FreeForAll,
    CaptureTheFlag,
    SearchAndDestroy,
    ControlPoint,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum OvertimeType {
    Standard,
    Bracket,
    FirstTo,
}
