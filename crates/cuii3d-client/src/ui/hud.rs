//! In-game HUD — Kill Feed + Scoreboard
//!
//! Kill feed: timed entries that slide in and fade out.
//! Scoreboard: full overlay with per-faction standings, K/D/A, ping.

use cuii3d_render::MemoryDiagnostics;
use crate::ui::style::*;
use crate::ui::overlay_window;
use imgui::Ui;
use std::time::{Duration, Instant};

// ─── Kill Feed ────────────────────────────────────────────────────────────────

/// One kill feed entry.
#[derive(Debug, Clone)]
pub struct KillEntry {
    pub killer: String,
    pub victim: String,
    pub weapon: String,
    pub headshot: bool,
    pub time: Instant,
}

impl KillEntry {
    pub fn new(killer: &str, victim: &str, weapon: &str, headshot: bool) -> Self {
        Self {
            killer: killer.to_string(),
            victim: victim.to_string(),
            weapon: weapon.to_string(),
            headshot,
            time: Instant::now(),
        }
    }

    /// Fade alpha: 1.0 → 0.0 over display_duration.
    pub fn alpha(&self, display_duration: Duration) -> f32 {
        let elapsed = self.time.elapsed();
        if elapsed >= display_duration {
            return 0.0;
        }
        let t = 1.0 - elapsed.as_secs_f32() / display_duration.as_secs_f32();
        // Fade out in last 20%
        if t < 0.2 {
            t / 0.2
        } else {
            1.0
        }
    }

    pub fn expired(&self, display_duration: Duration) -> bool {
        self.time.elapsed() >= display_duration
    }
}

/// Kill feed widget — shows recent kills with fade.
pub struct KillFeed {
    pub entries: Vec<KillEntry>,
    pub display_time: Duration,
    pub max_entries: usize,
    /// Screen position (top-right corner style).
    pub pos: [f32; 2],
}

impl Default for KillFeed {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            display_time: Duration::from_secs(5),
            max_entries: 8,
            pos: [1920.0 - 360.0, 80.0],
        }
    }
}

impl KillFeed {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, entry: KillEntry) {
        self.entries.push(entry);
        if self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }
    }

    pub fn add_kill(&mut self, killer: &str, victim: &str, weapon: &str, headshot: bool) {
        self.push(KillEntry::new(killer, victim, weapon, headshot));
    }

    /// Evict expired entries. Call once per frame.
    pub fn tick(&mut self) {
        self.entries.retain(|e| !e.expired(self.display_time));
    }

    pub fn render(&self, ui: &Ui) {
        let w = 340.0_f32;
        let row_h = 22.0_f32;
        let h = row_h * self.entries.len().max(1) as f32 + 8.0;

        overlay_window(ui, "##killfeed", self.pos, [w, h], 0.4, || {
            let draw = ui.get_window_draw_list();
            let screen = ui.cursor_screen_pos();
            draw.add_rect(screen, [screen[0] + w, screen[1] + h], DEEP_TEAL)
                .build();

            for entry in self.entries.iter().rev() {
                let alpha = entry.alpha(self.display_time);
                if alpha <= 0.0 {
                    continue;
                }

                let _alpha_tok = ui.push_style_var(imgui::StyleVar::Alpha(alpha));
                ui.text_colored(TEXT_COLOR, &entry.killer);
                ui.same_line();
                let icon = if entry.headshot { " ☠ " } else { " ✦ " };
                ui.text_colored(BRIGHT_CYAN, icon);
                ui.same_line();
                ui.text_colored(VIVID_ORANGE, &entry.victim);
                ui.same_line();
                ui.text_colored([0.5, 0.5, 0.5, 1.0], &format!(" [{}]", entry.weapon));
            }
        });
    }
}

// ─── Score entry ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct PlayerScore {
    pub id: u32,
    pub name: String,
    pub faction: String,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub score: i32,
    pub ping_ms: u32,
}

impl PlayerScore {
    pub fn kd_ratio(&self) -> f32 {
        if self.deaths == 0 {
            self.kills as f32
        } else {
            self.kills as f32 / self.deaths as f32
        }
    }
}

// ─── Scoreboard ───────────────────────────────────────────────────────────────

/// Full-screen score overlay.
pub struct Scoreboard {
    pub visible: bool,
    pub players: Vec<PlayerScore>,
}

