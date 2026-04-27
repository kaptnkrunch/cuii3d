//! Time-related mathematical utilities.

use std::time::Duration;

/// Calculates the delta time (dt) for a given frequency in Hertz.
pub fn calculate_dt(hz: u32) -> f64 {
    if hz == 0 {
        return 0.0;
    }
    1.0 / hz as f64
}

/// Calculates the delta time as a Duration for a given frequency in Hertz.
pub fn calculate_dt_duration(hz: u32) -> Duration {
    if hz == 0 {
        return Duration::ZERO;
    }
    Duration::from_secs_f32(1.0 / hz as f32)
}

/// Converts a Duration to seconds as f32.
pub fn duration_to_secs(duration: Duration) -> f32 {
    duration.as_secs_f32()
}

/// Converts seconds as f32 to a Duration.
pub fn secs_to_duration(secs: f32) -> Duration {
    Duration::from_secs_f32(secs)
}
