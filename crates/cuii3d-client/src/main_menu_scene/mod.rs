//! Main Menu 3D Scene Orchestrator
//!
//! Manages a sandboxed generative simulation used as a background for the main menu.
//! Implements timelapsed ticking and cinematic camera transitions.

use glam::{Vec3, Mat4, Quat, Vec2};
use cuii3d_gateway::config::GameSettings;
use cuii3d_gateway::world::{World, Entity};
use cuii3d_gateway::common::Transform;
use std::time::{Duration, Instant};

pub mod mesh_utils;

use crate::main_menu_scene::mesh_utils::{generate_plant_mesh, generate_terrain_mesh};
use cuii3d_render::{RenderContext, MeshRenderer};
use cuii3d_generative::LatticeGenerator;
use cuii3d_world::planting::l_system::LSystem;
use cuii3d_world::biome::BiomeGenerator;
use cuii3d_world::planting::library::get_species_for_biome;

pub struct CameraWaypoint {
    pub position: Vec3,
    pub target: Vec3,
    pub duration: f32,
}

pub struct MainMenuScene {
    pub settings: MainMenuSettings,
    pub camera_waypoints: Vec<CameraWaypoint>,
    current_waypoint_idx: usize,
    waypoint_start: Instant,
    pub current_camera_pos: Vec3,
    pub current_camera_target: Vec3,
    pub simulation_time: Duration,
    biome_gen: BiomeGenerator,
}

pub struct MainMenuSettings {
    pub speed: f32,
    pub combustion_enabled: bool,
    pub wildlife_enabled: bool,
    pub camera_fade_duration: f32,
    pub demo_seed: u64,
}

impl MainMenuScene {
    pub fn new(settings: &GameSettings) -> Self {
        let menu_settings = MainMenuSettings {
            speed: settings.main_menu_speed,
            combustion_enabled: settings.main_menu_combustion_enabled,
            wildlife_enabled: settings.main_menu_wildlife_enabled,
            camera_fade_duration: settings.main_menu_camera_fade_duration,
            demo_seed: settings.main_menu_demo_seed,
        };

        let waypoints = vec![
            CameraWaypoint {
                position: Vec3::new(100.0, 50.0, 100.0),
                target: Vec3::ZERO,
                duration: 10.0,
            },
            CameraWaypoint {
                position: Vec3::new(-100.0, 30.0, 50.0),
                target: Vec3::new(10.0, 0.0, 10.0),
                duration: 15.0,
            },
            CameraWaypoint {
                position: Vec3::new(0.0, 80.0, -100.0),
                target: Vec3::ZERO,
                duration: 12.0,
            },
        ];

        Self {
            settings: menu_settings,
            camera_waypoints: waypoints,
            current_waypoint_idx: 0,
            waypoint_start: Instant::now(),
            current_camera_pos: Vec3::new(100.0, 50.0, 100.0),
            current_camera_target: Vec3::ZERO,
            simulation_time: Duration::ZERO,
            biome_gen: BiomeGenerator::new(settings.main_menu_demo_seed),
        }
    }

    pub fn update(&mut self, dt: f32) {
        // 1. Timelapsed Simulation Ticking
        let effective_dt = dt * self.settings.speed;
        self.simulation_time += Duration::from_secs_f32(effective_dt);

        // 2. Cinematic Camera Sequencer
        if self.camera_waypoints.is_empty() {
            return;
        }

        let waypoint = &self.camera_waypoints[self.current_waypoint_idx];
        let elapsed = self.waypoint_start.elapsed().as_secs_f32();

        let t = (elapsed / waypoint.duration).min(1.0);
        
        // Smooth interpolation using smoothstep (Hermite-like)
        let smooth_t = t * t * (3.0 - 2.0 * t);
        
        self.current_camera_pos = self.current_camera_pos.lerp(waypoint.position, smooth_t);
        self.current_camera_target = self.current_camera_target.lerp(waypoint.target, smooth_t);

        if t >= 1.0 {
            self.waypoint_start = Instant::now();
            self.current_waypoint_idx = (self.current_waypoint_idx + 1) % self.camera_waypoints.len();
        }
    }