impl Default for Scoreboard {
    fn default() -> Self {
        Self {
            visible: false,
            players: Vec::new(),
        }
    }
}

impl Scoreboard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }
    pub fn show(&mut self) {
        self.visible = true;
    }
    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn upsert_player(&mut self, ps: PlayerScore) {
        if let Some(existing) = self.players.iter_mut().find(|p| p.id == ps.id) {
            *existing = ps;
        } else {
            self.players.push(ps);
        }
    }

    pub fn remove_player(&mut self, id: u32) {
        self.players.retain(|p| p.id != id);
    }

    pub fn render(&mut self, ui: &Ui, display_size: [f32; 2]) {
        if !self.visible {
            return;
        }

        let w = 700.0_f32;
        let h = 500.0_f32;
        let x = (display_size[0] - w) * 0.5;
        let y = (display_size[1] - h) * 0.5;

        let mut sorted = self.players.clone();
        sorted.sort_by(|a, b| b.score.cmp(&a.score));

        let factions = ["Vanguard", "Phantom", "Arcane"];
        let faction_colors: [[f32; 4]; 3] = [
            [0.3, 0.6, 1.0, 1.0], // Vanguard — blue
            [0.8, 0.2, 0.8, 1.0], // Phantom  — purple
            [1.0, 0.5, 0.1, 1.0], // Arcane   — orange
        ];

        ui.window("Scoreboard")
            .position([x, y], imgui::Condition::Always)
            .size([w, h], imgui::Condition::Always)
            .flags(imgui::WindowFlags::NO_MOVE | imgui::WindowFlags::NO_RESIZE)
            .bg_alpha(0.7)
            .build(|| {
                let draw = ui.get_window_draw_list();
                let screen = ui.cursor_screen_pos();
                draw.add_rect(screen, [screen[0] + w, screen[1] + h], DEEP_TEAL)
                    .build();

                ui.text_colored(BRIGHT_CYAN, "SCOREBOARD");
                ui.separator();

                for (fi, &faction_name) in factions.iter().enumerate() {
                    let col = faction_colors[fi];
                    let faction_players: Vec<&PlayerScore> = sorted
                        .iter()
                        .filter(|p| p.faction == faction_name)
                        .collect();

                    if faction_players.is_empty() {
                        continue;
                    }

                    ui.text_colored(col, faction_name);
                    ui.separator();

                    ui.columns(6, "score_cols", true);
                    ui.text("Name");
                    ui.next_column();
                    ui.text("K");
                    ui.next_column();
                    ui.text("D");
                    ui.next_column();
                    ui.text("A");
                    ui.next_column();
                    ui.text("Score");
                    ui.next_column();
                    ui.text("Ping");
                    ui.next_column();
                    ui.separator();

                    for p in &faction_players {
                        ui.text(&p.name);
                        ui.next_column();
                        ui.text(&p.kills.to_string());
                        ui.next_column();
                        ui.text(&p.deaths.to_string());
                        ui.next_column();
                        ui.text(&p.assists.to_string());
                        ui.next_column();
                        ui.text_colored(VIVID_ORANGE, &p.score.to_string());
                        ui.next_column();
                        let ping_col = if p.ping_ms < 60 {
                            [0.2, 1.0, 0.2, 1.0]
                        } else if p.ping_ms < 120 {
                            [1.0, 0.8, 0.0, 1.0]
                        } else {
                            [1.0, 0.2, 0.2, 1.0]
                        };
                        ui.text_colored(ping_col, &format!("{}ms", p.ping_ms));
                        ui.next_column();
                    }

                    ui.columns(1, "reset", false);
                    ui.spacing();
                }
            });
    }
}

// ─── HUD Manager ─────────────────────────────────────────────────────────────

/// Composite HUD: health bar, ammo, crosshair, kill feed, scoreboard.
pub struct Hud {
    pub kill_feed: KillFeed,
    pub scoreboard: Scoreboard,
    pub local_health: f32,
    pub local_armor: f32,
    pub local_armor_max: f32,
    pub local_ammo: u32,
    pub local_ammo_max: u32,
    pub local_grenades: u32,
    pub current_grenade_type: String,
    pub current_scorestreak: String,
    pub current_loadout: String,
    pub chaos_event_name: String,
    pub chaos_timer: f32,
    pub match_timer: f32,
    pub local_name: String,
    pub faction: String,
    pub team_tag: String,
    pub frame_time_ms: f32,
    pub frame_budget_ms: f32,
    pub show_frame_budget: bool,
    pub memory_diagnostics: MemoryDiagnostics,
}

