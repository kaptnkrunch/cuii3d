//! fBm + fractal coordinates for deterministic level/terrain generation.

use glam::Vec2;

#[derive(Clone, Debug)]
pub struct FractalParams {
    pub octaves: u32,
    pub lacunarity: f32,
    pub gain: f32,
    pub scale: f32,
}

impl Default for FractalParams {
    fn default() -> Self {
        Self {
            octaves: 8,
            lacunarity: 2.0,
            gain: 0.5,
            scale: 0.01,
        }
    }
}

pub fn fbm(pos: Vec2, params: &FractalParams, seed: u64) -> f32 {
    let mut value = 0.0_f32;
    let mut amplitude = 1.0_f32;
    let mut frequency = params.scale;
    let mut max_val = 0.0_f32;

    for octave in 0..params.octaves {
        let p = pos * frequency
            + Vec2::new(
                hash_f32(seed ^ (octave as u64 * 0xDEAD_BEEF)),
                hash_f32(seed ^ (octave as u64 * 0xC0DE_CAFE)),
            );
        value += amplitude * value_noise(p);
        max_val += amplitude;
        amplitude *= params.gain;
        frequency *= params.lacunarity;
    }

    if max_val > 0.0 {
        value / max_val
    } else {
        0.0
    }
}

pub fn fractal_coordinates(world_pos: Vec2, chunk_size: f32, seed: u64) -> Vec2 {
    let chunk = (world_pos / chunk_size).floor();
    let local = world_pos - chunk * chunk_size;
    let hash = hash_f32(seed ^ ((chunk.x as u64 * 0x9E37) ^ (chunk.y as u64 * 0x6B3A)));
    local + Vec2::splat(hash * chunk_size * 0.001)
}

fn value_noise(p: Vec2) -> f32 {
    let i = p.floor();
    let f = p.fract();
    let u = f * f * (Vec2::splat(3.0) - f * 2.0);

    let a = hash_f32_2d(i + Vec2::ZERO);
    let b = hash_f32_2d(i + Vec2::X);
    let c = hash_f32_2d(i + Vec2::Y);
    let d = hash_f32_2d(i + Vec2::ONE);

    a + (b - a) * u.x + (c - a) * u.y + (a - b - c + d) * u.x * u.y
}

fn hash_f32_2d(p: Vec2) -> f32 {
    let h = (p.x as u64).wrapping_mul(0x9E3779B9) ^ (p.y as u64).wrapping_mul(0x6C62272E);
    hash_f32(h)
}

pub fn hash_f32(mut x: u64) -> f32 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51AFD7ED558CCD);
    x ^= x >> 33;
    (x & 0xFFFFFF) as f32 / 0xFFFFFF as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fbm_deterministic() {
        let params = FractalParams::default();
        let v1 = fbm(Vec2::new(10.0, 10.0), &params, 42);
        let v2 = fbm(Vec2::new(10.0, 10.0), &params, 42);
        assert!((v1 - v2).abs() < 0.001);
    }

    #[test]
    fn test_fractal_coordinates() {
        let c1 = fractal_coordinates(Vec2::new(100.0, 100.0), 50.0, 123);
        let c2 = fractal_coordinates(Vec2::new(100.0, 100.0), 50.0, 123);
        assert_eq!(c1, c2);
    }
}
