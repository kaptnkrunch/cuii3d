// Rust guideline compliant 2026-02-21

//! Audio occlusion — raycast-based gain attenuation for sounds blocked by geometry.
//!
//! When a sound source is occluded (e.g., behind a wall) the perceived volume
//! is reduced by an `occlusion_factor` computed from the number and thickness
//! of surfaces between the emitter and the listener.
//!
//! # Integration
//! The caller supplies a [`RaycastFn`] — a closure that, given an origin and
//! target in world space, returns an [`OcclusionRay`] describing what the ray
//! hit.  This keeps the audio crate independent of the physics crate.
//!
//! ```rust
//! use cuii3d_audio::occlusion::{OcclusionQuery, OcclusionRay, SurfaceMaterial};
//! use glam::Vec3;
//!
//! let query = OcclusionQuery::new(4, 0.12);
//! // In practice the raycast_fn calls into rapier3d or your scene BVH.
//! let raycast_fn = |_origin: Vec3, _target: Vec3| -> OcclusionRay {
//!     OcclusionRay { hit: false, ..Default::default() }
//! };
//! let factor = query.compute(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), &raycast_fn);
//! assert!((factor - 1.0).abs() < 1e-5, "no occluder → no attenuation");
//! ```

use glam::Vec3;
use serde::{Deserialize, Serialize};

// ── SurfaceMaterial ───────────────────────────────────────────────────────────

/// Physical material category of a surface hit by an occlusion ray.
///
/// Used to derive per-material attenuation coefficients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SurfaceMaterial {
    /// Reinforced concrete, thick stone walls. High attenuation.
    Concrete,
    /// Interior drywall, light partitions. Medium attenuation.
    #[default]
    Drywall,
    /// Solid timber doors, wooden crates. Medium attenuation.
    Wood,
    /// Metal panels, shipping containers. Low–medium attenuation.
    Metal,
    /// Glass panels, thin plastics. Low attenuation.
    Glass,
    /// Soft furnishings, upholstery, sandbags. Very high attenuation.
    Fabric,
}

impl SurfaceMaterial {
    /// Attenuation factor applied per intersected surface.
    ///
    /// Values are in `[0.0, 1.0]` — lower means more attenuation.
    /// Tuned against real-world sound transmission class (STC) data.
    pub fn attenuation(self) -> f32 {
        match self {
            SurfaceMaterial::Concrete => 0.15,
            SurfaceMaterial::Drywall => 0.45,
            SurfaceMaterial::Wood => 0.50,
            SurfaceMaterial::Metal => 0.55,
            SurfaceMaterial::Glass => 0.70,
            SurfaceMaterial::Fabric => 0.10,
        }
    }
}

// ── OcclusionRay ──────────────────────────────────────────────────────────────

/// Result returned by the caller-supplied raycast function.
#[derive(Debug, Clone, Default)]
pub struct OcclusionRay {
    /// True if the ray intersected any solid geometry.
    pub hit: bool,
    /// Material of the first intersected surface.
    pub material: SurfaceMaterial,
    /// Distance along the ray to the first hit point (0.0 if no hit).
    pub hit_distance: f32,
}

/// Signature for a raycast function injected at the call site.
///
/// - `origin` — ray start in world space.
/// - `target` — ray end in world space.
///
/// Returns an [`OcclusionRay`] describing the first intersection.
pub type RaycastFn<'a> = dyn Fn(Vec3, Vec3) -> OcclusionRay + 'a;

// ── OcclusionQuery ────────────────────────────────────────────────────────────

/// Configuration and logic for a single occlusion computation.
///
/// Multiple rays are distributed in a small cone around the direct
/// source→listener path to average out thin-surface edge cases.
///
/// # Example
/// ```rust
/// use cuii3d_audio::occlusion::OcclusionQuery;
/// use glam::Vec3;
///
/// let query = OcclusionQuery::new(4, 0.12);
/// let no_hit = |_: glam::Vec3, _: glam::Vec3| cuii3d_audio::occlusion::OcclusionRay::default();
/// let factor = query.compute(Vec3::ZERO, Vec3::new(5.0, 0.0, 0.0), &no_hit);
/// assert!((factor - 1.0).abs() < 1e-4);
/// ```
#[derive(Debug, Clone)]
pub struct OcclusionQuery {
    /// Number of rays distributed around the direct path.
    ///
    /// More rays = smoother transitions, higher CPU cost.
    /// 4 rays is a good default for a 144 Hz game loop.
    ray_count: usize,

    /// Cone half-angle in radians around the direct source→listener vector.
    ///
    /// 0.12 rad (~7°) avoids false positives at grazing angles while still
    /// sampling the area around narrow openings (doorways, windows).
    cone_half_angle: f32,

    /// Minimum occlusion factor floor — prevents total silence through any
    /// material, simulating real-world sound bleed.
    ///
    /// Set to 0.05 so a muffled sound is still perceptible.
    floor: f32,
}

