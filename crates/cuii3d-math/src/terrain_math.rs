//! Mathematics for terrain bindings.

use crate::basic;
use crate::fractal::{fbm, FractalParams};
use glam::{Vec2, Vec3};

/// Domain-warp a position by two low-frequency fBm fields.
pub fn domain_warp(pos: Vec2, seed: u64, strength: f32) -> Vec2 {
    let warp_params = FractalParams {
        octaves: 4,
        lacunarity: 2.0,
        gain: 0.5,
        scale: 0.008,
    };
    let wx = fbm(pos + Vec2::new(1.7, 9.2), &warp_params, seed ^ 0xABCD);
    let wy = fbm(pos + Vec2::new(8.3, 2.8), &warp_params, seed ^ 0xEF01);
    pos + Vec2::new(wx, wy) * strength * (1.0 / warp_params.scale)
}

/// Ridged fractal sample: 1 - |fBm|
pub fn sample_ridged(pos: Vec2, seed: u64) -> f32 {
    let params = FractalParams {
        octaves: 7,
        lacunarity: 2.1,
        gain: 0.48,
        scale: 0.004,
    };
    let warped = domain_warp(pos, seed, 0.28);
    let raw = fbm(warped, &params, seed);
    let ridged = 1.0 - (raw * 2.0 - 1.0).abs();
    ridged * ridged * 0.75 + raw * 0.25
}

/// Stepped plateau sample
pub fn sample_stepped(pos: Vec2, seed: u64) -> f32 {
    let params = FractalParams {
        octaves: 5,
        lacunarity: 2.0,
        gain: 0.45,
        scale: 0.003,
    };
    let raw = fbm(pos, &params, seed);
    let steps = 4.0_f32;
    let stepped = (raw * steps).floor() / steps;
    let detail_params = FractalParams {
        octaves: 3,
        lacunarity: 3.0,
        gain: 0.5,
        scale: 0.02,
    };
    let detail = fbm(pos, &detail_params, seed.wrapping_add(1));
    stepped + detail * 0.08
}

/// Spiked peak sample
pub fn sample_spiked(pos: Vec2, seed: u64) -> f32 {
    let params = FractalParams {
        octaves: 6,
        lacunarity: 2.5,
        gain: 0.52,
        scale: 0.006,
    };
    let raw = fbm(pos, &params, seed);
    let spike = (raw * std::f32::consts::PI).sin().abs().powf(0.3);
    let basin = (raw - 0.25).max(0.0) * 4.0;
    spike * 0.6 + basin * 0.4
}

/// Crystalline basin sample
pub fn sample_basin(pos: Vec2, seed: u64) -> f32 {
    let params = FractalParams {
        octaves: 8,
        lacunarity: 2.0,
        gain: 0.55,
        scale: 0.005,
    };
    let warped = domain_warp(pos, seed, 0.5);
    let raw = fbm(warped, &params, seed);
    (1.0_f32 - raw).powf(1.8_f32)
}

/// Generic fBm sample
pub fn sample_generic(pos: Vec2, seed: u64, scale: f32, octaves: u32) -> f32 {
    let params = FractalParams {
        octaves,
        lacunarity: 2.0,
        gain: 0.5,
        scale,
    };
    fbm(pos, &params, seed)
}

/// Bilinear height at continuous `pos` (cells).
pub fn sample_bilinear(data: &[f32], size: u32, pos: Vec2) -> f32 {
    let x0 = pos.x.floor() as i32;
    let z0 = pos.y.floor() as i32;
    let fx = pos.x.fract();
    let fz = pos.y.fract();
    
    let get = |x: i32, z: i32| {
        let x_u = x.clamp(0, size as i32 - 1) as u32;
        let z_u = z.clamp(0, size as i32 - 1) as u32;
        data[(z_u * size + x_u) as usize]
    };

    let a = get(x0, z0);
    let b = get(x0 + 1, z0);
    let c = get(x0, z0 + 1);
    let d = get(x0 + 1, z0 + 1);
    a + (b - a) * fx + (c - a) * fz + (a - b - c + d) * fx * fz
}

/// Surface normal at `pos` (cells) using central differences.
pub fn normal_at(data: &[f32], size: u32, x: i32, z: i32) -> Vec3 {
    let get = |x: i32, z: i32| {
        let x_u = x.clamp(0, size as i32 - 1) as u32;
        let z_u = z.clamp(0, size as i32 - 1) as u32;
        data[(z_u * size + x_u) as usize]
    };
    let h_l = get(x - 1, z);
    let h_r = get(x + 1, z);
    let h_d = get(x, z - 1);
    let h_u = get(x, z + 1);
    Vec3::new(h_l - h_r, 2.0, h_d - h_u).normalize()
}

