// Rust guideline compliant 2026-02-21

//! Combat audio feedback — hit-confirm, kill, and headshot sound cues.
//!
//! This module maps gameplay events to the canonical source IDs expected by
//! [`crate::engine::AudioEngine`].  It does **not** own raw audio bytes;
//! callers supply those at registration time via the engine's
//! [`AudioEngine::register_source`] API.
//!
//! # Source ID contracts
//! The following IDs must be registered before any feedback plays:
//!
//! | ID                       | Event                         |
//! |--------------------------|-------------------------------|
//! | `"combat.hit"`           | Bullet connects, no kill       |
//! | `"combat.hit_headshot"`  | Headshot, no kill              |
//! | `"combat.kill"`          | Kill confirmed                 |
//! | `"combat.kill_headshot"` | Kill confirmed via headshot    |
//! | `"combat.multikill"`     | 2+ kills in the streak window  |
//!
//! # Example
//! ```rust
//! use cuii3d_audio::combat_feedback::{CombatAudioFeedback, CombatEvent};
//! use cuii3d_audio::engine::AudioEngine;
//! use cuii3d_audio::source::AudioSource;
//!
//! # fn run() -> Result<(), cuii3d_audio::engine::AudioError> {
//! let mut engine = AudioEngine::new()?;
//! let mut feedback = CombatAudioFeedback::new();
//!
//! // Register source metadata (bytes must be supplied at play time)
//! feedback.register_sources(&mut engine);
//!
//! // In your game loop — bytes come from the asset system:
//! // feedback.on_event(&mut engine, CombatEvent::Kill { headshot: true }, &KILL_HS_BYTES);
//! # Ok(())
//! # }
//! ```

use crate::engine::{AudioEngine, AudioError, SoundId};
use crate::source::AudioSource;
use std::time::{Duration, Instant};

// ── Constants ────────────────────────────────────────────────────────────────

/// Source ID played on a non-lethal hit.
pub const SRC_HIT: &str = "combat.hit";

/// Source ID played on a non-lethal headshot.
pub const SRC_HIT_HEADSHOT: &str = "combat.hit_headshot";

/// Source ID played when a kill is confirmed.
pub const SRC_KILL: &str = "combat.kill";

/// Source ID played when a headshot kill is confirmed.
pub const SRC_KILL_HEADSHOT: &str = "combat.kill_headshot";

/// Source ID played when a multikill streak fires.
pub const SRC_MULTIKILL: &str = "combat.multikill";

/// Window in which consecutive kills count as a multikill.
///
/// Set to 3 s — tight enough to require active engagement, wide enough
/// to register rapid eliminations across a group.
const MULTIKILL_WINDOW: Duration = Duration::from_millis(3_000);

/// Minimum kills within the window before `SRC_MULTIKILL` fires.
///
/// Two kills within the window already warrant extra audio feedback.
const MULTIKILL_THRESHOLD: usize = 2;

// ── CombatEvent ───────────────────────────────────────────────────────────────

/// A discrete combat feedback trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatEvent {
    /// A bullet or ability connected but did not kill.
    Hit {
        /// True if the hit was to the head.
        headshot: bool,
    },
    /// The local player scored an elimination.
    Kill {
        /// True if the kill was a headshot.
        headshot: bool,
    },
}

// ── CombatAudioFeedback ───────────────────────────────────────────────────────

/// Stateful handler that translates [`CombatEvent`]s into audio engine calls.
///
/// Tracks recent kills to detect multikill streaks.
#[derive(Debug)]
pub struct CombatAudioFeedback {
    /// Timestamps of recent kills within the multikill window.
    recent_kills: Vec<Instant>,
    /// Volume for hit-confirm sounds (separate from kill sounds).
    ///
    /// Hit-confirm is quieter to avoid masking environmental audio.
    hit_volume: f32,
    /// Volume for kill-confirm sounds.
    kill_volume: f32,
    /// Handle to the last played hit sound — used to avoid stacking identical cues.
    last_hit: Option<SoundId>,
}

impl CombatAudioFeedback {
    /// Create a new feedback handler with sensible default volumes.
    pub fn new() -> Self {
        Self {
            recent_kills: Vec::new(),
            // Hit-confirm: 60% volume — noticeable but not intrusive.
            hit_volume: 0.60,
            // Kill-confirm: 85% volume — clearly audible above combat noise.
            kill_volume: 0.85,
            last_hit: None,
        }
    }

