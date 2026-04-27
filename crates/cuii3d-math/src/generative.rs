//! Mathematical helpers for generative assets and crystal growth.

use crate::voxel_grid::VoxelGrid;
use glam::Vec3;

/// Calculates chunky factor scaling for offsets.
pub fn scale_by_chunky_factor(base: Vec3, factor: f32) -> Vec3 {
    base * factor
}

/// Calculates procedural barrel length.
pub fn calculate_barrel_length(rng_val: f32, tier: f32) -> f32 {
    (1.0 + rng_val * 0.5 * tier) * 0.5
}

/// Calculates procedural body blend.
pub fn calculate_body_blend(base_k: f32, rng_val: f32) -> f32 {
    base_k * (1.0 + rng_val * 0.2)
}

/// Calculates number of detail spheres based on tier.
pub fn calculate_detail_count(tier: f32) -> usize {
    (5.0 * tier) as usize
}

/// Updates center Y for melt effect.
pub fn melt_center_y(y: f32, amount: f32) -> f32 {
    y - amount * 0.1
}

/// Updates center W for melt effect.
pub fn melt_center_w(w: f32, amount: f32) -> f32 {
    w * (1.0 + amount * 2.0)
}

/// Updates params Y for melt effect.
pub fn melt_params_y(y: f32, amount: f32) -> f32 {
    y * (1.0 - amount * 0.5)
}

/// Calculates decay count from intensity.
pub fn calculate_decay_count(intensity: f32) -> usize {
    (intensity * 20.0) as usize
}

/// Evaluates crystal growth rule.
pub fn evaluate_crystal_growth(is_alive: bool, neighbors: usize) -> bool {
    if is_alive && (neighbors == 2 || neighbors == 3) {
        true
    } else if !is_alive && neighbors == 3 {
        true
    } else {
        false
    }
}

/// Counts neighbors in a 3D voxel grid.
pub fn count_voxel_neighbors(grid: &VoxelGrid, x: isize, y: isize, z: isize) -> usize {
    let mut count = 0;
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in -1..=1 {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                if grid.get(x + dx, y + dy, z + dz) {
                    count += 1;
                }
            }
        }
    }
    count
}
