//! Morphable fractal terrain — runtime-blendable procedural geometry.
//!
//! Provides faction-themed terrain morph targets, domain-warped fBm,
//! hydraulic erosion, and a WGSL shader for GPU-side vertex morphing.
//!
//! # Examples
//!
//! ```rust
//! use cuii3d_world::morphable::{MorphableTerrain, MorphWeight};
//! use glam::Vec2;
//!
//! let terrain = MorphableTerrain::new(12345);
//! let weights = MorphWeight::from_index(0);
//! let h = terrain.sample(Vec2::new(100.0, 200.0), &weights);
//! assert!((0.0..=1.0).contains(&h));
//! ```

use cuii3d_math::fractal::{fbm, FractalParams};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

// ── Magic constants ──────────────────────────────────────────────────────────
 
/// Maximum number of simultaneous morph targets.
const MAX_MORPH_TARGETS: usize = 8;
 
// ── Morph weights ────────────────────────────────────────────────────────────


/// Per-target blend weights summing to ≤ 1.0.
///
/// Weights are normalised before sampling; remaining weight uses the neutral
/// base terrain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MorphWeight {
    /// Weight per [`TerrainMorphTarget`] variant (indexed by discriminant).
    pub weights: [f32; MAX_MORPH_TARGETS],
}

impl Default for MorphWeight {
    fn default() -> Self {
        // Fully neutral base terrain
        Self {
            weights: [0.0; MAX_MORPH_TARGETS],
        }
    }
}

impl MorphWeight {
    /// Create a weight set with 1.0 at the given `index`.
    pub fn from_index(index: usize) -> Self {
        let mut w = Self::default();
        if index < MAX_MORPH_TARGETS {
            w.weights[index] = 1.0;
        }
        w
    }

    /// Smooth blend between two weights by `t ∈ [0, 1]`.
    pub fn blend(a: &Self, b: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mut out = Self::default();
        for i in 0..MAX_MORPH_TARGETS {
            out.weights[i] = cuii3d_math::interpolate::lerp(a.weights[i], b.weights[i], t);
        }
        out
    }

    /// Sum of all weights; should not exceed 1.0 after normalisation.
    pub fn total(&self) -> f32 {
        self.weights.iter().copied().sum()
    }
}

// ── Per-target samplers ──────────────────────────────────────────────────────
// These are now delegated to cuii3d_math

// ── Erosion ──────────────────────────────────────────────────────────────────
// 
// Hydraulic erosion is now handled in cuii3d_math::terrain_math


/// Heightfield for erosion simulation (row-major).
#[derive(Clone, Debug)]
pub struct Heightfield {
    /// Width and height cell counts.
    pub size: u32,
    /// Heights in `[0, 1]`.
    pub data: Vec<f32>,
}

impl Heightfield {
    /// Allocate a flat zeroed heightfield.
    pub fn new(size: u32) -> Self {
        Self {
            size,
            data: vec![0.0; (size as usize) * (size as usize)],
        }
    }

    /// Fill from a [`MorphableTerrain`] sampler at world scale `world_metres`.
    pub fn from_terrain(
        terrain: &MorphableTerrain,
        weights: &MorphWeight,
        size: u32,
        world_metres: f32,
    ) -> Self {
        let data = cuii3d_math::terrain_math::fill_heightfield(
            size,
            world_metres,
            |pos| terrain.sample(pos, weights),
        );
        Self { size, data }
    }

    /// Bilinear height at continuous `pos` (cells).
    pub fn sample_bilinear(&self, pos: Vec2) -> f32 {
        cuii3d_math::terrain_math::sample_bilinear(&self.data, self.size, pos)
    }

    /// Surface normal at `pos` (cells) using central differences.
    pub fn normal_at(&self, x: i32, z: i32) -> Vec3 {
        cuii3d_math::terrain_math::normal_at(&self.data, self.size, x, z)
    }

