//! Arcane Nexus — Crystalline underground cavern.
//!
//! Layout: 180 × 100 m organic cavern with massive teal crystal spires,
//! levitating platforms, and a central nexus portal. Three faction entry
//! shafts descend from the surface; the cavern floor slopes toward the
//! central void (~8 m drop).  Crystal bridges connect the mid-tier.
//!
//! Palette: deep teal/purple rock, glowing teal crystal faces, violet
//! ambient mist, bioluminescent vein lines.
//! Lighting: zero natural light — pure emissive IBL from crystals + void glow.

use super::{AccentLight, LightingSetup, MapDef, MapId, MapZone, SpawnCluster, ZoneKind};
use cuii3d_gateway::common::Faction;
use glam::Vec3;

pub struct ArcaneNexus {
    lighting: LightingSetup,
    zones: Vec<MapZone>,
    spawn_clusters: Vec<SpawnCluster>,
    accent_states: Vec<AccentLight>,
    time: f32,
}

impl ArcaneNexus {
    pub fn new() -> Self {
        let lighting = LightingSetup {
            sky_color: Vec3::new(0.04, 0.06, 0.12),   // deep cavern dark
            sun_direction: Vec3::new(0.0, -1.0, 0.0), // straight down — void glow
            sun_color: Vec3::new(0.4, 0.9, 1.0),
            sun_intensity: 0.0, // no sun — pure emissive
            cascade_splits: [5.0, 15.0, 40.0, 100.0],
            fog_start: 15.0,
            fog_end: 80.0,
            fog_color: Vec3::new(0.05, 0.06, 0.14), // violet crystal mist
            emissive_ibl: true,
            accent_lights: vec![
                // ── Central Nexus void portal — pulsing teal/white ────────────
                AccentLight::point(
                    Vec3::new(0.0, -4.0, 0.0),
                    Vec3::new(0.3, 1.0, 0.9),
                    30.0,
                    45.0,
                )
                .flickering(0.4),
                // ── Crystal spire cluster A (north) ───────────────────────────
                AccentLight::point(
                    Vec3::new(-20.0, 8.0, 30.0),
                    Vec3::new(0.2, 0.9, 1.0),
                    12.0,
                    20.0,
                ),
                AccentLight::point(
                    Vec3::new(20.0, 8.0, 30.0),
                    Vec3::new(0.2, 0.9, 1.0),
                    12.0,
                    20.0,
                ),
                // ── Crystal spire cluster B (south) ───────────────────────────
                AccentLight::point(
                    Vec3::new(-20.0, 8.0, -30.0),
                    Vec3::new(0.5, 0.3, 1.0),
                    10.0,
                    18.0,
                ),
                AccentLight::point(
                    Vec3::new(20.0, 8.0, -30.0),
                    Vec3::new(0.5, 0.3, 1.0),
                    10.0,
                    18.0,
                ),
                // ── Levitating platform glows ─────────────────────────────────
                AccentLight::point(
                    Vec3::new(-35.0, 5.0, 0.0),
                    Vec3::new(0.1, 0.7, 1.0),
                    7.0,
                    14.0,
                )
                .flickering(1.1),
                AccentLight::point(
                    Vec3::new(35.0, 5.0, 0.0),
                    Vec3::new(0.1, 0.7, 1.0),
                    7.0,
                    14.0,
                )
                .flickering(0.9),
                AccentLight::point(
                    Vec3::new(0.0, 5.0, 40.0),
                    Vec3::new(0.6, 0.3, 1.0),
                    7.0,
                    14.0,
                )
                .flickering(1.5),
                AccentLight::point(
                    Vec3::new(0.0, 5.0, -40.0),
                    Vec3::new(0.6, 0.3, 1.0),
                    7.0,
                    14.0,
                ),
                // ── Entry shaft glows per faction ─────────────────────────────
                // Stormguard shaft — orange energy (tech meets crystal)
                AccentLight::point(
                    Vec3::new(-70.0, 2.0, 0.0),
                    Vec3::new(1.0, 0.55, 0.1),
                    6.0,
                    14.0,
                ),
                // Ironclad shaft — amber/gold
                AccentLight::point(
                    Vec3::new(70.0, 2.0, 0.0),
                    Vec3::new(1.0, 0.75, 0.2),
                    6.0,
                    14.0,
                ),
                // Shadowtech shaft — cold blue stealth
                AccentLight::point(
                    Vec3::new(0.0, 2.0, 65.0),
                    Vec3::new(0.3, 0.4, 1.0),
                    6.0,
                    14.0,
                ),
                // ── Bioluminescent vein strips ─────────────────────────────────
                AccentLight::point(
                    Vec3::new(-50.0, 0.0, -20.0),
                    Vec3::new(0.1, 1.0, 0.6),
                    4.0,
                    9.0,
                )
                .flickering(2.8),
                AccentLight::point(
                    Vec3::new(50.0, 0.0, -20.0),
                    Vec3::new(0.1, 1.0, 0.6),
                    4.0,
                    9.0,
                )
                .flickering(2.2),
                AccentLight::point(
                    Vec3::new(-50.0, 0.0, 20.0),
                    Vec3::new(0.7, 0.2, 1.0),
                    4.0,
                    9.0,
                ),
                AccentLight::point(
                    Vec3::new(50.0, 0.0, 20.0),
                    Vec3::new(0.7, 0.2, 1.0),
                    4.0,
                    9.0,
                )
                .flickering(1.8),
            ],
        };

        let zones = vec![
            // ── Spawn zones ──────────────────────────────────────────────────
            MapZone {
                name: "stormguard_shaft",
                kind: ZoneKind::Spawn,
                min: Vec3::new(-90.0, -4.0, -15.0),
                max: Vec3::new(-55.0, 12.0, 15.0),
            },
            MapZone {
                name: "ironclad_shaft",
                kind: ZoneKind::Spawn,
                min: Vec3::new(55.0, -4.0, -15.0),
                max: Vec3::new(90.0, 12.0, 15.0),
            },
            MapZone {
                name: "shadowtech_shaft",
                kind: ZoneKind::Spawn,
                min: Vec3::new(-15.0, -4.0, 45.0),
                max: Vec3::new(15.0, 12.0, 80.0),
            },
            // ── Objectives ───────────────────────────────────────────────────
            MapZone {
                name: "nexus_portal",
                kind: ZoneKind::Objective,
                min: Vec3::new(-15.0, -8.0, -15.0),
                max: Vec3::new(15.0, 4.0, 15.0),
            },
            MapZone {
                name: "north_crystal_hub",
                kind: ZoneKind::Objective,
                min: Vec3::new(-25.0, 0.0, 20.0),
                max: Vec3::new(25.0, 18.0, 45.0),
            },
            MapZone {
                name: "south_crystal_hub",
                kind: ZoneKind::Objective,
                min: Vec3::new(-25.0, 0.0, -45.0),
                max: Vec3::new(25.0, 18.0, -20.0),
            },
            // ── Levitating platforms (cover + high ground) ───────────────────
            MapZone {
                name: "platform_west",
                kind: ZoneKind::HighGround,
                min: Vec3::new(-42.0, 4.0, -6.0),
                max: Vec3::new(-28.0, 10.0, 6.0),
            },
            MapZone {
                name: "platform_east",
                kind: ZoneKind::HighGround,
                min: Vec3::new(28.0, 4.0, -6.0),
                max: Vec3::new(42.0, 10.0, 6.0),
            },
            MapZone {
                name: "platform_north",
                kind: ZoneKind::HighGround,
                min: Vec3::new(-6.0, 4.0, 28.0),
                max: Vec3::new(6.0, 10.0, 42.0),
            },
            MapZone {
                name: "platform_south",
                kind: ZoneKind::HighGround,
                min: Vec3::new(-6.0, 4.0, -42.0),
                max: Vec3::new(6.0, 10.0, -28.0),
            },
            // ── Crystal spire cover ───────────────────────────────────────────
            MapZone {
                name: "spire_cluster_a",
                kind: ZoneKind::Cover,
                min: Vec3::new(-30.0, 0.0, 15.0),
                max: Vec3::new(30.0, 25.0, 45.0),
            },
            MapZone {
                name: "spire_cluster_b",
                kind: ZoneKind::Cover,
                min: Vec3::new(-30.0, 0.0, -45.0),
                max: Vec3::new(30.0, 25.0, -15.0),
            },
            // ── Hazard — void drop ────────────────────────────────────────────
            MapZone {
                name: "void_ring",
                kind: ZoneKind::Hazard,
                min: Vec3::new(-20.0, -14.0, -20.0),
                max: Vec3::new(20.0, -6.0, 20.0),
            },
            MapZone {
                name: "unstable_bridge_w",
                kind: ZoneKind::Hazard,
                min: Vec3::new(-28.0, 3.0, -2.0),
                max: Vec3::new(-14.0, 5.0, 2.0),
            },
            MapZone {
                name: "unstable_bridge_e",
                kind: ZoneKind::Hazard,
                min: Vec3::new(14.0, 3.0, -2.0),
                max: Vec3::new(28.0, 5.0, 2.0),
            },
        ];

        let spawn_clusters = vec![
            SpawnCluster {
                faction: Faction::Stormguard,
                facing_rad: 0.0, // +Z → nexus
                positions: vec![
                    Vec3::new(-72.0, 2.0, -8.0),
                    Vec3::new(-75.0, 2.0, 0.0),
                    Vec3::new(-72.0, 2.0, 8.0),
                    Vec3::new(-68.0, 2.0, -5.0),
                    Vec3::new(-68.0, 2.0, 5.0),
                ],
            },
            SpawnCluster {
                faction: Faction::Ironclad,
                facing_rad: std::f32::consts::PI,
                positions: vec![
                    Vec3::new(72.0, 2.0, -8.0),
                    Vec3::new(75.0, 2.0, 0.0),
                    Vec3::new(72.0, 2.0, 8.0),
                    Vec3::new(68.0, 2.0, -5.0),
                    Vec3::new(68.0, 2.0, 5.0),
                ],
            },
            SpawnCluster {
                faction: Faction::Shadowtech,
                facing_rad: -std::f32::consts::FRAC_PI_2,
                positions: vec![
                    Vec3::new(-8.0, 2.0, 68.0),
                    Vec3::new(0.0, 2.0, 72.0),
                    Vec3::new(8.0, 2.0, 68.0),
                    Vec3::new(-5.0, 2.0, 65.0),
                    Vec3::new(5.0, 2.0, 65.0),
                ],
            },
            SpawnCluster {
                faction: Faction::TheLattice,
                facing_rad: std::f32::consts::FRAC_PI_2,
                positions: vec![
                    Vec3::new(0.0, 2.0, -70.0),
                    Vec3::new(-10.0, 2.0, -74.0),
                    Vec3::new(10.0, 2.0, -74.0),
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

impl MapDef for ArcaneNexus {
    fn id(&self) -> MapId {
        MapId::ArcaneNexus
    }
    fn bounds_min(&self) -> Vec3 {
        Vec3::new(-90.0, -16.0, -80.0)
    }
    fn bounds_max(&self) -> Vec3 {
        Vec3::new(90.0, 28.0, 80.0)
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
            let base = self.lighting.accent_lights[i].intensity;
            if light.flicker_hz > 0.0 {
                // Crystal pulse: smooth sine breathing
                let t = self.time * light.flicker_hz * std::f32::consts::TAU + i as f32 * 1.61;
                let breath = 1.0 + 0.22 * t.sin() + 0.06 * (t * 3.0).sin();
                light.intensity = base * breath;
            }
        }
        // Nexus portal (index 0) has an additional slower colour pulse
        let t = self.time * 0.25 * std::f32::consts::TAU;
        let pulse = (1.0 + t.sin()) * 0.5; // 0..1
        self.accent_states[0].color =
            Vec3::new(0.3 + 0.3 * pulse, 1.0 - 0.1 * pulse, 0.9 - 0.2 * pulse);
    }
}

impl Default for ArcaneNexus {
    fn default() -> Self {
        Self::new()
    }
}
