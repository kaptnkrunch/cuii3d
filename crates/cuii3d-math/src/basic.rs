//! Basic arithmetic utilities.

use cuii3d_common::lattice_types::{ScalarValue, WeightedCoefficient};
use glam::{Vec2, Vec3, Vec4 as GlamVec4};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

pub fn sum_f32(iter: impl Iterator<Item = f32>) -> f32 {
    iter.sum()
}

pub fn normalize(val: f32, total: f32) -> f32 {
    val / total.max(1.0)
}

pub fn weighted_sum(weights: &[f32], values: &[f32]) -> f32 {
    weights.iter().zip(values.iter()).map(|(w, v)| w * v).sum()
}

pub fn index_3d(x: u32, y: u32, z: u32, w: u32, h: u32) -> usize {
    (z * h * w + y * w + x) as usize
}

pub fn normalize_to_range(val: f32, size: f32) -> f32 {
    (val * (size - 1.0)).clamp(0.0, size - 1.0)
}

pub fn div_ceil_u32(a: u32, b: u32) -> u32 {
    (a + b - 1) / b
}

pub fn mip_level_count(w: u32, h: u32, max: u32) -> u32 {
    let levels = (w.max(h) as f32).log2().floor() as u32 + 1;
    if max == 0 {
        levels
    } else {
        levels.min(max)
    }
}

pub fn calculate_rgba_block_idx(x: u32, y: u32, w: u32) -> usize {
    ((y * w + x) * 4) as usize
}