impl Default for Hud {
    fn default() -> Self {
        Self {
            kill_feed: KillFeed::new(),
            scoreboard: Scoreboard::new(),
            local_health: 100.0,
            local_armor: 100.0,
            local_armor_max: 100.0,
            local_ammo: 30,
            local_ammo_max: 30,
            local_grenades: 2,
            current_grenade_type: "Frag".to_string(),
            current_scorestreak: "None".to_string(),
            current_loadout: "Standard Issue".to_string(),
            chaos_event_name: "Quiet".to_string(),
            chaos_timer: 0.0,
            match_timer: 600.0,
            local_name: "Player".to_string(),
            faction: "Vanguard".to_string(),
            team_tag: "[VAN]".to_string(),
            frame_time_ms: 0.0,
            frame_budget_ms: 6.94,
            show_frame_budget: false,
            memory_diagnostics: MemoryDiagnostics::new(),
        }
    }
}

impl Hud {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&mut self) {
        self.kill_feed.tick();
    }

    pub fn render(&mut self, ui: &Ui, display_size: [f32; 2]) {
        self.render_health_bar(ui, display_size);
        self.render_armor_bar(ui, display_size);
        self.render_ammo(ui, display_size);
        self.render_grenades(ui, display_size);
        self.render_tactical(ui, display_size);
        self.render_chaos(ui, display_size);
        self.render_timer(ui, display_size);
        self.render_faction(ui, display_size);
        self.render_crosshair(ui, display_size);
        self.kill_feed.render(ui);
        self.scoreboard.render(ui, display_size);
        if self.show_frame_budget {
            self.render_frame_budget(ui, display_size);
        }
        self.render_memory_diagnostics(ui, display_size);
    }

    fn render_health_bar(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = 20.0_f32;
        let y = display_size[1] - 60.0;

        overlay_window(ui, "##hud_health", [x, y], [200.0, 30.0], 0.6, || {
            let hp_frac = (self.local_health / 100.0).clamp(0.0, 1.0);
            let draw = ui.get_window_draw_list();
            let screen = ui.cursor_screen_pos();
            let w = 200.0;
            let h = 20.0;
            let px = screen[0];
            let py = screen[1] + 5.0;

            draw.add_rect([px, py], [px + w, py + h], DEEP_OXIDE)
                .filled(true)
                .build();
            draw.add_rect([px, py], [px + w * hp_frac, py + h], PATINA_GREEN)
                .filled(true)
                .build();

            ui.set_cursor_screen_pos([px + 5.0, py + 2.0]);
            ui.text(format!("HP: {:.0}", self.local_health));
        });
    }

    fn render_armor_bar(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = 20.0_f32;
        let y = display_size[1] - 90.0;

        overlay_window(ui, "##hud_armor", [x, y], [200.0, 30.0], 0.6, || {
            let arm_frac = (self.local_armor / self.local_armor_max).clamp(0.0, 1.0);
            let draw = ui.get_window_draw_list();
            let screen = ui.cursor_screen_pos();
            let w = 200.0;
            let h = 20.0;
            let px = screen[0];
            let py = screen[1] + 5.0;

            draw.add_rect([px, py], [px + w, py + h], DEEP_OXIDE)
                .filled(true)
                .build();
            draw.add_rect([px, py], [px + w * arm_frac, py + h], BRIGHT_CYAN)
                .filled(true)
                .build();

            ui.set_cursor_screen_pos([px + 5.0, py + 2.0]);
            ui.text(format!(
                "ARMOR: {:.0} / {:.0}",
                self.local_armor, self.local_armor_max
            ));
        });
    }

    fn render_ammo(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = display_size[0] - 130.0;
        let y = display_size[1] - 60.0;
        overlay_window(ui, "##hud_ammo", [x, y], [120.0, 40.0], 0.5, || {
            ui.text_colored(
                [1.0, 0.9, 0.3, 1.0],
                &format!("{} / {}", self.local_ammo, self.local_ammo_max),
            );
        });
    }

    fn render_grenades(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = display_size[0] - 130.0;
        let y = display_size[1] - 90.0;
        overlay_window(ui, "##hud_grenades", [x, y], [120.0, 30.0], 0.5, || {
            ui.text(&format!(
                "{}: {}",
                self.current_grenade_type, self.local_grenades
            ));
        });
    }

    fn render_tactical(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = display_size[0] - 200.0;
        let y = display_size[1] - 120.0;
        overlay_window(ui, "##hud_tactical", [x, y], [180.0, 50.0], 0.4, || {
            ui.text(&format!("LOADOUT: {}", self.current_loadout));
            ui.text_colored(
                [1.0, 0.5, 0.0, 1.0],
                &format!("STREAK: {}", self.current_scorestreak),
            );
        });
    }

    fn render_chaos(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = (display_size[0] - 300.0) * 0.5;
        let y = 40.0;
        overlay_window(ui, "##hud_chaos", [x, y], [300.0, 60.0], 0.6, || {
            ui.text_colored([1.0, 0.0, 0.0, 1.0], "CHAOS EVENT ACTIVE");
            ui.text(&format!("Event: {}", self.chaos_event_name));
            ui.text(&format!("Next Phase in: {:.1}s", self.chaos_timer));
        });
    }

    fn render_timer(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = (display_size[0] - 100.0) * 0.5;
        let y = 20.0;
        overlay_window(ui, "##hud_timer", [x, y], [100.0, 30.0], 0.5, || {
            let mins = (self.match_timer / 60.0) as i32;
            let secs = (self.match_timer % 60.0) as i32;
            ui.text(&format!("{:02}:{:02}", mins, secs));
        });
    }

    fn render_faction(&self, ui: &Ui, _display_size: [f32; 2]) {
        let x = 20.0;
        let y = 20.0;
        overlay_window(ui, "##hud_faction", [x, y], [150.0, 40.0], 0.5, || {
            ui.text_colored(
                [0.3, 0.6, 1.0, 1.0],
                &format!("{} {}", self.team_tag, self.faction),
            );
        });
    }

    fn render_frame_budget(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = display_size[0] - 120.0;
        let y = 20.0;
        let usage = if self.frame_budget_ms > 0.0 {
            self.frame_time_ms / self.frame_budget_ms
        } else {
            0.0
        };
        let (col, label) = if usage <= 0.8 {
            ([0.2, 1.0, 0.2, 1.0], "OK")
        } else if usage <= 1.0 {
            ([1.0, 0.8, 0.0, 1.0], "WARN")
        } else {
            ([1.0, 0.2, 0.2, 1.0], "OVER")
        };
        overlay_window(ui, "##frame_budget", [x, y], [110.0, 50.0], 0.7, || {
            ui.text_colored(
                col,
                &format!("FPS: {:.0}", 1000.0 / self.frame_time_ms.max(0.1)),
            );
            ui.text_colored(
                col,
                &format!("{:.1}/{:.1}ms", self.frame_time_ms, self.frame_budget_ms),
            );
            ui.text_colored(col, &format!("{} {:.0}%", label, usage * 100.0));
        });
    }

    fn render_memory_diagnostics(&self, ui: &Ui, display_size: [f32; 2]) {
        let x = display_size[0] - 220.0;
        let y = 70.0;
        let diag = &self.memory_diagnostics;

        let budget_col = if diag.usage_ratio <= 0.8 {
            [0.2, 1.0, 0.2, 1.0]
        } else if diag.usage_ratio <= 1.0 {
            [1.0, 0.8, 0.0, 1.0]
        } else {
            [1.0, 0.2, 0.2, 1.0]
        };
        overlay_window(ui, "##memory_diagnostics", [x, y], [210.0, 80.0], 0.7, || {
            ui.text_colored(BRIGHT_CYAN, "GPU MEMORY");
            ui.text_colored(
                budget_col,
                &format!("Usage: {:.1}%", diag.usage_ratio * 100.0),
            );
            ui.text(&format!("Allocs: {:.1}/s", diag.current_alloc_rate));
            ui.text(&format!("Evicts: {:.1}/s", diag.current_eviction_rate));
        });
    }


    fn render_crosshair(&self, ui: &Ui, display_size: [f32; 2]) {
        let cx = display_size[0] * 0.5;
        let cy = display_size[1] * 0.5;
        let size = 10.0_f32;

        let draw = ui.get_background_draw_list();
        let col = imgui::ImColor32::from_rgba(255, 255, 255, 200);
        // Horizontal line
        draw.add_line([cx - size, cy], [cx + size, cy], col).build();
        // Vertical line
        draw.add_line([cx, cy - size], [cx, cy + size], col).build();
        // Centre dot
        draw.add_circle([cx, cy], 2.0, col).build();
    }
}