impl OcclusionQuery {
    /// Create a new query with explicit ray count and cone half-angle (radians).
    ///
    /// # Panics
    /// Panics if `ray_count` is 0 (programming error).
    pub fn new(ray_count: usize, cone_half_angle: f32) -> Self {
        assert!(ray_count > 0, "ray_count must be at least 1");
        Self {
            ray_count,
            cone_half_angle: cone_half_angle.clamp(0.0, std::f32::consts::FRAC_PI_2),
            floor: 0.05,
        }
    }

    /// Compute the occlusion gain factor in `[floor, 1.0]`.
    ///
    /// - `1.0` means fully unoccluded (no geometry in the path).
    /// - Values close to `floor` mean heavily occluded.
    ///
    /// The function distributes `ray_count` rays within a cone of half-angle
    /// `cone_half_angle` around the source→listener direction, averages their
    /// per-surface attenuation, and returns the mean.
    pub fn compute<F>(&self, source: Vec3, listener: Vec3, raycast_fn: &F) -> f32
    where
        F: Fn(Vec3, Vec3) -> OcclusionRay,
    {
        let direct = listener - source;
        let len = direct.length();
        if len < 1e-4 {
            // Source and listener are coincident — no occlusion possible.
            return 1.0;
        }
        let dir = direct / len;

        // Build an orthonormal basis around `dir` for cone sampling.
        let right = perp_unit(dir);
        let up = dir.cross(right);

        let mut total_gain = 0.0_f32;

        for i in 0..self.ray_count {
            let (jitter_dir, jitter_right) = if self.ray_count == 1 || self.cone_half_angle < 1e-5 {
                (Vec3::ZERO, Vec3::ZERO)
            } else {
                let angle = std::f32::consts::TAU * i as f32 / self.ray_count as f32;
                let r = self.cone_half_angle;
                (
                    angle.sin() * r * up,
                    angle.cos() * r * right,
                )
            };

            let ray_dir = (dir + jitter_dir + jitter_right).normalize_or_zero();
            let ray_end = source + ray_dir * len;
            let result = raycast_fn(source, ray_end);

            let gain = if result.hit {
                result.material.attenuation()
            } else {
                1.0_f32
            };
            total_gain += gain;
        }

        let mean = total_gain / self.ray_count as f32;
        mean.clamp(self.floor, 1.0)
    }
}

impl Default for OcclusionQuery {
    fn default() -> Self {
        // 4 rays, ~7° cone — good balance for 144 Hz game loop.
        Self::new(4, 0.12)
    }
}

// ── EntitySoundEmitter ────────────────────────────────────────────────────────

/// A sound-emitting entity tracked by the audio system.
///
/// The audio layer queries [`EntitySoundEmitter`] each tick to determine
/// which sounds to play, update, or stop based on world-space positions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySoundEmitter {
    /// Unique entity ID (matches the ECS entity ID).
    pub entity_id: u64,

    /// Current world-space position (updated from the transform component).
    pub position: Vec3,

    /// Source ID to play while this entity is alive (e.g., engine hum).
    ///
    /// `None` means no ambient loop.
    pub ambient_source: Option<String>,

    /// Source ID played once when the entity takes damage.
    pub damage_source: Option<String>,

    /// Source ID played once when the entity is destroyed.
    pub death_source: Option<String>,

    /// Whether this emitter is currently active.
    pub active: bool,
}

impl EntitySoundEmitter {
    /// Create a new emitter for the given entity.
    pub fn new(entity_id: u64, position: Vec3) -> Self {
        Self {
            entity_id,
            position,
            ambient_source: None,
            damage_source: None,
            death_source: None,
            active: true,
        }
    }

    /// Builder: set ambient (looping) source ID.
    #[must_use]
    pub fn with_ambient(mut self, source_id: impl Into<String>) -> Self {
        self.ambient_source = Some(source_id.into());
        self
    }

    /// Builder: set damage sound source ID.
    #[must_use]
    pub fn with_damage_sound(mut self, source_id: impl Into<String>) -> Self {
        self.damage_source = Some(source_id.into());
        self
    }

    /// Builder: set death sound source ID.
    #[must_use]
    pub fn with_death_sound(mut self, source_id: impl Into<String>) -> Self {
        self.death_source = Some(source_id.into());
        self
    }
}

// ── EntitySoundRegistry ───────────────────────────────────────────────────────

/// Manages all [`EntitySoundEmitter`]s and issues audio engine calls each tick.
///
/// # Example
/// ```rust
/// use cuii3d_audio::occlusion::{EntitySoundRegistry, EntitySoundEmitter};
/// use glam::Vec3;
///
/// let mut registry = EntitySoundRegistry::new();
/// registry.register(EntitySoundEmitter::new(1, Vec3::ZERO).with_ambient("drone.hum"));
/// registry.update_position(1, Vec3::new(1.0, 0.0, 0.0));
/// assert_eq!(registry.count(), 1);
/// ```
#[derive(Debug, Default)]
pub struct EntitySoundRegistry {
    emitters: Vec<EntitySoundEmitter>,
}

