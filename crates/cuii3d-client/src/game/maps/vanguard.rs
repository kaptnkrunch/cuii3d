//! Vanguard Facility — Stormguard industrial complex.
//!
//! Layout: 160 × 80 m rectangular grid of steel catwalks, blast-furnace towers,
//! conveyor corridors, and a central reactor silo.  High vertical play with gantry
//! rails bridging the three faction spawn zones.
//!
//! Palette: desaturated steel, orange hazard panels, white arc-lamp strips.
//! Lighting: harsh directional arc-lamp sun, orange/white accent strips, smoke fog.

use super::{AccentLight, LightingSetup, MapDef, MapId, MapZone, SpawnCluster, ZoneKind};
use cuii3d_gateway::common::Faction;
use glam::Vec3;

pub struct VanguardFacility {
    lighting: LightingSetup,
    zones: Vec<MapZone>,
    spawn_clusters: Vec<SpawnCluster>,
    /// Animated lights (flickering arc-lamps).
    accent_states: Vec<AccentLight>,
    time: f32,
}

impl VanguardFacility {
    pub fn new() -> Self {
        let lighting = LightingSetup {
            sky_color: Vec3::new(0.55, 0.52, 0.48), // warm industrial haze
            sun_direction: Vec3::new(-0.4, -0.8, 0.2).normalize(),
            sun_color: Vec3::new(1.0, 0.88, 0.72),
            sun_intensity: 6.5,
            cascade_splits: [8.0, 24.0, 64.0, 160.0],
            fog_start: 40.0,
            fog_end: 130.0,
            fog_color: Vec3::new(0.40, 0.35, 0.28), // sooty smoke
            emissive_ibl: false,
            accent_lights: vec![
                // Central reactor core — pulsing orange
                AccentLight::point(
                    Vec3::new(0.0, 12.0, 0.0),
                    Vec3::new(1.0, 0.45, 0.05),
                    18.0,
                    28.0,
                )
                .flickering(0.8),
                // Stormguard spawn arc-lamp bank
                AccentLight::point(
                    Vec3::new(-60.0, 8.0, 0.0),
                    Vec3::new(1.0, 0.92, 0.80),
                    10.0,
                    20.0,
                ),
                // Ironclad spawn arc-lamp
                AccentLight::point(
                    Vec3::new(60.0, 8.0, 0.0),
                    Vec3::new(1.0, 0.92, 0.80),
                    10.0,
                    20.0,
                ),
                // Shadowtech spawn — dimmer, greenish strip-light
                AccentLight::point(
                    Vec3::new(0.0, 4.0, 55.0),
                    Vec3::new(0.6, 0.9, 0.55),
                    6.0,
                    14.0,
                )
                .flickering(2.1),
                // Catwalk danger strips (west / east)
                AccentLight::point(
                    Vec3::new(-30.0, 5.0, 0.0),
                    Vec3::new(1.0, 0.3, 0.0),
                    4.0,
                    10.0,
                ),
                AccentLight::point(
                    Vec3::new(30.0, 5.0, 0.0),
                    Vec3::new(1.0, 0.3, 0.0),
                    4.0,
                    10.0,
                ),
                // Conveyor hazard (south corridor)
                AccentLight::point(
                    Vec3::new(0.0, 2.0, -35.0),
                    Vec3::new(1.0, 0.15, 0.0),
                    8.0,
                    16.0,
                )
                .flickering(4.0),
            ],
        };

        let zones = vec![
            // ── Spawn zones ──────────────────────────────────────────────────
            MapZone {
                name: "stormguard_spawn",
                kind: ZoneKind::Spawn,
                min: Vec3::new(-80.0, 0.0, -20.0),
                max: Vec3::new(-45.0, 15.0, 20.0),
            },
            MapZone {
                name: "ironclad_spawn",
                kind: ZoneKind::Spawn,
                min: Vec3::new(45.0, 0.0, -20.0),
                max: Vec3::new(80.0, 15.0, 20.0),
            },
            MapZone {
                name: "shadowtech_spawn",
                kind: ZoneKind::Spawn,
                min: Vec3::new(-20.0, 0.0, 35.0),
                max: Vec3::new(20.0, 15.0, 70.0),
            },
            // ── Objectives ───────────────────────────────────────────────────
            MapZone {
                name: "reactor_core",
                kind: ZoneKind::Objective,
                min: Vec3::new(-12.0, 0.0, -12.0),
                max: Vec3::new(12.0, 18.0, 12.0),
            },
            MapZone {
                name: "west_control",
                kind: ZoneKind::Objective,
                min: Vec3::new(-35.0, 0.0, -8.0),
                max: Vec3::new(-20.0, 8.0, 8.0),
            },
            MapZone {
                name: "east_control",
                kind: ZoneKind::Objective,
                min: Vec3::new(20.0, 0.0, -8.0),
                max: Vec3::new(35.0, 8.0, 8.0),
            },
            // ── Cover volumes ─────────────────────────────────────────────────
            MapZone {
                name: "furnace_towers_w",
                kind: ZoneKind::Cover,
                min: Vec3::new(-55.0, 0.0, -15.0),
                max: Vec3::new(-38.0, 20.0, 15.0),
            },
            MapZone {
                name: "furnace_towers_e",
                kind: ZoneKind::Cover,
                min: Vec3::new(38.0, 0.0, -15.0),
                max: Vec3::new(55.0, 20.0, 15.0),
            },
            MapZone {
                name: "conveyor_south",
                kind: ZoneKind::Cover,
                min: Vec3::new(-18.0, 0.0, -45.0),
                max: Vec3::new(18.0, 4.0, -20.0),
            },
            // ── Hazards ───────────────────────────────────────────────────────
            MapZone {
                name: "molten_floor_w",
                kind: ZoneKind::Hazard,
                min: Vec3::new(-22.0, 0.0, -5.0),
                max: Vec3::new(-14.0, 1.0, 5.0),
            },
            MapZone {
                name: "molten_floor_e",
                kind: ZoneKind::Hazard,
                min: Vec3::new(14.0, 0.0, -5.0),
                max: Vec3::new(22.0, 1.0, 5.0),
            },
            MapZone {
                name: "conveyor_hazard",
                kind: ZoneKind::Hazard,
                min: Vec3::new(-8.0, 0.0, -38.0),
                max: Vec3::new(8.0, 2.0, -28.0),
            },
            // ── High ground ───────────────────────────────────────────────────
            MapZone {
                name: "gantry_upper",
                kind: ZoneKind::HighGround,
                min: Vec3::new(-40.0, 10.0, -6.0),
                max: Vec3::new(40.0, 18.0, 6.0),
            },
        ];

        let spawn_clusters = vec![
            SpawnCluster {
                faction: Faction::Stormguard,
                facing_rad: 0.0, // face +Z (toward centre)
                positions: vec![
                    Vec3::new(-62.0, 2.0, -8.0),
                    Vec3::new(-65.0, 2.0, 0.0),
                    Vec3::new(-62.0, 2.0, 8.0),
                    Vec3::new(-58.0, 2.0, -5.0),
                    Vec3::new(-58.0, 2.0, 5.0),
                ],
            },
            SpawnCluster {
                faction: Faction::Ironclad,
                facing_rad: std::f32::consts::PI, // face -Z
                positions: vec![
                    Vec3::new(62.0, 2.0, -8.0),
                    Vec3::new(65.0, 2.0, 0.0),
                    Vec3::new(62.0, 2.0, 8.0),
                    Vec3::new(58.0, 2.0, -5.0),
                    Vec3::new(58.0, 2.0, 5.0),
                ],
            },
            SpawnCluster {
                faction: Faction::Shadowtech,
                facing_rad: -std::f32::consts::FRAC_PI_2, // face -X (toward centre)
                positions: vec![
                    Vec3::new(-8.0, 2.0, 58.0),
                    Vec3::new(0.0, 2.0, 62.0),
                    Vec3::new(8.0, 2.0, 58.0),
                    Vec3::new(-5.0, 2.0, 55.0),
                    Vec3::new(5.0, 2.0, 55.0),
                ],
            },
            // Lattice NPC spawns — elevated catwalk overrun entry
            SpawnCluster {
                faction: Faction::TheLattice,
                facing_rad: std::f32::consts::PI,
                positions: vec![
                    Vec3::new(0.0, 14.0, -75.0),
                    Vec3::new(-10.0, 14.0, -78.0),
                    Vec3::new(10.0, 14.0, -78.0),
                ],
            },
        ];

        let accent_states = lighting.accent_lights.clone();

        Self {
            lighting,
            zones,
            spawn_clusters,
            accent_states,
            time: 0.0,
        }
    }
}

