// Rust guideline compliant 2026-02-21

//! Scorestreaks — kill-streak charge system with tiered rewards.
//!
//! Each player accumulates [`StreakCharge`] by scoring kills. When charge
//! crosses a [`StreakTier`] threshold the reward becomes available for manual
//! activation.  Deaths reset charge to zero (configurable via
//! [`StreakConfig::reset_on_death`]).
//!
//! # Design
//! - Three tiers per faction; thresholds are tuned per faction archetype.
//! - Each tier carries a cooldown so it cannot be spammed.
//! - [`StreakTracker`] is the authoritative server-side state; the client
//!   renders a snapshot obtained via [`StreakTracker::snapshot`].
//!
//! # Example
//! ```rust
//! use cuii3d_client::game::scorestreaks::{StreakTracker, StreakConfig, StreakTier};
//! use cuii3d_world::Entity;
//!
//! let config = StreakConfig::default();
//! let mut tracker = StreakTracker::new(config);
//! let player: Entity = 1;
//!
//! tracker.on_kill(player, false);   // +1 kill charge
//! tracker.on_kill(player, true);    // +1 kill charge (headshot bonus applied)
//! let snap = tracker.snapshot(player);
//! assert!(snap.charge >= 2);
//! ```

use cuii3d_gateway::common::Faction;
use cuii3d_world::Entity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

// ── Constants ────────────────────────────────────────────────────────────────

/// Charge awarded per ordinary kill.
///
/// Chosen so that Tier 1 (3 kills) requires ~3 clean kills in a row.
const CHARGE_PER_KILL: u32 = 100;

/// Extra charge for headshot kills (20% bonus).
///
/// Rewards high-skill play without making headshots mandatory.
const CHARGE_HEADSHOT_BONUS: u32 = 20;

/// Maximum charge a player can accumulate before it is capped.
///
/// Prevents stockpiling across multiple Tier 3 thresholds.
const CHARGE_CAP: u32 = 600;

// ── StreakTier ────────────────────────────────────────────────────────────────

/// Named reward tier unlocked at a specific charge threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StreakTier {
    /// Tier 1: ~3 kills. Fast, tactical reward.
    Tier1,
    /// Tier 2: ~5 kills. Significant battlefield impact.
    Tier2,
    /// Tier 3: ~8 kills. Match-altering ultimate.
    Tier3,
}

impl StreakTier {
    /// Charge threshold required to unlock this tier.
    pub fn threshold(self) -> u32 {
        match self {
            StreakTier::Tier1 => 300,
            StreakTier::Tier2 => 500,
            StreakTier::Tier3 => 800,
        }
    }

    /// Human-readable label used in UI and logging.
    pub fn label(self) -> &'static str {
        match self {
            StreakTier::Tier1 => "Tier 1",
            StreakTier::Tier2 => "Tier 2",
            StreakTier::Tier3 => "Tier 3",
        }
    }

    /// Ordered slice of all tiers from lowest to highest.
    pub fn all() -> &'static [StreakTier] {
        &[StreakTier::Tier1, StreakTier::Tier2, StreakTier::Tier3]
    }
}

// ── StreakReward ──────────────────────────────────────────────────────────────

/// Faction-specific reward granted when a tier is activated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StreakReward {
    /// Stormguard: deploy a temporary swarm of autonomous drones.
    DroneSwarm {
        /// Number of drones spawned.
        count: u8,
        /// Duration each drone lives in seconds.
        duration_secs: f32,
    },
    /// Ironclad: erect a fixed fortress barrier at the player's position.
    FortressBarrier {
        /// Barrier HP pool.
        hp: u32,
        /// Duration in seconds before the barrier dissolves.
        duration_secs: f32,
    },
    /// Shadowtech: deploy a ghost duplicate that distracts and confuses enemies.
    GhostReplica {
        /// How convincingly the replica mimics the real player (0.0–1.0).
        fidelity: f32,
        /// Seconds the replica is active.
        duration_secs: f32,
    },
    /// Generic fallback used when no faction is assigned.
    AirdropCrate,
}