    pub fn get_view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.current_camera_pos, self.current_camera_target, Vec3::Y)
    }

    pub fn init_sandbox(&mut self, world: &mut World, context: &mut RenderContext, mesh_renderer: &mut MeshRenderer) {
        log::info!("[MainMenuScene] Initializing generative sandbox with seed {}", self.settings.demo_seed);
        
        // 1. Generate and add Terrain Mesh
        let terrain_mesh = generate_terrain_mesh(
            context,
            128,
            512.0,
            |pos| {
                // Use the engine's terrain math for the ground
                cuii3d_gateway::common::terrain_math::sample_generic(pos, self.settings.demo_seed, 0.005, 6) * 20.0
            }
        );
        let terrain_id = 0;
        mesh_renderer.add_mesh(terrain_id, terrain_mesh);

        let terrain_entity = world.spawn();
        world.insert(terrain_entity, Transform::default());
        world.insert(terrain_entity, cuii3d_render::RenderComponent {
            mesh_id: terrain_id,
            material_id: 0,
        });

        // Setup Materials for PBR
        // Borrowing from ShowcaseRenderer presets
        let terrain_mat = cuii3d_render::types::MeshMaterial {
            base_color: [0.3, 0.3, 0.35, 1.0],
            metallic_roughness: [1.0, 0.8, 0.0, 1.0],
            emissive: [0.0, 0.0, 0.0, 0.0],
            flags: [0, 0, 0, 0],
        };
        mesh_renderer.add_material(0, terrain_mat, &context.queue);

        // 2. Lattice Clusters (Crystals) - Simplified to spheres for now to fix compilation
        for i in 0..3 {
            let crystal_mesh = generate_terrain_mesh(context, 16, 10.0, |pos| {
                // Simple sphere-like heightmap
                let r = 1.0;
                let d = (pos.x * pos.x + pos.y * pos.y).sqrt();
                if d < r { (r * r - d * d).sqrt() } else { 0.0 }
            });
            let crystal_mesh_id = 10 + i as u32;
            mesh_renderer.add_mesh(crystal_mesh_id, crystal_mesh);

            let crystal_mat = match i {
                0 => cuii3d_render::types::MeshMaterial { // Gold
                    base_color: [1.0, 0.85, 0.57, 1.0],
                    metallic_roughness: [1.0, 0.15, 1.0, 1.0],
                    emissive: [0.0, 0.0, 0.0, 0.0],
                    flags: [0, 0, 0, 0],
                },
                1 => cuii3d_render::types::MeshMaterial { // Copper
                    base_color: [0.95, 0.64, 0.54, 1.0],
                    metallic_roughness: [1.0, 0.3, 0.9, 1.0],
                    emissive: [0.0, 0.0, 0.0, 0.0],
                    flags: [0, 0, 0, 0],
                },
                _ => cuii3d_render::types::MeshMaterial { // Cyan Emissive
                    base_color: [0.0, 1.0, 1.0, 1.0],
                    metallic_roughness: [1.0, 0.5, 0.0, 1.0],
                    emissive: [0.0, 2.0, 2.0, 0.0],
                    flags: [0, 0, 0, 0],
                },
            };
            mesh_renderer.add_material(10 + i as u32, crystal_mat, &context.queue);

            // Spawn a few crystals at random locations
            for _ in 0..10 {
                let pos = Vec2::new(
                    (self.settings.demo_seed as f32 * 0.1 * (i + 1) as f32).cos() * 100.0,
                    (self.settings.demo_seed as f32 * 0.1 * (i + 1) as f32).sin() * 100.0,
                );
                let ground_h = cuii3d_gateway::common::terrain_math::sample_generic(pos, self.settings.demo_seed, 0.005, 6) * 20.0;
                
                let e = world.spawn();
                world.insert(e, Transform {
                    position: Vec3::new(pos.x, ground_h, pos.y).into(),
                    ..Default::default()
                });
                world.insert(e, cuii3d_render::RenderComponent {
                    mesh_id: crystal_mesh_id,
                    material_id: 10 + i as u32,
                });
            }
        }

        // 3. Generate and add Plant Meshes for each species
        let biomes = [cuii3d_world::biome::BiomeType::Forest, cuii3d_world::biome::BiomeType::Desert, cuii3d_world::biome::BiomeType::Tundra];
        for (i, biome) in biomes.iter().enumerate() {
            let species = get_species_for_biome(*biome);
            let mut lsys = LSystem::new(&species.lsystem.axiom, species.lsystem.iterations, species.lsystem.angle, species.lsystem.length, species.lsystem.radius);
            
            // Generate plant growth and then mesh
            let growth = lsys.generate(&[]);
            let plant_mesh = generate_plant_mesh(context, &growth, species.lsystem.radius);
            
            let plant_mesh_id = (i + 1) as u32;
            mesh_renderer.add_mesh(plant_mesh_id, plant_mesh);

            let plant_mat = cuii3d_render::types::MeshMaterial {
                base_color: [0.1, 0.5, 0.1, 1.0], // Greenish
                metallic_roughness: [1.0, 0.9, 0.0, 1.0],
                emissive: [0.0, 0.0, 0.0, 0.0],
                flags: [0, 0, 0, 0],
            };
            mesh_renderer.add_material(plant_mesh_id, plant_mat, &context.queue);
        }

        // 4. Spawn plants based on biome
        let region_size = 100;
        let spacing = 15.0;
        let mut count = 0;

        for x in -region_size..region_size {
            for z in -region_size..region_size {
                let world_pos = glam::Vec2::new(x as f32 * spacing, z as f32 * spacing);
                
                // Query biome for this position
                let biome = self.biome_gen.query_biome(world_pos, 0.0);
                let species = get_species_for_biome(biome);
                
                // Sample ground height
                let ground_h = cuii3d_gateway::common::terrain_math::sample_generic(world_pos, self.settings.demo_seed, 0.005, 6) * 20.0;

                let e = world.spawn();
                let mut t = Transform::default();
                t.position = Vec3::new(world_pos.x, ground_h, world_pos.y).into();
                world.insert(e, t);
                
                // Map species to the mesh we created
                let mesh_id = match biome {
                    cuii3d_world::biome::BiomeType::Forest => 1,
                    cuii3d_world::biome::BiomeType::Desert => 2,
                    cuii3d_world::biome::BiomeType::Tundra => 3,
                    _ => 1,
                };

                world.insert(e, cuii3d_render::RenderComponent {
                    mesh_id,
                    material_id: mesh_id,
                });
                
                count += 1;
                if count > 800 { break; }
            }
            if count > 800 { break; }
        }

        // 5. Wildlife - Spawn a few representative animals
        if self.settings.wildlife_enabled {
            for i in 0..20 {
                let pos = Vec2::new(
                    (self.settings.demo_seed as f32 * 0.7 * (i + 1) as f32).cos() * 150.0,
                    (self.settings.demo_seed as f32 * 0.7 * (i + 1) as f32).sin() * 150.0,
                );
                let ground_h = cuii3d_gateway::common::terrain_math::sample_generic(pos, self.settings.demo_seed, 0.005, 6) * 20.0;
                
                let e = world.spawn();
                world.insert(e, Transform {
                    position: Vec3::new(pos.x, ground_h + 0.5, pos.y).into(),
                    ..Default::default()
                });
                world.insert(e, cuii3d_render::RenderComponent {
                    mesh_id: 20, // Assume a wildlife mesh exists or use a placeholder
                    material_id: 20,
                });
                
                let wildlife_mat = cuii3d_render::types::MeshMaterial {
                    base_color: [0.6, 0.4, 0.2, 1.0],
                    metallic_roughness: [1.0, 0.7, 0.1, 1.0],
                    emissive: [0.0, 0.0, 0.0, 0.0],
                    flags: [0, 0, 0, 0],
                };
                mesh_renderer.add_material(20, wildlife_mat, &context.queue);
            }
        }

        // 6. Combustion Ignition
        if self.settings.combustion_enabled {
            for i in 0..5 {
                let pos = Vec3::new(
                    (self.settings.demo_seed as f32 * 0.4 * (i + 1) as f32).cos() * 100.0,
                    0.0,
                    (self.settings.demo_seed as f32 * 0.4 * (i + 1) as f32).sin() * 100.0,
                );
                context.combustion_solver.ignite_at([pos.x, pos.y, pos.z], 1000.0);
                
                // Spawn a "fire" entity for visual cue
                let e = world.spawn();
                world.insert(e, Transform {
                    position: pos.into(),
                    ..Default::default()
                });
                world.insert(e, cuii3d_render::RenderComponent {
                    mesh_id: 30, // Fire placeholder
                    material_id: 30,
                });
                
                let fire_mat = cuii3d_render::types::MeshMaterial {
                    base_color: [1.0, 0.3, 0.0, 1.0],
                    metallic_roughness: [1.0, 0.5, 0.0, 1.0],
                    emissive: [2.0, 0.5, 0.0, 0.0],
                    flags: [0, 0, 0, 0],
                };
                mesh_renderer.add_material(30, fire_mat, &context.queue);
            }
        }
        
        log::info!("[MainMenuScene] Spawned {} generative plants, terrain, crystals, and wildlife", count);
    }
}
