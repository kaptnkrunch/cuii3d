//! Variable tick rate tests — accumulator-based catch-up logic.
//!
//! The TickLoop uses a fixed timestep accumulator: elapsed time accumulates,
//! and when it exceeds the target tick interval, one or more ticks are processed.
//! This keeps the simulation deterministic even when the frame rate varies.
//!
//! When the server falls behind (heavy load or many players), the catch-up logic
//! processes multiple ticks in a row to bring the simulation back on track.
//! A max catch-up cap prevents the spiral-of-death.

#[cfg(test)]
mod tests {
    use crate::tick::{TickLoop, TickRateTier};
    use std::time::{Duration, Instant};

    #[test]
    fn test_tick_rate_tier_selection() {
        assert_eq!(TickRateTier::for_player_count(1), TickRateTier::Extreme);
        assert_eq!(TickRateTier::for_player_count(8), TickRateTier::Extreme);
        assert_eq!(TickRateTier::for_player_count(9), TickRateTier::Standard);
        assert_eq!(TickRateTier::for_player_count(64), TickRateTier::Standard);
        assert_eq!(TickRateTier::for_player_count(65), TickRateTier::Low);
        assert_eq!(TickRateTier::for_player_count(256), TickRateTier::Low);
    }

    #[test]
    fn test_tick_rate_hz() {
        assert_eq!(TickRateTier::Extreme.hz(), 120);
        assert_eq!(TickRateTier::Standard.hz(), 60);
        assert_eq!(TickRateTier::Low.hz(), 30);
    }

    #[test]
    fn test_tick_rate_dt() {
        let extreme_dt = TickRateTier::Extreme.dt();
        let standard_dt = TickRateTier::Standard.dt();
        let low_dt = TickRateTier::Low.dt();

        assert!(extreme_dt < standard_dt);
        assert!(standard_dt < low_dt);

        assert_eq!(extreme_dt.as_millis(), 8);
        assert_eq!(standard_dt.as_millis(), 16);
        assert_eq!(low_dt.as_millis(), 33);
    }

    #[test]
    fn test_tick_loop_advance_accumulator() {
        let mut tick_loop = TickLoop::with_tier(TickRateTier::Standard); // 60Hz = 16.67ms

        // No time elapsed → no ticks
        assert_eq!(tick_loop.advance(Duration::ZERO), 0);

        // 16ms elapsed → 0 ticks (not quite enough for 16.67ms target)
        assert_eq!(tick_loop.advance(Duration::from_millis(16)), 0);

        // Another 1ms → accumulated = 17ms → 1 tick
        let ticks = tick_loop.advance(Duration::from_millis(1));
        assert_eq!(ticks, 1);
        tick_loop.tick();

        // 33ms elapsed → 1 tick (33 / 16.67 = 1.98, truncated to 1)
        let ticks = tick_loop.advance(Duration::from_millis(33));
        assert_eq!(ticks, 1);
        tick_loop.tick();

        // 50ms elapsed → 2 ticks (50 / 16.67 = 2.99, truncated to 2)
        let ticks = tick_loop.advance(Duration::from_millis(50));
        assert!(
            ticks >= 2 && ticks <= 3,
            "Expected 2-3 ticks, got {}",
            ticks
        );
    }

    #[test]
    fn test_tick_loop_catch_up_cap() {
        let mut tick_loop = TickLoop::with_tier(TickRateTier::Standard);
        tick_loop.set_max_catch_up(3);

        // 200ms elapsed would normally yield ~12 ticks at 60Hz
        // But cap is 3, so we get exactly 3
        let ticks = tick_loop.advance(Duration::from_millis(200));
        assert_eq!(ticks, 3);

        // After processing 3 ticks, accumulated should be clamped
        for _ in 0..3 {
            tick_loop.tick();
        }
        // The remaining accumulated time should be less than the cap * target_delta
        // 200ms - 3*16.67ms = ~150ms remaining, but advance() clamped it
        assert!(tick_loop.accumulated() < Duration::from_millis(200));
    }

    #[test]
    fn test_tick_loop_no_catch_up() {
        let mut tick_loop = TickLoop::with_tier(TickRateTier::Standard);
        tick_loop.set_max_catch_up(1);

        // With max_catch_up = 1, even 1000ms only yields 1 tick
        let ticks = tick_loop.advance(Duration::from_millis(1000));
        assert_eq!(ticks, 1);
    }

    #[test]
    fn test_tick_loop_adjust_for_players() {
        let mut tick_loop = TickLoop::new();
        assert_eq!(tick_loop.tick_rate(), TickRateTier::Standard);

        // 4 players → Extreme (120Hz)
        tick_loop.adjust_for_players(4);
        assert_eq!(tick_loop.tick_rate(), TickRateTier::Extreme);

        // 50 players → Standard (60Hz)
        tick_loop.adjust_for_players(50);
        assert_eq!(tick_loop.tick_rate(), TickRateTier::Standard);

        // 100 players → Low (30Hz)
        tick_loop.adjust_for_players(100);
        assert_eq!(tick_loop.tick_rate(), TickRateTier::Low);
    }

    #[test]
    fn test_tick_loop_accumulator_persistence() {
        let mut tick_loop = TickLoop::with_tier(TickRateTier::Standard);

        // 10ms → no tick yet, but 10ms accumulated
        let ticks = tick_loop.advance(Duration::from_millis(10));
        assert_eq!(ticks, 0);

        // 10ms more → 20ms accumulated → 1 tick
        let ticks = tick_loop.advance(Duration::from_millis(10));
        assert_eq!(ticks, 1);
        tick_loop.tick();

        // 3ms remaining accumulated
        assert!(tick_loop.accumulated() >= Duration::from_millis(3));
    }

    #[test]
    fn test_tick_loop_tick_count_tracking() {
        let mut tick_loop = TickLoop::with_tier(TickRateTier::Standard);
        assert_eq!(tick_loop.tick_count(), 0);

        // Simulate 5 ticks
        for _ in 0..5 {
            tick_loop.tick();
        }
        assert_eq!(tick_loop.tick_count(), 5);
    }

    #[test]
    fn test_tick_loop_dynamic_rate_change() {
        let mut tick_loop = TickLoop::with_tier(TickRateTier::Standard); // 60Hz = 16.67ms

        // Accumulate 50ms at 60Hz → 2 ticks
        let ticks = tick_loop.advance(Duration::from_millis(50));
        assert_eq!(ticks, 2);

        // Switch to 30Hz (33.33ms target)
        tick_loop.set_tier(TickRateTier::Low);

        // Remaining ~16.67ms + 20ms new = ~36ms → 1 tick at 30Hz
        let ticks = tick_loop.advance(Duration::from_millis(20));
        assert!(ticks >= 1);
    }

    #[test]
    fn test_tick_loop_timing_accuracy() {
        let mut tick_loop = TickLoop::with_tier(TickRateTier::Standard);
        let start = Instant::now();

        // Simulate 1 second of game time at 60Hz
        let mut total_ticks = 0u64;
        let frame_dt = Duration::from_millis(16); // ~60fps frame time

        for _ in 0..63 {
            // 63 frames * 16ms = 1008ms
            let ticks = tick_loop.advance(frame_dt);
            for _ in 0..ticks {
                tick_loop.tick();
                total_ticks += 1;
            }
        }

        // At 60Hz for ~1 second, should be approximately 60 ticks
        // Allow ±5 for accumulator rounding
        assert!(
            total_ticks >= 55 && total_ticks <= 65,
            "Expected ~60 ticks, got {}",
            total_ticks
        );
    }
}