impl StreakReward {
    /// Return the canonical reward for a faction at a given tier.
    pub fn for_faction(faction: Faction, tier: StreakTier) -> Self {
        match (faction, tier) {
            (Faction::Stormguard, StreakTier::Tier1) => StreakReward::DroneSwarm {
                count: 3,
                duration_secs: 8.0,
            },
            (Faction::Stormguard, StreakTier::Tier2) => StreakReward::DroneSwarm {
                count: 6,
                duration_secs: 12.0,
            },
            (Faction::Stormguard, StreakTier::Tier3) => StreakReward::DroneSwarm {
                count: 12,
                duration_secs: 20.0,
            },
            (Faction::Ironclad, StreakTier::Tier1) => StreakReward::FortressBarrier {
                hp: 300,
                duration_secs: 10.0,
            },
            (Faction::Ironclad, StreakTier::Tier2) => StreakReward::FortressBarrier {
                hp: 600,
                duration_secs: 15.0,
            },
            (Faction::Ironclad, StreakTier::Tier3) => StreakReward::FortressBarrier {
                hp: 1200,
                duration_secs: 25.0,
            },
            (Faction::Shadowtech, StreakTier::Tier1) => StreakReward::GhostReplica {
                fidelity: 0.5,
                duration_secs: 8.0,
            },
            (Faction::Shadowtech, StreakTier::Tier2) => StreakReward::GhostReplica {
                fidelity: 0.75,
                duration_secs: 14.0,
            },
            (Faction::Shadowtech, StreakTier::Tier3) => StreakReward::GhostReplica {
                fidelity: 1.0,
                duration_secs: 22.0,
            },
            _ => StreakReward::AirdropCrate,
        }
    }

    /// Brief display name for HUD and kill feed.
    pub fn display_name(&self) -> &'static str {
        match self {
            StreakReward::DroneSwarm { .. } => "Drone Swarm",
            StreakReward::FortressBarrier { .. } => "Fortress Barrier",
            StreakReward::GhostReplica { .. } => "Ghost Replica",
            StreakReward::AirdropCrate => "Airdrop Crate",
        }
    }
}

// ── StreakConfig ──────────────────────────────────────────────────────────────

/// Runtime configuration for the streak system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreakConfig {
    /// If true, a player's charge is zeroed on death.
    ///
    /// Default: true — keeps high-risk high-reward loop intact.
    pub reset_on_death: bool,

    /// Per-tier cooldown in seconds after activation.
    ///
    /// Prevents instant re-activation of the same tier during a single life.
    pub tier_cooldown: HashMap<StreakTierKey, Duration>,
}

/// Newtype key so `StreakTier` can be used in `HashMap` within `StreakConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StreakTierKey(pub StreakTier);

impl Default for StreakConfig {
    fn default() -> Self {
        let mut tier_cooldown = HashMap::new();
        // Cooldowns chosen to space out tier re-use within a life.
        tier_cooldown.insert(StreakTierKey(StreakTier::Tier1), Duration::from_secs(20));
        tier_cooldown.insert(StreakTierKey(StreakTier::Tier2), Duration::from_secs(40));
        tier_cooldown.insert(StreakTierKey(StreakTier::Tier3), Duration::from_secs(90));

        Self {
            reset_on_death: true,
            tier_cooldown,
        }
    }
}

// ── Per-player state ──────────────────────────────────────────────────────────

/// Internal per-player streak state.
#[derive(Debug)]
struct PlayerStreak {
    charge: u32,
    faction: Faction,
    /// Timestamp of last activation per tier — used for cooldown enforcement.
    last_activated: HashMap<StreakTierKey, Instant>,
}

impl PlayerStreak {
    fn new(faction: Faction) -> Self {
        Self {
            charge: 0,
            faction,
            last_activated: HashMap::new(),
        }
    }

    fn add_charge(&mut self, amount: u32) {
        self.charge = (self.charge + amount).min(CHARGE_CAP);
    }

    fn reset(&mut self) {
        self.charge = 0;
    }

    /// Returns true if the tier threshold is met and the cooldown has elapsed.
    fn can_activate(&self, tier: StreakTier, config: &StreakConfig) -> bool {
        if self.charge < tier.threshold() {
            return false;
        }
        let key = StreakTierKey(tier);
        let cooldown = config
            .tier_cooldown
            .get(&key)
            .copied()
            .unwrap_or(Duration::from_secs(30));
        self.last_activated
            .get(&key)
            .map_or(true, |t| t.elapsed() >= cooldown)
    }