    /// Apply `n` hydraulic erosion iterations using droplet simulation.
    pub fn erode(&mut self, n: u32, seed: u64) {
        cuii3d_math::terrain_math::erode_heightfield(&mut self.data, self.size, n, seed);
    }

}

// ── MorphableTerrain ─────────────────────────────────────────────────────────

/// Runtime-morphable procedural terrain sampler.
///
/// Samples a weighted blend of faction-themed fractal archetypes with optional
/// domain warping. Results are in `[0, 1]` (normalised height).
///
/// # Examples
///
/// ```rust
/// use cuii3d_world::morphable::{MorphableTerrain, MorphWeight};
/// use glam::Vec2;
///
/// let t = MorphableTerrain::new(42);
/// let h = t.sample(Vec2::new(50.0, 50.0), &MorphWeight::default());
/// assert!(h >= 0.0 && h <= 1.0);
/// ```
#[derive(Clone, Debug)]
pub struct MorphableTerrain {
    seed: u64,
    /// Physics configuration settings.
    pub config: crate::config::WorldConfig,
    /// Global domain warp toggle — false skips warp for performance.
    pub domain_warp_enabled: bool,
    /// Base terrain params used when weights sum to < 1.
    base_params: FractalParams,
}

impl MorphableTerrain {
    /// Create a terrain sampler with the given `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            config: crate::config::WorldConfig::default(),
            domain_warp_enabled: true,
            base_params: FractalParams::default(),
        }
    }

    /// Sample blended height at `world_pos` with `weights`.
    ///
    /// Returns a value in `[0, 1]`.
    pub fn sample(&self, world_pos: Vec2, weights: &MorphWeight) -> f32 {
        let pos = if self.domain_warp_enabled {
            cuii3d_math::terrain_math::domain_warp(world_pos, self.seed, self.config.domain_warp_strength)
        } else {
            world_pos
        };

        let base_w = cuii3d_math::terrain_math::calculate_base_weight(weights.total());
        
        let samples = [
            cuii3d_math::terrain_math::sample_ridged(pos, self.seed ^ 0x01),
            cuii3d_math::terrain_math::sample_stepped(pos, self.seed ^ 0x02),
            cuii3d_math::terrain_math::sample_spiked(pos, self.seed ^ 0x03),
            cuii3d_math::terrain_math::sample_basin(pos, self.seed ^ 0x04),
            cuii3d_math::terrain_math::sample_generic(pos, self.seed ^ 0x05, 0.003, 6),
            cuii3d_math::terrain_math::sample_generic(pos, self.seed ^ 0x06, 0.007, 8),
            cuii3d_math::terrain_math::sample_generic(pos, self.seed ^ 0x07, 0.002, 5),
            cuii3d_math::terrain_math::sample_generic(pos, self.seed ^ 0x08, 0.015, 4),
        ];

        cuii3d_math::terrain_math::sample_weighted_terrain(
            fbm(pos, &self.base_params, self.seed),
            base_w,
            &weights.weights,
            &samples,
        ).clamp(0.0, 1.0)
    }

    /// Convert a normalised height to world metres.
    #[inline]
    pub fn to_world_height(&self, normalised: f32) -> f32 {
        cuii3d_math::terrain_math::calculate_world_height(normalised, self.config.height_max)
    }

    /// Build a [`Heightfield`] and apply hydraulic erosion.
    ///
    /// `size` should be a power of two (e.g. 256, 512).
    /// `world_metres` is the physical extent of the generated field.
    pub fn build_eroded(
        &self,
        weights: &MorphWeight,
        size: u32,
        world_metres: f32,
        erosion_drops: u32,
    ) -> Heightfield {
        let mut hf = Heightfield::from_terrain(self, weights, size, world_metres);
        hf.erode(erosion_drops, self.seed);
        hf
    }
}

// ── WGSL shader source ───────────────────────────────────────────────────────

