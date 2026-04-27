//! Statistics utilities for profiling.

use glam::Vec3;

/// Statistics for a single label.
#[derive(Debug, Clone, Default)]
pub struct LabelStats {
    pub min_ms: f32,
    pub max_ms: f32,
    pub avg_ms: f32,
    pub count: usize,
}

/// Aggregated statistics for all labels.
#[derive(Debug, Clone, Default)]
pub struct ProfilerStats {
    pub labels: std::collections::HashMap<&'static str, LabelStats>,
}

/// Compute statistics from a history of microsecond durations.
pub fn stats_from_us(history: &std::collections::HashMap<&'static str, Vec<u32>>, history_frames: usize) -> ProfilerStats {
    let mut labels = std::collections::HashMap::new();
    for (label, durations) in history.iter() {
        let mut min_ms = f32::MAX;
        let mut max_ms = 0.0f32;
        let mut sum_ms = 0.0f32;
        let mut count = 0;

        for &us in durations.iter().take(history_frames) {
            let ms = us as f32 / 1000.0;
            min_ms = min_ms.min(ms);
            max_ms = max_ms.max(ms);
            sum_ms += ms;
            count += 1;
        }

        let avg_ms = if count > 0 { sum_ms / count as f32 } else { 0.0 };
        labels.insert(
            *label,
            LabelStats {
                min_ms,
                max_ms,
                avg_ms,
                count,
            },
        );
    }

    ProfilerStats { labels }
}

/// Compute average FPS from a history of delta times.
pub fn fps_avg(history: &[f32], count: usize) -> f32 {
    let effective_count = count.min(history.len());
    if effective_count == 0 {
        return 0.0;
    }
    let sum: f32 = history.iter().take(effective_count).sum();
    let avg_dt = sum / effective_count as f32;
    if avg_dt > 0.0 {
        1.0 / avg_dt
    } else {
        0.0
    }
}

// ── Vitality & Creature Math ──────────────────────────────────────────────────

pub fn simulate_vitality_step(exertion: f32, energy: f32, exhaustion: f32, max_exertion: f32, max_energy: f32, exertion_delta: f32, dt: f32) -> (f32, f32, f32) {
    let new_exertion = (exertion + exertion_delta * dt).clamp(0.0, max_exertion);
    
    let energy_drain = 1.0 + (new_exertion / max_exertion) * 2.0;
    let new_energy = (energy - energy_drain * dt).max(0.0);
    
    let new_exhaustion = if new_exertion < max_exertion * 0.2 {
        (exhaustion - dt * 0.05).max(0.0)
    } else {
        (exhaustion + dt * 0.1).min(1.0)
    };
    
    let final_energy = if new_exertion < max_exertion * 0.5 {
        (new_energy + dt * 2.0).min(max_energy)
    } else {
        new_energy
    };
    
    (new_exertion, final_energy, new_exhaustion)
}

pub fn calculate_exhaustion_malus(exhaustion: f32) -> f32 {
    1.0 - exhaustion * 0.5
}

pub fn simulate_wildlife_step(age: f32, energy: f32, health: f32, dt: f32) -> (f32, f32, f32) {
    let new_age = age + dt;
    let new_energy = (energy - dt * 0.5).max(0.0);
    let new_health = if new_energy < 0.0 {
        (health - dt * 10.0).max(0.0)
    } else {
        health
    };
    (new_age, new_energy, new_health)
}

pub fn update_health_decay(health: f32, dt: f32, rate: f32) -> f32 {
    (health - dt * rate).max(0.0)
}

pub fn apply_wildlife_delta(val: f32, delta: f32, max: f32) -> f32 {
    (val + delta).clamp(0.0, max)
}

pub fn calculate_energy_need(energy: f32) -> f32 {
    (100.0 - energy).min(100.0)
}

pub fn update_animation_time(time: f32, dt: f32, speed: f32, duration: f32) -> (f32, bool) {
    let new_time = time + dt * speed;
    if new_time >= duration {
        (duration, false)
    } else {
        (new_time, true)
    }
}

pub fn calculate_save_header_offset(header_len: usize) -> usize {
    4 + header_len
}

pub fn scale_value(val: f32, scale: f32) -> f32 {
    val * scale
}

pub fn modulo_u64(val: u64, m: u64) -> u64 {
    val % m
}