impl MapDef for VanguardFacility {
    fn id(&self) -> MapId {
        MapId::VanguardFacility
    }
    fn bounds_min(&self) -> Vec3 {
        Vec3::new(-80.0, -2.0, -80.0)
    }
    fn bounds_max(&self) -> Vec3 {
        Vec3::new(80.0, 24.0, 70.0)
    }
    fn zones(&self) -> &[MapZone] {
        &self.zones
    }
    fn lighting(&self) -> &LightingSetup {
        &self.lighting
    }
    fn spawn_clusters(&self) -> &[SpawnCluster] {
        &self.spawn_clusters
    }
    fn accent_light_states(&self) -> &[AccentLight] {
        &self.accent_states
    }

    fn tick(&mut self, dt: f32) {
        self.time += dt;
        // Animate flickering lights — modulate intensity with perlin-like sum of sines
        for (i, light) in self.accent_states.iter_mut().enumerate() {
            if light.flicker_hz > 0.0 {
                let phase =
                    (self.time * light.flicker_hz * std::f32::consts::TAU + i as f32 * 1.37).sin();
                let phase2 = (self.time * light.flicker_hz * 2.3 + i as f32 * 0.91).sin();
                let flicker = 1.0 + 0.18 * phase + 0.07 * phase2;
                light.intensity = self.lighting.accent_lights[i].intensity * flicker;
            }
        }
    }
}

impl Default for VanguardFacility {
    fn default() -> Self {
        Self::new()
    }
}
