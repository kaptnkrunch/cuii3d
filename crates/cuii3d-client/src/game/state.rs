//! GameState — top-level game session state integrating all systems.

use cuii3d_ai::cellular_automata::system::CellularAutomataSystem;
use crate::game::factions::{Faction, FactionManager};
use crate::game::items::spawn::{ItemSpawnConfig, ItemSpawnSystem};
use crate::game::modes::chaos_events::ChaosEventManager;
use crate::game::modes::GameMode;
use crate::game::world::{DestructibleManager, DoorManager, VehicleManager};
use crate::world::TerrainManager;
use glam::Vec3;
use cuii3d_render::Transform;
use cuii3d_world::World;
use cuii3d_gateway::common::Player;
use std::sync::{Arc, Mutex};

pub struct GameState {
    pub world: Arc<Mutex<World>>,
    pub mode: Box<dyn GameMode>,
    pub factions: FactionManager,
    pub ca_system: Option<CellularAutomataSystem>,
    pub item_spawn: ItemSpawnSystem,
    pub destructibles: DestructibleManager,
    pub doors: DoorManager,
    pub vehicles: VehicleManager,
    pub terrain: TerrainManager,
    pub chaos_manager: Option<ChaosEventManager>,
    pub current_mode_name: String,
    pub tick: u64,
    pub seed: u32,
}

impl GameState {
    pub fn new(mode: Box<dyn GameMode>, mode_name: &str) -> Self {
        let chaos_manager = if mode_name.contains("Chaos") {
            Some(ChaosEventManager::new(Vec3::ZERO))
        } else {
            None
        };

        Self {
            world: Arc::new(Mutex::new(World::new())),
            mode,
            factions: FactionManager::default(),
            ca_system: None,
            item_spawn: ItemSpawnSystem::new(),
            destructibles: DestructibleManager::new(),
            doors: DoorManager::new(),
            vehicles: VehicleManager::new(),
            terrain: TerrainManager::new(),
            chaos_manager,
            current_mode_name: mode_name.to_string(),
            tick: 0,
            seed: 42,
        }
    }

    pub fn init_item_spawns(&mut self, spawn_clusters: &[(Vec3, Faction)]) {
        let config = if self.current_mode_name == "FreeForAll" {
            let mut c = ItemSpawnConfig::default();
            c.chaos_mode_multiplier = 0.4;
            c
        } else {
            ItemSpawnConfig::default()
        };

        self.item_spawn = ItemSpawnSystem::from_spawn_clusters(spawn_clusters, config);

        if self.current_mode_name == "FreeForAll" {
            self.item_spawn.set_chaos_mode(true);
        }

        log::info!(
            "[GameState] Initialized {} item spawn points",
            self.item_spawn.spawn_points().len()
        );
    }

    pub fn tick(&mut self, dt: f32) {
        self.tick += 1;

        if let Some(cm) = &mut self.chaos_manager {
            let world = self.world.lock().unwrap();
            let player_positions: Vec<(u64, Vec3)> = world
                .query2::<Player, Transform>()
                .iter()
                .map(|(_, (p, t))| (p.id as u64, Vec3::from(t.position)))
                .collect();
            cm.update(player_positions, dt);
        }
    }
}