/// WGSL vertex morphing shader (inline constant).
///
/// Uniforms: `morph_weights` (array<f32, 8>), `time`, `seed`.
/// Vertex input: `position`, `uv`.
/// Output: `clip_position`, `world_height`.
pub const MORPH_SHADER_WGSL: &str = r#"
// Morphable terrain vertex shader — Cuii3D Section 26
struct MorphUniforms {
    weights:   array<f32, 8>,
    time:      f32,
    seed:      f32,
    _pad0:     f32,
    _pad1:     f32,
}

@group(0) @binding(0) var<uniform> u: MorphUniforms;
@group(0) @binding(1) var heightmap: texture_2d<f32>;
@group(0) @binding(2) var t_sampler: sampler;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) uv:       vec2<f32>,
}

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0)       world_height:  f32,
    @location(1)       uv:            vec2<f32>,
}

fn hash_f32(x: u32) -> f32 {
    var v = x;
    v ^= v >> 16u;
    v = v * 0x45d9f3bu;
    v ^= v >> 16u;
    return f32(v & 0x00ffffffu) / f32(0x00ffffffu);
}

fn fbm2(uv: vec2<f32>, octaves: i32, seed: u32) -> f32 {
    var value    = 0.0;
    var amplitude = 1.0;
    var freq     = 1.0;
    var max_v    = 0.0;
    for (var i = 0; i < octaves; i++) {
        let off = vec2<f32>(
            hash_f32(seed ^ u32(i) * 0xDEADBEEFu),
            hash_f32(seed ^ u32(i) * 0xC0DECAFEU)
        );
        let p = uv * freq + off;
        // Value noise via smoothstep
        let pi = floor(p);
        let pf = p - pi;
        let u2 = pf * pf * (3.0 - pf * 2.0);
        let a = hash_f32(u32(pi.x) * 1619u ^ u32(pi.y) * 31337u ^ seed);
        let b = hash_f32(u32(pi.x + 1.0) * 1619u ^ u32(pi.y) * 31337u ^ seed);
        let c = hash_f32(u32(pi.x) * 1619u ^ u32(pi.y + 1.0) * 31337u ^ seed);
        let d = hash_f32(u32(pi.x + 1.0) * 1619u ^ u32(pi.y + 1.0) * 31337u ^ seed);
        let n = a + (b - a) * u2.x + (c - a) * u2.y + (a - b - c + d) * u2.x * u2.y;
        value += amplitude * n;
        max_v += amplitude;
        amplitude *= 0.5;
        freq     *= 2.0;
    }
    return value / max_v;
}