/// Apply `n` hydraulic erosion iterations.
pub fn erode_heightfield(data: &mut [f32], size: u32, n: u32, seed: u64) {
    const EROSION_STEPS: u32 = 64;
    const EROSION_DEPOSITION: f32 = 0.30;
    const EROSION_CARRY: f32 = 0.05;

    struct Droplet {
        pos: Vec2,
        velocity: Vec2,
        water: f32,
        sediment: f32,
    }

    for i in 0..n {
        let sx = crate::fractal::hash_f32(seed ^ (i as u64 * 0x9E37)) * (size as f32 - 1.0);
        let sz = crate::fractal::hash_f32(seed ^ (i as u64 * 0x6B3A)) * (size as f32 - 1.0);
        let mut drop = Droplet {
            pos: Vec2::new(sx, sz),
            velocity: Vec2::ZERO,
            water: 1.0,
            sediment: 0.0,
        };

        for _ in 0..EROSION_STEPS {
            let ix = drop.pos.x as i32;
            let iz = drop.pos.y as i32;
            
            let normal = normal_at(data, size, ix, iz);
            let grad = Vec2::new(-normal.x, -normal.z);
            
            drop.velocity = (drop.velocity + grad * 0.3) * 0.9;

            if drop.velocity.length() < 0.001 { break; }

            drop.pos += drop.velocity;

            if drop.pos.x < 0.0 || drop.pos.x >= size as f32 - 1.0 || drop.pos.y < 0.0 || drop.pos.y >= size as f32 - 1.0 {
                break;
            }

            let old_h = sample_bilinear(data, size, drop.pos - drop.velocity);
            let new_h = sample_bilinear(data, size, drop.pos);
            let delta_h = new_h - old_h;

            let capacity = drop.velocity.length() * drop.water * EROSION_CARRY;
            let deposit = if drop.sediment > capacity { (drop.sediment - capacity) * EROSION_DEPOSITION } else { 0.0 };
            let erode = if drop.sediment < capacity { (capacity - drop.sediment).min((-delta_h).max(0.0) * 0.1) } else { 0.0 };

            let xi = ix.clamp(0, size as i32 - 1) as u32;
            let zi = iz.clamp(0, size as i32 - 1) as u32;
            
            let prev = data[(zi * size + xi) as usize];
            data[(zi * size + xi) as usize] = (prev + deposit - erode).clamp(0.0, 1.0);
            drop.sediment = drop.sediment - deposit + erode;
            drop.water *= 0.98;
        }
    }
}

/// Sample height using a sum of sines
pub fn sample_height(x: f32, z: f32) -> f32 {
    let freq1 = 0.01;
    let freq2 = 0.03;
    let freq3 = 0.007;

    let n1 = (x * freq1 + 1.0).sin() * 15.0 + (z * freq1 + 2.0).cos() * 15.0;
    let n2 = ((x * freq2 + 3.0).sin() * 5.0 + (z * freq2 + 4.0).cos() * 5.0) * 0.5;
    let n3 = ((x * freq3 + 5.0).sin() * 30.0 + (z * freq3 + 6.0).cos() * 30.0) * 0.3;

    n1 + n2 + n3
}

/// Compute slope at position
pub fn sample_slope(x: f32, z: f32) -> f32 {
    let eps = 0.5;
    let h0 = sample_height(x, z);
    let hx = sample_height(x + eps, z);
    let hz = sample_height(x, z + eps);

    let dx = (hx - h0) / eps;
    let dz = (hz - h0) / eps;
    
    (dx * dx + dz * dz).sqrt().atan2(1.0)
}

/// Compute normal at position
pub fn sample_normal(x: f32, z: f32) -> (f32, f32, f32) {
    let eps = 0.1;
    let h0 = sample_height(x, z);
    let hx = sample_height(x + eps, z);
    let hz = sample_height(x, z + eps);

    let dx = (hx - h0) / eps;
    let dz = (hz - h0) / eps;
    
    (dx * -1.0, 1.0, dz * -1.0)
}

/// Weighted sum of terrain samples combined with a base value.
pub fn sample_weighted_terrain(
    base_val: f32,
    base_weight: f32,
    weights: &[f32],
    samples: &[f32],
) -> f32 {
    base_val * base_weight + basic::weighted_sum(weights, samples)
}

pub fn calculate_base_weight(total: f32) -> f32 {
    1.0 - total.min(1.0)
}

pub fn calculate_world_height(normalised: f32, max_height: f32) -> f32 {
    normalised * max_height
}

pub fn fill_heightfield<F>(size: u32, world_metres: f32, mut sample_fn: F) -> Vec<f32> 
where 
    F: FnMut(Vec2) -> f32 
{
    let mut data = vec![0.0; (size * size) as usize];
    let step = world_metres / size as f32;
    for z in 0..size {
        for x in 0..size {
            let pos = Vec2::new(x as f32 * step, z as f32 * step);
            data[(z * size + x) as usize] = sample_fn(pos);
        }
    }
    data
}

/// Compute raycast hit position
pub fn raycast_step(start: glam::Vec3, dir: glam::Vec3, t: f32) -> glam::Vec3 {
    start + dir * t
}