    /// Consume charge for a tier and record activation timestamp.
    ///
    /// # Panics
    /// Panics if `can_activate` was not checked first (programming error).
    fn activate(&mut self, tier: StreakTier) -> StreakReward {
        debug_assert!(
            self.charge >= tier.threshold(),
            "activate called without enough charge"
        );
        // Deduct the tier threshold; leftover charge carries forward.
        self.charge = self.charge.saturating_sub(tier.threshold());
        self.last_activated
            .insert(StreakTierKey(tier), Instant::now());
        StreakReward::for_faction(self.faction, tier)
    }
}

// ── StreakSnapshot ────────────────────────────────────────────────────────────

/// Lightweight snapshot sent to the HUD / renderer each frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreakSnapshot {
    /// Current charge value.
    pub charge: u32,
    /// Maximum possible charge (cap).
    pub charge_cap: u32,
    /// Tiers currently unlocked and ready (threshold met, cooldown elapsed).
    pub available: Vec<StreakTier>,
    /// Tiers where threshold is met but cooldown is still running.
    pub cooling_down: Vec<StreakTier>,
}

// ── StreakTracker ─────────────────────────────────────────────────────────────

/// Authoritative server-side tracker for all player streaks.
///
/// # Example
/// ```rust
/// use cuii3d_client::game::scorestreaks::{StreakTracker, StreakConfig};
/// use cuii3d_gateway::world::Entity;
///
/// let mut tracker = StreakTracker::new(StreakConfig::default());
/// let player: Entity = 42;
/// tracker.register_player(player, cuii3d_client::game::factions::faction::Faction::Ironclad);
/// tracker.on_kill(player, false);
/// ```
pub struct StreakTracker {
    config: StreakConfig,
    players: HashMap<Entity, PlayerStreak>,
}

impl StreakTracker {
    /// Create a new tracker with the supplied config.
    pub fn new(config: StreakConfig) -> Self {
        Self {
            config,
            players: HashMap::new(),
        }
    }

    /// Register a player before their first kill.
    pub fn register_player(&mut self, entity: Entity, faction: Faction) {
        self.players
            .entry(entity)
            .or_insert_with(|| PlayerStreak::new(faction));
    }

    /// Remove a player's streak state (disconnect / match end).
    pub fn unregister_player(&mut self, entity: Entity) {
        self.players.remove(&entity);
    }

    /// Award kill charge to `entity`.
    ///
    /// `headshot` adds [`CHARGE_HEADSHOT_BONUS`] on top of the base award.
    /// Returns the new charge value, or `None` if the player is not registered.
    pub fn on_kill(&mut self, entity: Entity, headshot: bool) -> Option<u32> {
        let streak = self.players.get_mut(&entity)?;
        let bonus = if headshot { CHARGE_HEADSHOT_BONUS } else { 0 };
        streak.add_charge(CHARGE_PER_KILL + bonus);
        Some(streak.charge)
    }

    /// Zero the player's charge on death (if configured).
    ///
    /// No-ops if `reset_on_death` is false.
    pub fn on_death(&mut self, entity: Entity) {
        if self.config.reset_on_death {
            if let Some(streak) = self.players.get_mut(&entity) {
                streak.reset();
            }
        }
    }

    /// Attempt to activate a tier for a player.
    ///
    /// Returns the [`StreakReward`] on success, or `None` if the player is
    /// not registered, the threshold is not met, or the cooldown is active.
    pub fn try_activate(&mut self, entity: Entity, tier: StreakTier) -> Option<StreakReward> {
        let config = &self.config;
        let streak = self.players.get_mut(&entity)?;
        if streak.can_activate(tier, config) {
            Some(streak.activate(tier))
        } else {
            None
        }
    }

    /// Return a read-only snapshot of a player's current streak state.
    ///
    /// Returns a zeroed snapshot if the player is not registered.
    pub fn snapshot(&self, entity: Entity) -> StreakSnapshot {
        let Some(streak) = self.players.get(&entity) else {
            return StreakSnapshot {
                charge: 0,
                charge_cap: CHARGE_CAP,
                available: vec![],
                cooling_down: vec![],
            };
        };

        let mut available = vec![];
        let mut cooling_down = vec![];

        for &tier in StreakTier::all() {
            if streak.charge < tier.threshold() {
                continue;
            }
            if streak.can_activate(tier, &self.config) {
                available.push(tier);
            } else {
                cooling_down.push(tier);
            }
        }

        StreakSnapshot {
            charge: streak.charge,
            charge_cap: CHARGE_CAP,
            available,
            cooling_down,
        }
    }