    /// Register all combat source definitions with the engine.
    ///
    /// This must be called once after the engine is created.  The source IDs
    /// are registered with spatial data suitable for UI / 2D feedback (position
    /// at origin, large radius so attenuation never silences them).
    pub fn register_sources(&self, engine: &mut AudioEngine) {
        // UI-layer sounds: played at player position with no meaningful
        // spatial falloff — they should always be at full volume.
        let ui_radius = 10_000.0_f32; // effectively infinite range

        for (id, vol) in [
            (SRC_HIT, self.hit_volume),
            (SRC_HIT_HEADSHOT, self.hit_volume * 1.1),
            (SRC_KILL, self.kill_volume),
            (SRC_KILL_HEADSHOT, self.kill_volume * 1.05),
            (SRC_MULTIKILL, self.kill_volume),
        ] {
            engine.register_source(
                AudioSource::new(id)
                    .with_volume(vol.clamp(0.0, 1.0))
                    .with_radius(ui_radius),
            );
        }
    }

    /// Process a combat event, playing the appropriate sound.
    ///
    /// `audio_data` must be the raw bytes for the correct sound asset —
    /// the asset system is responsible for mapping source IDs to files.
    ///
    /// # Errors
    /// Propagates any [`AudioError`] from the engine (decode, device, etc.).
    pub fn on_event(
        &mut self,
        engine: &mut AudioEngine,
        event: CombatEvent,
        audio_data: &[u8],
    ) -> Result<SoundId, AudioError> {
        match event {
            CombatEvent::Hit { headshot } => {
                let src_id = if headshot { SRC_HIT_HEADSHOT } else { SRC_HIT };
                // Stop the previous hit cue so rapid hits don't pile up.
                if let Some(prev) = self.last_hit.take() {
                    engine.stop(prev);
                }
                let id = engine.play(src_id, audio_data)?;
                self.last_hit = Some(id);
                Ok(id)
            }
            CombatEvent::Kill { headshot } => {
                self.record_kill();
                let src_id = if self.is_multikill() {
                    SRC_MULTIKILL
                } else if headshot {
                    SRC_KILL_HEADSHOT
                } else {
                    SRC_KILL
                };
                engine.play(src_id, audio_data)
            }
        }
    }

    /// Adjust hit-confirm volume at runtime (e.g., from settings panel).
    ///
    /// `volume` is clamped to `[0.0, 1.0]`.
    pub fn set_hit_volume(&mut self, volume: f32) {
        self.hit_volume = volume.clamp(0.0, 1.0);
    }

    /// Adjust kill-confirm volume at runtime.
    ///
    /// `volume` is clamped to `[0.0, 1.0]`.
    pub fn set_kill_volume(&mut self, volume: f32) {
        self.kill_volume = volume.clamp(0.0, 1.0);
    }

    // ── Private ───────────────────────────────────────────────────────────────

    /// Record the current kill timestamp and evict stale entries.
    fn record_kill(&mut self) {
        let now = Instant::now();
        // Evict kills older than the multikill window.
        self.recent_kills.retain(|&t| now.duration_since(t) < MULTIKILL_WINDOW);
        self.recent_kills.push(now);
    }

    /// Returns true if a multikill is currently active.
    fn is_multikill(&self) -> bool {
        self.recent_kills.len() >= MULTIKILL_THRESHOLD
    }
}

impl Default for CombatAudioFeedback {
    fn default() -> Self {
        Self::new()
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn source_ids_are_stable() {
        assert_eq!(SRC_HIT, "combat.hit");
        assert_eq!(SRC_KILL_HEADSHOT, "combat.kill_headshot");
        assert_eq!(SRC_MULTIKILL, "combat.multikill");
    }

    #[test]
    fn multikill_detected_within_window() {
        let mut fb = CombatAudioFeedback::new();
        fb.record_kill();
        fb.record_kill();
        assert!(fb.is_multikill(), "two kills within window must be multikill");
    }

    #[test]
    fn multikill_not_detected_for_single_kill() {
        let mut fb = CombatAudioFeedback::new();
        fb.record_kill();
        assert!(!fb.is_multikill());
    }

    #[test]
    fn stale_kills_evicted() {
        let mut fb = CombatAudioFeedback {
            recent_kills: vec![
                Instant::now()
                    .checked_sub(MULTIKILL_WINDOW + Duration::from_millis(100))
                    .unwrap_or_else(Instant::now),
            ],
            hit_volume: 0.6,
            kill_volume: 0.85,
            last_hit: None,
        };
        fb.record_kill(); // triggers eviction of the old entry
        assert_eq!(fb.recent_kills.len(), 1, "stale entry must be evicted");
        assert!(!fb.is_multikill());
    }

    #[test]
    fn volume_setters_clamp() {
        let mut fb = CombatAudioFeedback::new();
        fb.set_hit_volume(5.0);
        assert!((fb.hit_volume - 1.0).abs() < f32::EPSILON);
        fb.set_kill_volume(-1.0);
        assert!(fb.kill_volume.abs() < f32::EPSILON);
    }

    #[test]
    fn default_and_new_equivalent_volumes() {
        let a = CombatAudioFeedback::new();
        let b = CombatAudioFeedback::default();
        assert!((a.hit_volume - b.hit_volume).abs() < f32::EPSILON);
        assert!((a.kill_volume - b.kill_volume).abs() < f32::EPSILON);
    }
}