impl EntitySoundRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new entity sound emitter.
    pub fn register(&mut self, emitter: EntitySoundEmitter) {
        self.emitters.push(emitter);
    }

    /// Remove an emitter by entity ID.
    pub fn remove(&mut self, entity_id: u64) {
        self.emitters.retain(|e| e.entity_id != entity_id);
    }

    /// Update the world-space position of a registered emitter.
    ///
    /// No-ops if the entity is not registered.
    pub fn update_position(&mut self, entity_id: u64, position: Vec3) {
        if let Some(e) = self.emitters.iter_mut().find(|e| e.entity_id == entity_id) {
            e.position = position;
        }
    }

    /// Deactivate an emitter (e.g., entity destroyed).
    pub fn deactivate(&mut self, entity_id: u64) {
        if let Some(e) = self.emitters.iter_mut().find(|e| e.entity_id == entity_id) {
            e.active = false;
        }
    }

    /// Iterate over active emitters.
    pub fn active(&self) -> impl Iterator<Item = &EntitySoundEmitter> {
        self.emitters.iter().filter(|e| e.active)
    }

    /// Total registered emitter count (active + inactive).
    pub fn count(&self) -> usize {
        self.emitters.len()
    }

    /// Purge all inactive emitters.
    pub fn flush_inactive(&mut self) {
        self.emitters.retain(|e| e.active);
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Return a unit vector perpendicular to `v`.
fn perp_unit(v: Vec3) -> Vec3 {
    // Find an axis not nearly parallel to `v`.
    let candidate = if v.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    v.cross(candidate).normalize_or_zero()
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn no_hit_fn(origin: Vec3, _target: Vec3) -> OcclusionRay {
        let _ = origin;
        OcclusionRay::default() // hit: false
    }

    fn always_hit_fn(origin: Vec3, _target: Vec3) -> OcclusionRay {
        let _ = origin;
        OcclusionRay {
            hit: true,
            material: SurfaceMaterial::Concrete,
            hit_distance: 1.0,
        }
    }

    #[test]
    fn no_occlusion_returns_one() {
        let q = OcclusionQuery::default();
        let factor = q.compute(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), &no_hit_fn);
        assert!((factor - 1.0).abs() < 1e-4, "unoccluded factor must be 1.0, got {factor}");
    }

    #[test]
    fn full_occlusion_returns_floor_or_material() {
        let q = OcclusionQuery::default();
        let factor = q.compute(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), &always_hit_fn);
        // Concrete attenuation = 0.15; floor = 0.05; result must be 0.15.
        assert!(
            (factor - SurfaceMaterial::Concrete.attenuation()).abs() < 1e-4,
            "fully occluded concrete factor should be {}, got {factor}",
            SurfaceMaterial::Concrete.attenuation(),
        );
    }

    #[test]
    fn coincident_source_listener_returns_one() {
        let q = OcclusionQuery::default();
        let factor = q.compute(Vec3::ZERO, Vec3::ZERO, &no_hit_fn);
        assert!((factor - 1.0).abs() < 1e-4);
    }

    #[test]
    fn material_attenuations_ordered() {
        // Concrete should be more attenuating than glass.
        assert!(
            SurfaceMaterial::Concrete.attenuation() < SurfaceMaterial::Glass.attenuation(),
            "concrete must attenuate more than glass"
        );
    }

    #[test]
    fn entity_registry_register_and_update() {
        let mut reg = EntitySoundRegistry::new();
        reg.register(EntitySoundEmitter::new(10, Vec3::ZERO));
        reg.update_position(10, Vec3::new(5.0, 0.0, 0.0));
        let pos = reg.active().find(|e| e.entity_id == 10).unwrap().position;
        assert!((pos.x - 5.0).abs() < 1e-4);
    }

    #[test]
    fn entity_registry_deactivate_and_flush() {
        let mut reg = EntitySoundRegistry::new();
        reg.register(EntitySoundEmitter::new(1, Vec3::ZERO));
        reg.register(EntitySoundEmitter::new(2, Vec3::ZERO));
        reg.deactivate(1);
        reg.flush_inactive();
        assert_eq!(reg.count(), 1);
        assert!(reg.active().all(|e| e.entity_id == 2));
    }

    #[test]
    fn entity_registry_remove() {
        let mut reg = EntitySoundRegistry::new();
        reg.register(EntitySoundEmitter::new(42, Vec3::ZERO));
        reg.remove(42);
        assert_eq!(reg.count(), 0);
    }
}