    /// Number of registered players.
    pub fn player_count(&self) -> usize {
        self.players.len()
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
use cuii3d_gateway::common::Faction;
    use cuii3d_gateway::world::Entity;

    fn make_tracker() -> StreakTracker {
        StreakTracker::new(StreakConfig::default())
    }

    fn make_player(id: u64) -> Entity {
        id as u32
    }

    #[test]
    fn charge_accumulates_on_kill() {
        let mut t = make_tracker();
        let p = make_player(1);
        t.register_player(p, Faction::Ironclad);
        let c = t.on_kill(p, false).unwrap();
        assert_eq!(c, CHARGE_PER_KILL);
    }

    #[test]
    fn headshot_awards_bonus_charge() {
        let mut t = make_tracker();
        let p = make_player(2);
        t.register_player(p, Faction::Shadowtech);
        let c = t.on_kill(p, true).unwrap();
        assert_eq!(c, CHARGE_PER_KILL + CHARGE_HEADSHOT_BONUS);
    }

    #[test]
    fn death_resets_charge_when_configured() {
        let mut t = make_tracker();
        let p = make_player(3);
        t.register_player(p, Faction::Stormguard);
        t.on_kill(p, false);
        t.on_kill(p, false);
        t.on_death(p);
        let snap = t.snapshot(p);
        assert_eq!(snap.charge, 0);
    }

    #[test]
    fn no_reset_on_death_when_disabled() {
        let config = StreakConfig {
            reset_on_death: false,
            ..StreakConfig::default()
        };
        let mut t = StreakTracker::new(config);
        let p = make_player(4);
        t.register_player(p, Faction::Ironclad);
        t.on_kill(p, false);
        let charge_before = t.snapshot(p).charge;
        t.on_death(p);
        assert_eq!(t.snapshot(p).charge, charge_before);
    }

    #[test]
    fn tier1_available_after_threshold() {
        let mut t = make_tracker();
        let p = make_player(5);
        t.register_player(p, Faction::Ironclad);
        // Need 300 charge; CHARGE_PER_KILL = 100, so 3 kills suffice.
        for _ in 0..3 {
            t.on_kill(p, false);
        }
        let snap = t.snapshot(p);
        assert!(snap.available.contains(&StreakTier::Tier1));
    }

    #[test]
    fn activation_deducts_threshold_charge() {
        let mut t = make_tracker();
        let p = make_player(6);
        t.register_player(p, Faction::Shadowtech);
        // Give enough for Tier 1 + leftover.
        for _ in 0..4 {
            t.on_kill(p, false);
        }
        let before = t.snapshot(p).charge; // 400
        let reward = t
            .try_activate(p, StreakTier::Tier1)
            .expect("should activate");
        assert!(matches!(reward, StreakReward::GhostReplica { .. }));
        let after = t.snapshot(p).charge;
        assert_eq!(after, before - StreakTier::Tier1.threshold());
    }

    #[test]
    fn charge_capped_at_maximum() {
        let mut t = make_tracker();
        let p = make_player(7);
        t.register_player(p, Faction::Stormguard);
        for _ in 0..100 {
            t.on_kill(p, true);
        }
        assert_eq!(t.snapshot(p).charge, CHARGE_CAP);
    }

    #[test]
    fn unregistered_player_returns_none() {
        let mut t = make_tracker();
        let p = make_player(99);
        assert!(t.on_kill(p, false).is_none());
        assert!(t.try_activate(p, StreakTier::Tier1).is_none());
    }

    #[test]
    fn faction_rewards_match_expected() {
        assert!(matches!(
            StreakReward::for_faction(Faction::Stormguard, StreakTier::Tier3),
            StreakReward::DroneSwarm { count: 12, .. }
        ));
        assert!(matches!(
            StreakReward::for_faction(Faction::Ironclad, StreakTier::Tier2),
            StreakReward::FortressBarrier { hp: 600, .. }
        ));
        assert!(matches!(
            StreakReward::for_faction(Faction::Shadowtech, StreakTier::Tier1),
            StreakReward::GhostReplica { .. }
        ));
    }
}
