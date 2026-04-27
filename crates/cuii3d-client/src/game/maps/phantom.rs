//! Phantom District — Shadowtech neon-urban nightscape.
//!
//! Layout: 140 × 140 m dense city block grid: rooftops, fire-escape bridges,
//! underground transit tunnels, and a neon-lit plaza centrepiece.  Heavy
//! verticality: ground, mid-floor (6 m), rooftop (14 m), and skybridge (20 m) layers.
//!
//! Palette: deep indigo/near-black buildings, cyan and magenta neon, wet-asphalt reflections.
//! Lighting: near-black night sky (moon only), dense neon accent grid, heavy bloom.

use super::{AccentLight, LightingSetup, MapDef, MapId, MapZone, SpawnCluster, ZoneKind};
use cuii3d_gateway::common::Faction;
use glam::Vec3;

pub struct PhantomDistrict {
    lighting: LightingSetup,
    zones: Vec<MapZone>,
    spawn_clusters: Vec<SpawnCluster>,
    accent_states: Vec<AccentLight>,
    time: f32,
}

impl PhantomDistrict {
    pub fn new() -> Self {
        let lighting = LightingSetup {
            sky_color: Vec3::new(0.02, 0.02, 0.08), // near-black night
            sun_direction: Vec3::new(0.1, -0.95, 0.3).normalize(), // dim moon
            sun_color: Vec3::new(0.55, 0.60, 0.80),
            sun_intensity: 0.6,
            cascade_splits: [6.0, 18.0, 50.0, 120.0],
            fog_start: 20.0,
            fog_end: 90.0,
            fog_color: Vec3::new(0.04, 0.04, 0.12), // dark indigo smog
            emissive_ibl: true,                     // neon strips feed IBL
            accent_lights: vec![
                // ── Plaza centrepiece — large cyan ring ──────────────────────
                AccentLight::point(
                    Vec3::new(0.0, 6.0, 0.0),
                    Vec3::new(0.0, 0.9, 1.0),
                    22.0,
                    35.0,
                ),
                // ── Magenta neon columns (plaza perimeter) ───────────────────
                AccentLight::point(
                    Vec3::new(-18.0, 4.0, -18.0),
                    Vec3::new(1.0, 0.0, 0.7),
                    8.0,
                    14.0,
                )
                .flickering(1.3),
                AccentLight::point(
                    Vec3::new(18.0, 4.0, -18.0),
                    Vec3::new(1.0, 0.0, 0.7),
                    8.0,
                    14.0,
                ),
                AccentLight::point(
                    Vec3::new(-18.0, 4.0, 18.0),
                    Vec3::new(1.0, 0.0, 0.7),
                    8.0,
                    14.0,
                ),
                AccentLight::point(
                    Vec3::new(18.0, 4.0, 18.0),
                    Vec3::new(1.0, 0.0, 0.7),
                    8.0,
                    14.0,
                )
                .flickering(0.7),
                // ── Cyan rooftop strips ──────────────────────────────────────
                AccentLight::point(
                    Vec3::new(-45.0, 15.0, 0.0),
                    Vec3::new(0.0, 0.8, 1.0),
                    6.0,
                    18.0,
                ),
                AccentLight::point(
                    Vec3::new(45.0, 15.0, 0.0),
                    Vec3::new(0.0, 0.8, 1.0),
                    6.0,
                    18.0,
                ),
                AccentLight::point(
                    Vec3::new(0.0, 15.0, -45.0),
                    Vec3::new(0.0, 0.8, 1.0),
                    6.0,
                    18.0,
                ),
                AccentLight::point(
                    Vec3::new(0.0, 15.0, 45.0),
                    Vec3::new(0.0, 0.8, 1.0),
                    6.0,
                    18.0,
                ),
                // ── Underground transit — orange sodium lamps ─────────────────
                AccentLight::point(
                    Vec3::new(-20.0, -3.0, 0.0),
                    Vec3::new(1.0, 0.55, 0.1),
                    7.0,
                    15.0,
                )
                .flickering(3.2),
                AccentLight::point(
                    Vec3::new(20.0, -3.0, 0.0),
                    Vec3::new(1.0, 0.55, 0.1),
                    7.0,
                    15.0,
                ),
                AccentLight::point(
                    Vec3::new(0.0, -3.0, -20.0),
                    Vec3::new(1.0, 0.55, 0.1),
                    7.0,
                    15.0,
                ),
                // ── Shadowtech spawn — cold blue security lights ──────────────
                AccentLight::point(
                    Vec3::new(-60.0, 8.0, -60.0),
                    Vec3::new(0.3, 0.5, 1.0),
                    5.0,
                    12.0,
                ),
                // ── Stormguard spawn — amber floodlights ─────────────────────
                AccentLight::point(
                    Vec3::new(60.0, 8.0, 60.0),
                    Vec3::new(1.0, 0.7, 0.2),
                    5.0,
                    12.0,
                ),
                // ── Ironclad spawn — white industrial floods ──────────────────
                AccentLight::point(
                    Vec3::new(-60.0, 8.0, 60.0),
                    Vec3::new(0.9, 0.9, 0.9),
                    5.0,
                    12.0,
                ),
            ],
        };

        let zones = vec![
            // ── Spawn zones ──────────────────────────────────────────────────
            MapZone {
                name: "shadowtech_spawn",
                kind: ZoneKind::Spawn,
                min: Vec3::new(-80.0, 0.0, -80.0),
                max: Vec3::new(-45.0, 20.0, -45.0),
            },
            MapZone {
                name: "stormguard_spawn",
                kind: ZoneKind::Spawn,
                min: Vec3::new(45.0, 0.0, 45.0),
                max: Vec3::new(80.0, 20.0, 80.0),
            },
            MapZone {
                name: "ironclad_spawn",
                kind: ZoneKind::Spawn,
                min: Vec3::new(-80.0, 0.0, 45.0),
                max: Vec3::new(-45.0, 20.0, 80.0),
            },
            // ── Objectives ───────────────────────────────────────────────────
            MapZone {
                name: "neon_plaza",
                kind: ZoneKind::Objective,
                min: Vec3::new(-22.0, 0.0, -22.0),
                max: Vec3::new(22.0, 10.0, 22.0),
            },
            MapZone {
                name: "transit_hub",
                kind: ZoneKind::Objective,
                min: Vec3::new(-12.0, -5.0, -12.0),
                max: Vec3::new(12.0, 0.0, 12.0),
            },
            MapZone {
                name: "skybridge_center",
                kind: ZoneKind::Objective,
                min: Vec3::new(-6.0, 18.0, -30.0),
                max: Vec3::new(6.0, 24.0, 30.0),
            },
            // ── Cover ─────────────────────────────────────────────────────────
            MapZone {
                name: "alley_west",
                kind: ZoneKind::Cover,
                min: Vec3::new(-40.0, 0.0, -8.0),
                max: Vec3::new(-22.0, 14.0, 8.0),
            },
            MapZone {
                name: "alley_east",
                kind: ZoneKind::Cover,
                min: Vec3::new(22.0, 0.0, -8.0),
                max: Vec3::new(40.0, 14.0, 8.0),
            },
            MapZone {
                name: "rooftop_nw",
                kind: ZoneKind::Cover,
                min: Vec3::new(-50.0, 12.0, -50.0),
                max: Vec3::new(-28.0, 20.0, -28.0),
            },
            MapZone {
                name: "rooftop_se",
                kind: ZoneKind::Cover,
                min: Vec3::new(28.0, 12.0, 28.0),
                max: Vec3::new(50.0, 20.0, 50.0),
            },
            // ── Hazard ────────────────────────────────────────────────────────
            MapZone {
                name: "electrified_rail",
                kind: ZoneKind::Hazard,
                min: Vec3::new(-6.0, -6.0, -30.0),
                max: Vec3::new(6.0, -4.0, 30.0),
            },
            MapZone {
                name: "rooftop_edge_n",
                kind: ZoneKind::Hazard,
                min: Vec3::new(-70.0, 13.0, -72.0),
                max: Vec3::new(70.0, 20.0, -68.0),
            },
            // ── High ground ───────────────────────────────────────────────────
            MapZone {
                name: "skybridge",
                kind: ZoneKind::HighGround,
                min: Vec3::new(-8.0, 19.0, -35.0),
                max: Vec3::new(8.0, 25.0, 35.0),
            },
            MapZone {
                name: "rooftop_main",
                kind: ZoneKind::HighGround,
                min: Vec3::new(-65.0, 13.0, -65.0),
                max: Vec3::new(65.0, 22.0, 65.0),
            },
        ];

        let spawn_clusters = vec![
            SpawnCluster {
                faction: Faction::Shadowtech,
                facing_rad: std::f32::consts::FRAC_PI_4, // toward plaza (+X+Z diagonal)
                positions: vec![
                    Vec3::new(-65.0, 2.0, -65.0),
                    Vec3::new(-60.0, 2.0, -68.0),
                    Vec3::new(-68.0, 2.0, -60.0),
                    Vec3::new(-62.0, 14.0, -62.0), // rooftop
                    Vec3::new(-58.0, 14.0, -58.0),
                ],
            },
            SpawnCluster {
                faction: Faction::Stormguard,
                facing_rad: -3.0 * std::f32::consts::FRAC_PI_4, // toward plaza
                positions: vec![
                    Vec3::new(65.0, 2.0, 65.0),
                    Vec3::new(60.0, 2.0, 68.0),
                    Vec3::new(68.0, 2.0, 60.0),
                    Vec3::new(62.0, 14.0, 62.0),
                    Vec3::new(58.0, 14.0, 58.0),
                ],
            },
            SpawnCluster {
                faction: Faction::Ironclad,
                facing_rad: -std::f32::consts::FRAC_PI_4, // toward plaza (+X-Z)
                positions: vec![
                    Vec3::new(-65.0, 2.0, 65.0),
                    Vec3::new(-60.0, 2.0, 68.0),
                    Vec3::new(-68.0, 2.0, 60.0),
                    Vec3::new(-62.0, 14.0, 62.0),
                    Vec3::new(-58.0, 14.0, 58.0),
                ],
            },
            SpawnCluster {
                faction: Faction::TheLattice,
                facing_rad: std::f32::consts::PI,
                positions: vec![
                    Vec3::new(65.0, 2.0, -65.0),
                    Vec3::new(70.0, 2.0, -70.0),
                    Vec3::new(60.0, 2.0, -70.0),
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

impl MapDef for PhantomDistrict {
    fn id(&self) -> MapId {
        MapId::PhantomDistrict
    }
    fn bounds_min(&self) -> Vec3 {
        Vec3::new(-80.0, -8.0, -80.0)
    }
    fn bounds_max(&self) -> Vec3 {
        Vec3::new(80.0, 26.0, 80.0)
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
        for (i, light) in self.accent_states.iter_mut().enumerate() {
            if light.flicker_hz > 0.0 {
                let base = self.lighting.accent_lights[i].intensity;
                // Neon flicker: mostly on, brief dark pulses
                let t = self.time * light.flicker_hz * std::f32::consts::TAU + i as f32 * 2.3;
                let flicker = if t.sin() > 0.85 {
                    0.3
                } else {
                    1.0 + 0.12 * (t * 1.7).sin()
                };
                light.intensity = base * flicker;
            }
        }
    }
}

impl Default for PhantomDistrict {
    fn default() -> Self {
        Self::new()
    }
}