// ─── Death Screen ───────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct DeathScreen {
    pub killer_name: String,
    pub killer_weapon: String,
    pub killer_faction: String,
    pub show: bool,
    pub start_time: Option<Instant>,
    pub duration_secs: f32,
    pub alpha: f32,
}

impl Default for DeathScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl DeathScreen {
    pub fn new() -> Self {
        Self {
            killer_name: String::new(),
            killer_weapon: String::new(),
            killer_faction: String::new(),
            show: false,
            start_time: None,
            duration_secs: 3.0,
            alpha: 0.0,
        }
    }

    pub fn show(&mut self, killer: &str, weapon: &str, faction: &str) {
        self.killer_name = killer.to_string();
        self.killer_weapon = weapon.to_string();
        self.killer_faction = faction.to_string();
        self.show = true;
        self.start_time = Some(Instant::now());
    }

    pub fn hide(&mut self) {
        self.show = false;
        self.start_time = None;
    }

    pub fn should_show(&self) -> bool {
        self.show
            && self
                .start_time
                .map_or(false, |t| t.elapsed().as_secs_f32() < self.duration_secs)
    }

    pub fn render(&mut self, ui: &Ui) {
        if !self.should_show() {
            return;
        }

        let dt = ui.io().delta_time;
        self.alpha = (self.alpha + 2.0 * dt).min(1.0);

        overlay_window(
            ui,
            "##death_screen",
            [1920.0 / 2.0 - 200.0, 1080.0 / 2.0 - 50.0],
            [400.0, 100.0],
            0.0,
            || {
                ui.text_colored([1.0, 0.0, 0.0, self.alpha], "YOU DIED");
                ui.separator();
                ui.text_colored(
                    [1.0, 1.0, 1.0, self.alpha],
                    format!("Killed by: {}", self.killer_name),
                );
                ui.text_colored(
                    [1.0, 1.0, 1.0, self.alpha],
                    format!("Weapon: {}", self.killer_weapon),
                );
                ui.text_colored(
                    [1.0, 1.0, 1.0, self.alpha],
                    format!("Faction: {}", self.killer_faction),
                );
            });
    }
}

