//! Mathematics for AI bindings.

/// Compute path steps from distance
pub fn path_steps(distance: f32) -> usize {
    (distance / 2.0).ceil() as usize
}

/// Compute interpolation t for a step
pub fn path_t(i: usize, steps: usize) -> f32 {
    i as f32 / steps as f32
}

/// Compute flocking separation vector
pub fn separation_vec(px: f32, py: f32, pz: f32, nx: f32, ny: f32, nz: f32) -> (f32, f32, f32) {
    (px - nx, py - ny, pz - nz)
}

/// Compute flocking cohesion vector
pub fn cohesion_vec(px: f32, py: f32, pz: f32, cx: f32, cy: f32, cz: f32, count: f32) -> (f32, f32, f32) {
    (cx / count - px, cy / count - py, cz / count - pz)
}

/// Compute flocking alignment vector
pub fn alignment_vec(vx: f32, vy: f32, vz: f32, count: f32) -> (f32, f32, f32) {
    (vx / count, vy / count, vz / count)
}

/// Consume a discrete resource (e.g. ammo)
pub fn consume_resource(current: u32, amount: u32) -> u32 {
    current.saturating_sub(amount)
}

/// Apply damage to a value with a minimum floor
pub fn apply_damage(current: f32, damage: f32, min: f32) -> f32 {
    (current - damage).max(min)
}

/// Update a progress bar or timer
pub fn update_progress(current: f32, delta: f32) -> f32 {
    current + delta
}

/// Calculate ammo gain from reserves
pub fn calculate_ammo_gain(max: u32, current: u32, available: u32) -> (u32, u32) {
    let needed = max.saturating_sub(current);
    let taken = needed.min(available);
    (taken, available.saturating_sub(taken))
}

/// Apply regeneration to a value
pub fn apply_regen(current: f32, rate: f32, delta: f32) -> f32 {
    current + rate * delta
}
