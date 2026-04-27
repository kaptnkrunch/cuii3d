use cuii3d_common::rules::game_rules::{GameRuleSet, WinCondition, MatchConfig, GameMode, OvertimeType};

pub fn default_match_config() -> MatchConfig {
    MatchConfig {
        game_mode: GameMode::TeamDeathmatch,
        match_time_secs: 600,
        round_count: 0,
        round_time_secs: 0,
        halftime_enabled: false,
        overtime_enabled: true,
        overtime_type: OvertimeType::Standard,
        sudden_death_enabled: true,
        score_to_win: 50,
    }
}

pub fn default_game_rule_set() -> GameRuleSet {
    GameRuleSet {
        team_damage: false,
        score_multiplier: [1.0, 1.0, 1.0],
        win_condition: WinCondition::KillLimit(50),
        respawn_time: 5.0,
        max_players_per_faction: 8,
        match_config: default_match_config(),
        is_private: false,
        password_hash: None,
    }
}

pub fn set_private(rule_set: &mut GameRuleSet, password: &str) {
    rule_set.is_private = true;
    rule_set.password_hash = Some(hash_password(password));
}

pub fn verify_password(rule_set: &GameRuleSet, password: &str) -> bool {
    rule_set.password_hash
        .map_or(true, |h| h == hash_password(password))
}

fn hash_password(password: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    password.hash(&mut hasher);
    hasher.finish()
}

pub fn game_mode_display_name(mode: GameMode) -> &'static str {
    match mode {
        GameMode::TeamDeathmatch => "Team Deathmatch",
        GameMode::FreeForAll => "Free For All",
        GameMode::CaptureTheFlag => "Capture The Flag",
        GameMode::SearchAndDestroy => "Search & Destroy",
        GameMode::ControlPoint => "Control Point",
    }
}

pub fn game_mode_is_team_based(mode: GameMode) -> bool {
    !matches!(mode, GameMode::FreeForAll)
}

pub fn game_mode_max_score(mode: GameMode) -> u32 {
    match mode {
        GameMode::TeamDeathmatch => 50,
        GameMode::FreeForAll => 30,
        GameMode::CaptureTheFlag => 3,
        GameMode::SearchAndDestroy => 5,
        GameMode::ControlPoint => 500,
    }
}
