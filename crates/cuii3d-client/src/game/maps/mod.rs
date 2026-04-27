//! Map system — 3 asymmetric maps with per-map dynamic lighting, IBL, and shadow cascades.
//!
//! Maps
//! ----
//! • `VanguardFacility`  — Stormguard industrial complex (grey steel, orange hazard, neon strips)
//! • `PhantomDistrict`   — Shadowtech neon-urban nightscape (deep indigo, cyan/magenta neon)
//! • `ArcaneNexus`       — Arcane crystalline cavern (teal crystal, violet glow, bioluminescence)
//!
//! Each map owns:
//! • `MapGeometry`   — axis-aligned bounds + named volumes (cover, hazard, objective zones)
//! • `LightingSetup` — IBL sky colour, shadow-cascade distances, dynamic accent lights
//! • `SpawnPointDef` — per-faction spawn clusters wired to `SpawnManager`

pub mod arcane;
pub mod phantom;
pub mod vanguard;

pub use arcane::ArcaneNexus;
pub use phantom::PhantomDistrict;
pub use vanguard::VanguardFacility;

use cuii3d_gateway::common::Faction;
use cuii3d_render::LightType;
use glam::Vec3;

// ─── MapId ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MapId {
    VanguardFacility,
    PhantomDistrict,
    ArcaneNexus,
}

impl MapId {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::VanguardFacility => "Vanguard Facility",
            Self::PhantomDistrict => "Phantom District",
            Self::ArcaneNexus => "Arcane Nexus",
        }
    }

    /// Instantiate the map and return a boxed `MapDef`.
    pub fn instantiate(self) -> Box<dyn MapDef> {
        match self {
            Self::VanguardFacility => Box::new(VanguardFacility::new()),
            Self::PhantomDistrict => Box::new(PhantomDistrict::new()),
            Self::ArcaneNexus => Box::new(ArcaneNexus::new()),
        }
    }
}

// ─── Named zone ───────────────────────────────────────────────────────────────

/// An axis-aligned volume with a semantic tag.
#[derive(Debug, Clone)]
pub struct MapZone {
    pub name: &'static str,
    pub kind: ZoneKind,
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneKind {
    Cover,
    Hazard,
    Objective,
    Spawn,
    HighGround,
}

impl MapZone {
    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }
}

// ─── Lighting ─────────────────────────────────────────────────────────────────

/// Per-map static lighting setup consumed by `LightManager` + PBR pipeline.
#[derive(Debug, Clone)]
pub struct LightingSetup {
    /// Sky/ambient colour for IBL diffuse.
    pub sky_color: Vec3,
    /// Sun/moon direction (normalised, pointing *toward* light).
    pub sun_direction: Vec3,
    /// Sun colour and intensity (rgb * intensity).
    pub sun_color: Vec3,
    pub sun_intensity: f32,
    /// Shadow cascade split distances in world-space.
    pub cascade_splits: [f32; 4],
    /// Accent point-lights baked into the map.
    pub accent_lights: Vec<AccentLight>,
    /// Fog start / end / colour.
    pub fog_start: f32,
    pub fog_end: f32,
    pub fog_color: Vec3,
    /// Whether the map uses emissive IBL (crystal glow, neon bloom).
    pub emissive_ibl: bool,
}

#[derive(Debug, Clone)]
pub struct AccentLight {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f32,
    pub radius: f32,
    pub kind: LightType,
    /// If > 0 the light flickers at this frequency (Hz).
    pub flicker_hz: f32,
}

impl AccentLight {
    pub fn point(position: Vec3, color: Vec3, intensity: f32, radius: f32) -> Self {
        Self {
            position,
            color,
            intensity,
            radius,
            kind: LightType::Point,
            flicker_hz: 0.0,
        }
    }
    pub fn flickering(mut self, hz: f32) -> Self {
        self.flicker_hz = hz;
        self
    }
}

// ─── Spawn cluster ────────────────────────────────────────────────────────────

/// One named spawn cluster: multiple candidate positions for a faction.
#[derive(Debug, Clone)]
pub struct SpawnCluster {
    pub faction: Faction,
    /// World-space spawn positions.  SpawnManager picks among these.
    pub positions: Vec<Vec3>,
    /// Forward direction a player faces when spawning (radians from +Z).
    pub facing_rad: f32,
}

// ─── MapDef trait ─────────────────────────────────────────────────────────────

pub trait MapDef: Send + Sync {
    fn id(&self) -> MapId;

    /// Approximate world-space bounding box.
    fn bounds_min(&self) -> Vec3;
    fn bounds_max(&self) -> Vec3;

    /// Named semantic zones (cover, hazards, objectives, …).
    fn zones(&self) -> &[MapZone];

    /// Static lighting parameters for this map.
    fn lighting(&self) -> &LightingSetup;

    /// Per-faction spawn clusters.
    fn spawn_clusters(&self) -> &[SpawnCluster];

    /// Tick — called each server/client frame.  Used for animated lights etc.
    fn tick(&mut self, dt: f32);

    /// Current accent-light state (may be animated).
    fn accent_light_states(&self) -> &[AccentLight];
}