// ─── Damage Numbers Overlay ───────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct DamageNumber {
    pub value: f32,
    pub position: [f32; 3],
    pub is_crit: bool,
    pub is_headshot: bool,
    pub time: Instant,
}

impl DamageNumber {
    pub fn new(position: [f32; 3], value: f32, is_headshot: bool) -> Self {
        Self {
            value,
            position,
            is_crit: value > 100.0,
            is_headshot,
            time: Instant::now(),
        }
    }

    pub fn alpha(&self) -> f32 {
        let elapsed = self.time.elapsed();
        if elapsed.as_secs_f32() > 1.5 {
            0.0
        } else {
            1.0 - (elapsed.as_secs_f32() / 1.5)
        }
    }

    pub fn y_offset(&self) -> f32 {
        self.time.elapsed().as_secs_f32() * 30.0
    }
}

pub struct DamageNumbersOverlay {
    pub numbers: Vec<DamageNumber>,
}

impl Default for DamageNumbersOverlay {
    fn default() -> Self {
        Self::new()
    }
}

impl DamageNumbersOverlay {
    pub fn new() -> Self {
        Self {
            numbers: Vec::new(),
        }
    }

    pub fn add_damage(&mut self, position: [f32; 3], value: f32, headshot: bool) {
        self.numbers
            .push(DamageNumber::new(position, value, headshot));
    }

    pub fn tick(&mut self) {
        self.numbers.retain(|d| d.alpha() > 0.0);
        if self.numbers.len() > 20 {
            self.numbers.remove(0);
        }
    }
}

// Rust guideline compliant 2026-02-21
