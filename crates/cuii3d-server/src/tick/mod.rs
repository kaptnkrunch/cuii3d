use std::time::{Duration, Instant};

#[cfg(test)]
mod variable_tick;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickRateTier {
    Low,
    Standard,
    High,
    Extreme,
}

impl TickRateTier {
    pub fn for_player_count(count: usize) -> Self {
        match count {
            0..=8 => TickRateTier::Extreme,
            9..=64 => TickRateTier::Standard,
            _ => TickRateTier::Low,
        }
    }

    pub fn hz(&self) -> u32 {
        match self {
            TickRateTier::Low => 30,
            TickRateTier::Standard => 60,
            TickRateTier::High => 120,
            TickRateTier::Extreme => 240,
        }
    }

    pub fn dt(&self) -> std::time::Duration {
        cuii3d_gateway::common::calculate_dt_duration(self.hz())
    }

    pub fn ticks_per_second(&self) -> u32 {
        self.hz()
    }

    pub fn target_delta(&self) -> Duration {
        cuii3d_gateway::common::calculate_dt_duration(self.ticks_per_second())
    }
}

impl Default for TickRateTier {
    fn default() -> Self {
        TickRateTier::Standard
    }
}

/// Fixed timestep accumulator with dynamic rate adjustment.
///
/// Uses the classic accumulator pattern: elapsed time accumulates, and when it
/// exceeds the target tick interval, one or more ticks are processed. This keeps
/// the simulation deterministic even when the frame rate varies.
///
/// When the server falls behind (e.g., heavy load or many players), the catch-up
/// logic processes multiple ticks in a row to bring the simulation back on track.
/// A max catch-up cap prevents the spiral-of-death.
pub struct TickLoop {
    tier: TickRateTier,
    last_tick: Instant,
    target_delta: Duration,
    tick_count: u64,
    /// Accumulated time not yet consumed by ticks.
    accumulated: Duration,
    /// Maximum number of catch-up ticks per frame to prevent spiral-of-death.
    max_catch_up: u32,
}

impl TickLoop {
    pub fn with_tier(tier: TickRateTier) -> Self {
        Self {
            tier,
            last_tick: Instant::now(),
            target_delta: tier.target_delta(),
            tick_count: 0,
            accumulated: Duration::ZERO,
            max_catch_up: 8,
        }
    }

    pub fn new() -> Self {
        Self::with_tier(TickRateTier::default())
    }

    /// Set the maximum number of catch-up ticks per frame.
    /// Default is 8. Set to 0 for no catch-up (fixed single tick).
    pub fn set_max_catch_up(&mut self, max: u32) {
        self.max_catch_up = max;
    }

    /// Process accumulated time and return the number of ticks to execute.
    ///
    /// Call this each frame with the elapsed time since the last call.
    /// Returns the number of ticks that should be processed (capped by max_catch_up).
    /// The caller should call `tick()` this many times.
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        self.accumulated += elapsed;

        let mut ticks = 0u32;
        while self.accumulated >= self.target_delta {
            if self.max_catch_up > 0 && ticks >= self.max_catch_up {
                // Spiral-of-death prevention: clamp accumulated time
                self.accumulated -= self.target_delta * (ticks as u32);
                break;
            }
            self.accumulated -= self.target_delta;
            ticks += 1;
        }

        ticks
    }

    /// Record a tick has been processed.
    pub fn tick(&mut self) {
        self.tick_count += 1;
        self.last_tick = Instant::now();
    }

    /// Check if enough time has elapsed for at least one tick.
    /// Legacy API — prefer `advance()` for accumulator-based catch-up.
    pub fn should_tick(&self) -> bool {
        self.last_tick.elapsed() >= self.target_delta
    }

    /// Legacy convenience method: tick if ready, returns whether a tick occurred.
    pub fn tick_if_ready(&mut self) -> bool {
        if self.should_tick() {
            self.tick();
            true
        } else {
            false
        }
    }

    /// Adjust tick rate tier based on current player count.
    ///
    /// Fewer players → higher tick rate (more responsive).
    /// More players → lower tick rate (better performance).
    pub fn adjust_for_players(&mut self, count: usize) {
        let new_tier = TickRateTier::for_player_count(count);
        if new_tier != self.tier {
            self.set_tier(new_tier);
        }
    }

    /// Adjust tick rate based on connection latency.
    ///
    /// High latency → reduce tick rate to prevent desync.
    /// Low latency → normal tick rate.
    pub fn adjust_for_latency(&mut self, avg_latency_ms: u32, jitter_ms: u32) {
        let latency_budget = avg_latency_ms.saturating_add(jitter_ms);
        let new_tier = if latency_budget < 50 {
            self.tier
        } else if latency_budget < 100 {
            match self.tier {
                TickRateTier::Extreme => TickRateTier::High,
                TickRateTier::High => TickRateTier::Standard,
                _ => self.tier,
            }
        } else if latency_budget < 200 {
            match self.tier {
                TickRateTier::Extreme => TickRateTier::Standard,
                TickRateTier::High => TickRateTier::Standard,
                TickRateTier::Standard => TickRateTier::Low,
                _ => self.tier,
            }
        } else {
            TickRateTier::Low
        };
        if new_tier != self.tier {
            self.set_tier(new_tier);
        }
    }

    pub fn set_tier(&mut self, tier: TickRateTier) {
        self.tier = tier;
        self.target_delta = tier.target_delta();
    }

    pub fn tier(&self) -> TickRateTier {
        self.tier
    }

    /// Alias for tier() — used by variable_tick tests.
    pub fn tick_rate(&self) -> TickRateTier {
        self.tier
    }

    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    pub fn target_delta(&self) -> Duration {
        self.target_delta
    }

    /// Get the current accumulated time (for diagnostics).
    pub fn accumulated(&self) -> Duration {
        self.accumulated
    }

    /// Get the time of the last tick.
    pub fn last_tick_time(&self) -> Instant {
        self.last_tick
    }
}

impl Default for TickLoop {
    fn default() -> Self {
        Self::new()
    }
}