// Sample per-target height at UV
fn sample_target(target: u32, uv: vec2<f32>, w: f32) -> f32 {
    if w < 0.001 { return 0.0; }
    let s = u32(u.seed * 1000.0);
    var h = 0.0;
    switch target {
        case 0u: { // ridged
            let raw = fbm2(uv * 4.0, 7, s ^ 0x01u);
            h = (1.0 - abs(raw * 2.0 - 1.0));
            h = h * h;
        }
        case 1u: { // stepped
            let raw = fbm2(uv * 3.0, 5, s ^ 0x02u);
            h = floor(raw * 4.0) / 4.0;
        }
        case 2u: { // spiked
            let raw = fbm2(uv * 6.0, 6, s ^ 0x03u);
            h = pow(abs(sin(raw * 3.14159)), 0.3);
        }
        case 3u: { // basin
            let raw = fbm2(uv * 5.0, 8, s ^ 0x04u);
            h = pow(1.0 - raw, 1.8);
        }
        default: { // generic
            h = fbm2(uv * 4.0, 6, s ^ target);
        }
    }
    return h * w;
}

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    // Compute total weight sum
    var total = 0.0;
    for (var i = 0; i < 8; i++) { total += u.weights[i]; }
    total = max(total, 1.0);

    var height = 0.0;
    for (var i = 0u; i < 8u; i++) {
        height += sample_target(i, v.uv, u.weights[i] / total);
    }
    // Base contribution
    let base_w = 1.0 - min(total, 1.0);
    if base_w > 0.0 {
        height += fbm2(v.uv * 3.0, 8u, u32(u.seed * 1000.0)) * base_w;
    }

    let world_h = height * 512.0; // HEIGHT_MAX metres
    let pos = vec3<f32>(v.position.x, world_h, v.position.z);

    // Simple perspective — caller supplies MVP via a second uniform in practice
    var out: VertexOut;
    out.clip_position = vec4<f32>(pos, 1.0);
    out.world_height  = world_h;
    out.uv = v.uv;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // Height-based tint: low=blue/green, high=white
    let t = saturate(in.world_height / 512.0);
    let low  = vec3<f32>(0.2, 0.45, 0.25);
    let high = vec3<f32>(0.9, 0.92, 0.96);
    let col  = mix(low, high, t * t);
    return vec4<f32>(col, 1.0);
}
"#;

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    #[test]
    fn sample_always_in_range() {
        let terrain = MorphableTerrain::new(42);
        for i in 0..100 {
            let pos = Vec2::new(i as f32 * 17.3, i as f32 * 9.7);
            let h = terrain.sample(pos, &MorphWeight::default());
            assert!(h >= 0.0 && h <= 1.0, "height {h} out of range at {pos}");
        }
    }

    #[test]
    fn faction_presets_deterministic() {
        let t = MorphableTerrain::new(0xBEEF);
        let pos = Vec2::new(100.0, 200.0);
        let h1 = t.sample(pos, &MorphWeight::from_index(0));
        let h2 = t.sample(pos, &MorphWeight::from_index(0));
        assert!((h1 - h2).abs() < f32::EPSILON);
    }

    #[test]
    fn blend_weight_interpolates() {
        let a = MorphWeight::from_index(0);
        let b = MorphWeight::from_index(1);
        let mid = MorphWeight::blend(&a, &b, 0.5);
        // Each faction should contribute ~0.5
        assert!((mid.weights[0] - 0.5).abs() < 0.001);
        assert!((mid.weights[1] - 0.5).abs() < 0.001);
    }

    #[test]
    fn heightfield_build_no_nan() {
        let t = MorphableTerrain::new(1);
        let hf = Heightfield::from_terrain(&t, &MorphWeight::from_index(2), 16, 256.0);
        for &v in &hf.data {
            assert!(!v.is_nan(), "NaN in heightfield");
        }
    }

    #[test]
    fn erosion_preserves_range() {
        let t = MorphableTerrain::new(7);
        let weights = MorphWeight::from_index(1);
        let mut hf = Heightfield::from_terrain(&t, &weights, 32, 512.0);
        hf.erode(200, 7);
        for &v in &hf.data {
                assert!(
                    (0.0..=1.0).contains(&v),
                    "value {v} outside [0,1] after erosion"
                );
        }
    }

    #[test]
    fn domain_warp_changes_position() {
        let pos = Vec2::new(50.0, 50.0);
        let warped = domain_warp(pos, 123, 0.35);
        assert_ne!(warped, pos, "domain warp must alter position");
    }

    #[test]
    fn normal_at_is_normalised() {
        let t = MorphableTerrain::new(99);
        let hf = Heightfield::from_terrain(&t, &MorphWeight::default(), 32, 256.0);
        let n = hf.normal_at(16, 16);
        assert!((n.length() - 1.0).abs() < 0.001, "normal not unit: {n}");
    }

    #[test]
    fn to_world_height_scales_correctly() {
        assert!((MorphableTerrain::to_world_height(1.0) - 512.0).abs() < f32::EPSILON);
        assert!((MorphableTerrain::to_world_height(0.0)).abs() < f32::EPSILON);
    }

    #[test]
    fn shader_source_not_empty() {
        assert!(!MORPH_SHADER_WGSL.is_empty());
        assert!(MORPH_SHADER_WGSL.contains("@vertex"));
    }
}
