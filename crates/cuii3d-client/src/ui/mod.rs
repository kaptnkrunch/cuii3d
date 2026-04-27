//! ImGui integration for Editor, Debug View, and Entity Spawner
//! Compatible with imgui 0.12 API

pub mod dev_console;
pub mod display_settings;
pub mod hud;
pub mod lobby;
pub mod main_menu;
pub mod minimap;
pub mod modding_ui;
pub mod post_process_debug;
pub mod server_ui;
pub mod style;

pub use dev_console::{DevConsole, DevConsoleParams};
pub use display_settings::DisplaySettingsWindow;
pub use hud::{Hud, KillEntry, KillFeed, PlayerScore, Scoreboard};
pub use lobby::MultiplayerLobby;
pub use main_menu::MainMenu;
pub use minimap::{Minimap, MinimapBlip, ObjectiveKind, ObjectiveMarker, ObjectiveMarkerHud};
pub use modding_ui::ModdingManager;
pub use server_ui::ServerUI;

use cuii3d_render::Transform;
use cuii3d_world::Entity;
use cuii3d_world::World;
use imgui::Context;
use std::collections::HashMap;

pub fn overlay_window<F>(ui: &imgui::Ui, name: &str, pos: [f32; 2], size: [f32; 2], bg_alpha: f32, f: F)
where
    F: FnOnce(),
{
    ui.window(name)
        .position(pos, imgui::Condition::Always)
        .size(size, imgui::Condition::Always)
        .flags(imgui::WindowFlags::NO_DECORATION | imgui::WindowFlags::NO_INPUTS)
        .bg_alpha(bg_alpha)
        .build(f);
}

pub struct ImGuiConfig {
    pub font_size: f32,
    pub scale: f32,
}

impl Default for ImGuiConfig {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            scale: 1.0,
        }
    }
}

pub struct ImGuiContext {
    pub context: imgui::Context,
    pub config: ImGuiConfig,
}

impl ImGuiContext {
    pub fn new() -> Self {
        Self {
            context: imgui::Context::create(),
            config: ImGuiConfig::default(),
        }
    }

    pub fn context_mut(&mut self) -> &mut imgui::Context {
        &mut self.context
    }

    pub fn context(&self) -> &imgui::Context {
        &self.context
    }

    pub fn new_frame(&mut self, _dt: f32) -> &mut imgui::Ui {
        self.context.new_frame()
    }

    pub fn render(&mut self) -> &imgui::DrawData {
        self.context.render()
    }

    pub fn show_entity_editor(&self, ui: &imgui::Ui, world: &mut World, entity: Entity) {
        ui.window("Entity Editor").build(|| {
            ui.spacing();
            ui.text_colored([0.7, 0.7, 0.7, 1.0], "CORE");
            if let Some(transform) = world.get_mut::<Transform>(entity) {
                if ui.tree_node("Transform").is_some() {
                    let mut pos = [
                        transform.position[0],
                        transform.position[1],
                        transform.position[2],
                    ];
                    if ui.input_float3("Position", &mut pos).build() {
                        transform.position = glam::Vec3::new(pos[0], pos[1], pos[2]).into();
                    }
                    let rotation_quat = glam::Quat::from_array(transform.rotation);
                    let mut rot = [
                        rotation_quat.to_euler(glam::EulerRot::XYZ).0,
                        rotation_quat.to_euler(glam::EulerRot::XYZ).1,
                        rotation_quat.to_euler(glam::EulerRot::XYZ).2,
                    ];
                    if ui.input_float3("Rotation", &mut rot).build() {
                        transform.rotation = glam::Quat::from_euler(
                            glam::EulerRot::XYZ,
                            rot[0],
                            rot[1],
                            rot[2],
                        ).into();
                    }
                    let mut scl = [transform.scale[0], transform.scale[1], transform.scale[2]];
                    if ui.input_float3("Scale", &mut scl).build() {
                        transform.scale = glam::Vec3::new(scl[0], scl[1], scl[2]).into();
                    }
                    if ui.button("Reset to Default") {
                        *transform = Transform::default();
                    }
                }
            }

            ui.spacing();
            ui.text_colored([0.7, 0.7, 0.7, 1.0], "PHYSICS");
            // Physics components would go here
            ui.text_disabled("No physics components found.");

            ui.spacing();
            ui.text_colored([0.7, 0.7, 0.7, 1.0], "RENDERING");
            // Render components would go here
            ui.text_disabled("No render components found.");

            ui.separator();
            ui.spacing();

            let _copper =
                ui.push_style_color(imgui::StyleColor::Button, [0.7, 0.4, 0.2, 1.0]);
            let _copper_hover =
                ui.push_style_color(imgui::StyleColor::ButtonHovered, [0.8, 0.5, 0.3, 1.0]);
            if ui.button("Delete Entity") {
                world.despawn(entity);
            }
        });
    }

    pub fn show_debug_overlay(&self, ui: &imgui::Ui, fps: f32, entity_count: usize) {
        ui.window("Debug")
            .position([10.0, 10.0], imgui::Condition::Always)
            .size([200.0, 100.0], imgui::Condition::Always)
            .bg_alpha(0.5)
            .build(|| {
                ui.text(&format!("FPS: {:.1}", fps));
                ui.text(&format!("Entities: {}", entity_count));
                ui.separator();
                ui.text("Press ~ to toggle console");
            });
    }
}

impl Default for ImGuiContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Entity type for spawning
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityType {
    Cube,
    Sphere,
    Capsule,
    Cylinder,
    Cone,
    Plane,
    PointLight,
    Camera,
    Custom,
}

/// Component to track entity type for UI purposes
pub struct EntityTypeComponent(pub EntityType);

impl EntityType {
    pub fn name(&self) -> &'static str {
        match self {
            EntityType::Cube => "Cube",
            EntityType::Sphere => "Sphere",
            EntityType::Capsule => "Capsule",
            EntityType::Cylinder => "Cylinder",
            EntityType::Cone => "Cone",
            EntityType::Plane => "Plane",
            EntityType::PointLight => "Point Light",
            EntityType::Camera => "Camera",
            EntityType::Custom => "Custom Mesh",
        }
    }
}

/// Spawn pattern for multiple entities
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnPattern {
    Single,
    Grid,
    Circle,
    Random,
    Line,
}

impl SpawnPattern {
    pub fn name(&self) -> &'static str {
        match self {
            SpawnPattern::Single => "Single",
            SpawnPattern::Grid => "Grid",
            SpawnPattern::Circle => "Circle",
            SpawnPattern::Random => "Random",
            SpawnPattern::Line => "Line",
        }
    }
}

/// Spawn preset with predefined settings
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnPreset {
    pub name: String,
    pub entity_type: EntityType,
    pub position: glam::Vec3,
    pub scale: glam::Vec3,
    pub count: u32,
    pub pattern: SpawnPattern,
}

/// Component flags for entity spawning
#[derive(Debug, Clone)]
pub struct SpawnComponents {
    pub transform: bool,
    pub velocity: bool,
    pub network_sync: bool,
    pub physics_body: bool,
    pub collider: bool,
    pub light: bool,
    pub audio_source: bool,
}

impl Default for SpawnComponents {
    fn default() -> Self {
        Self {
            transform: true,
            velocity: false,
            network_sync: false,
            physics_body: false,
            collider: false,
            light: false,
            audio_source: false,
        }
    }
}

/// Entity editor for scene composition
pub struct EntityEditor {
    selected_entity: Option<Entity>,
    spawn_position: glam::Vec3,
    spawn_rotation: glam::Vec3,
    spawn_scale: glam::Vec3,
    selected_type: EntityType,
    spawn_count: u32,
    spawn_pattern: SpawnPattern,
    grid_size: u32,
    grid_spacing: f32,
    circle_radius: f32,
    random_range: f32,
    components: SpawnComponents,
    presets: Vec<SpawnPreset>,
    recent_spawns: Vec<Entity>,
    last_spawn_count: u32,
}

impl EntityEditor {
    pub fn new() -> Self {
        Self::with_components(SpawnComponents::default())
    }

    pub fn with_components(components: SpawnComponents) -> Self {
        Self::with(components, Vec::new())
    }

    pub fn components(&self) -> &SpawnComponents {
        &self.components
    }

    pub fn components_mut(&mut self) -> &mut SpawnComponents {
        &mut self.components
    }

    pub fn with(_components: SpawnComponents, mut presets: Vec<SpawnPreset>) -> Self {
        presets.push(SpawnPreset {
            name: "Grid of Cubes".to_string(),
            entity_type: EntityType::Cube,
            position: glam::Vec3::ZERO,
            scale: glam::Vec3::ONE,
            count: 25,
            pattern: SpawnPattern::Grid,
        });

        Self {
            selected_entity: None,
            spawn_position: glam::Vec3::ZERO,
            spawn_rotation: glam::Vec3::ZERO,
            spawn_scale: glam::Vec3::ONE,
            selected_type: EntityType::Cube,
            spawn_count: 1,
            spawn_pattern: SpawnPattern::Single,
            grid_size: 5,
            grid_spacing: 2.0,
            circle_radius: 5.0,
            random_range: 10.0,
            components: SpawnComponents::default(),
            presets,
            recent_spawns: Vec::new(),
            last_spawn_count: 0,
        }
    }

    pub fn show_spawner(
        &mut self,
        ui: &imgui::Ui,
        world: &mut World,
        camera_pos: glam::Vec3,
    ) -> Vec<Entity> {
        let mut spawned = Vec::new();

        ui.window("Entity Spawner")
            .position([620.0, 20.0], imgui::Condition::FirstUseEver)
            .size([350.0, 600.0], imgui::Condition::FirstUseEver)
            .build(|| {
                ui.text("Entity Blueprint");
                ui.separator();

                let types = [
                    EntityType::Cube,
                    EntityType::Sphere,
                    EntityType::Capsule,
                    EntityType::Cylinder,
                    EntityType::Cone,
                    EntityType::Plane,
                    EntityType::PointLight,
                    EntityType::Camera,
                    EntityType::Custom,
                ];

                ui.columns(3, "type_grid", true);
                for &entity_type in &types {
                    let selected = self.selected_type == entity_type;
                    if selected {
                        let _token =
                            ui.push_style_color(imgui::StyleColor::Button, [0.0, 0.8, 0.8, 1.0]);
                    }
                    if ui.button(entity_type.name()) {
                        self.selected_type = entity_type;
                    }
                     if (types.iter().position(|&t| t == entity_type).unwrap_or(0) + 1) % 3 == 0 {
                        ui.next_column();
                    }
                }
                ui.columns(1, "", false);

                ui.spacing();
                ui.text("Placement");
                ui.separator();

                let mut pos = [
                    self.spawn_position.x,
                    self.spawn_position.y,
                    self.spawn_position.z,
                ];
                ui.input_float3("Position", &mut pos).build();
                self.spawn_position = glam::Vec3::new(pos[0], pos[1], pos[2]);

                if ui.button("Set to Camera Position") {
                    self.spawn_position = camera_pos;
                }

                let mut rot = [
                    self.spawn_rotation.x,
                    self.spawn_rotation.y,
                    self.spawn_rotation.z,
                ];
                ui.input_float3("Rotation", &mut rot).build();
                self.spawn_rotation = glam::Vec3::new(rot[0], rot[1], rot[2]);

                let mut scl = [self.spawn_scale.x, self.spawn_scale.y, self.spawn_scale.z];
                ui.input_float3("Scale", &mut scl).build();
                self.spawn_scale = glam::Vec3::new(scl[0], scl[1], scl[2]);

                ui.spacing();
                ui.text("Presets");
                ui.separator();

                ui.columns(2, "preset_grid", true);
                for (i, preset) in self.presets.iter().enumerate() {
                    if ui.button(&preset.name) {
                        self.selected_type = preset.entity_type;
                        self.spawn_position = preset.position;
                        self.spawn_scale = preset.scale;
                        self.spawn_count = preset.count;
                        self.spawn_pattern = preset.pattern;
                    }
                    if (i + 1) % 2 == 0 {
                        ui.next_column();
                    }
                }
                ui.columns(1, "", false);

                ui.separator();
                ui.spacing();

                let button_label = if self.spawn_count > 1 {
                    format!("Spawn {} {}", self.spawn_count, self.selected_type.name())
                } else {
                    format!("Spawn {}", self.selected_type.name())
                };

                {
                    let _c = ui.push_style_color(imgui::StyleColor::Button, [0.2, 0.8, 0.3, 1.0]);
                    let _h =
                        ui.push_style_color(imgui::StyleColor::ButtonHovered, [0.3, 1.0, 0.4, 1.0]);
                    if ui.button(&button_label) {
                        spawned = self.spawn_entities(world);
                    }
                }
            });

        if !spawned.is_empty() {
            self.last_spawn_count = spawned.len() as u32;
            for &entity in &spawned {
                if self.recent_spawns.len() >= 10 {
                    self.recent_spawns.remove(0);
                }
                self.recent_spawns.push(entity);
            }
        }
        spawned
    }

    fn spawn_entities(&mut self, world: &mut World) -> Vec<Entity> {
        match self.spawn_pattern {
            SpawnPattern::Single => self.spawn_single(world).into_iter().collect(),
            SpawnPattern::Grid => self.spawn_grid(world),
            SpawnPattern::Circle => self.spawn_circle(world),
            SpawnPattern::Random => self.spawn_random(world),
            SpawnPattern::Line => self.spawn_line(world),
        }
    }

    fn spawn_single(&self, world: &mut World) -> Option<Entity> {
        let entity = world.spawn();
        let rotation = glam::Quat::from_euler(
            glam::EulerRot::XYZ,
            self.spawn_rotation.x,
            self.spawn_rotation.y,
            self.spawn_rotation.z,
        );
        let mut transform = Transform::default();
        transform.position = self.spawn_position.into();
        transform.rotation = rotation.into();
        transform.scale = self.spawn_scale.into();
        world.insert(entity, transform);
        world.insert(entity, EntityTypeComponent(self.selected_type));
        Some(entity)
    }

    fn spawn_grid(&self, world: &mut World) -> Vec<Entity> {
        let mut spawned = Vec::new();
        let half = (self.grid_size as i32) / 2;
        for z in 0..self.grid_size {
            for x in 0..self.grid_size {
                let offset = glam::Vec3::new(
                    (x as f32 - half as f32) * self.grid_spacing,
                    0.0,
                    (z as f32 - half as f32) * self.grid_spacing,
                );
                let entity = world.spawn();
                let mut t = Transform::default();
                t.position = (self.spawn_position + offset).into();
                t.scale = self.spawn_scale.into();
                world.insert(entity, t);
                world.insert(entity, EntityTypeComponent(self.selected_type));
                spawned.push(entity);
            }
        }
        spawned
    }

    fn spawn_circle(&self, world: &mut World) -> Vec<Entity> {
        let mut spawned = Vec::new();
        let count = self.spawn_count as f32;
        for i in 0..self.spawn_count {
            let angle = (i as f32 / count) * std::f32::consts::TAU;
            let offset = glam::Vec3::new(
                angle.cos() * self.circle_radius,
                0.0,
                angle.sin() * self.circle_radius,
            );
            let entity = world.spawn();
            let mut t = Transform::default();
            t.position = (self.spawn_position + offset).into();
            t.scale = self.spawn_scale.into();
            world.insert(entity, t);
            world.insert(entity, EntityTypeComponent(self.selected_type));
            spawned.push(entity);
        }
        spawned
    }

    fn spawn_random(&self, world: &mut World) -> Vec<Entity> {
        let mut spawned = Vec::new();
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let mut rng = SimpleRng::new(seed);
        for _ in 0..self.spawn_count {
            let offset = glam::Vec3::new(
                rng.gen_range(-self.random_range, self.random_range),
                rng.gen_range(0.0, self.random_range),
                rng.gen_range(-self.random_range, self.random_range),
            );
            let entity = world.spawn();
            let mut t = Transform::default();
            t.position = (self.spawn_position + offset).into();
            t.scale = self.spawn_scale.into();
            world.insert(entity, t);
            world.insert(entity, EntityTypeComponent(self.selected_type));
            spawned.push(entity);
        }
        spawned
    }

    fn spawn_line(&self, world: &mut World) -> Vec<Entity> {
        let mut spawned = Vec::new();
        let half = (self.spawn_count as f32 - 1.0) / 2.0;
        for i in 0..self.spawn_count {
            let offset = glam::Vec3::new((i as f32 - half) * self.grid_spacing, 0.0, 0.0);
            let entity = world.spawn();
            let mut t = Transform::default();
            t.position = (self.spawn_position + offset).into();
            t.scale = self.spawn_scale.into();
            world.insert(entity, t);
            world.insert(entity, EntityTypeComponent(self.selected_type));
            spawned.push(entity);
        }
        spawned
    }

    pub fn select(&mut self, entity: Option<Entity>) {
        self.selected_entity = entity;
    }
    pub fn selected(&self) -> Option<Entity> {
        self.selected_entity
    }
    pub fn add_preset(&mut self, preset: SpawnPreset) {
        self.presets.push(preset);
    }
    pub fn clear_recent(&mut self) {
        self.recent_spawns.clear();
    }
}

impl Default for EntityEditor {
    fn default() -> Self {
        Self::new()
    }
}

struct SimpleRng {
    state: u64,
}
impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed | 1 }
    }
    fn next(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn gen_range(&mut self, min: f32, max: f32) -> f32 {
        let t = (self.next() & 0xFFFFFF) as f32 / 16777216.0;
        min + t * (max - min)
    }
}

pub struct DebugView {
    pub show_network: bool,
    pub show_physics: bool,
    pub show_ecs: bool,
}

impl DebugView {
    pub fn new() -> Self {
        DebugView {
            show_network: false,
            show_physics: false,
            show_ecs: false,
        }
    }

    pub fn show(
        &mut self,
        ui: &imgui::Ui,
        fps: f32,
        entity_count: usize,
        network_stats: Option<NetworkStats>,
        ecs_stats: Option<EcsStats>,
        physics_stats: Option<PhysicsStats>,
    ) {
        ui.window("Engine Diagnostics")
            .position([10.0, 10.0], imgui::Condition::Always)
            .size([400.0, 450.0], imgui::Condition::Always)
            .bg_alpha(0.9)
            .build(|| {
                ui.text_colored([0.0, 1.0, 1.0, 1.0], "SYSTEM OVERVIEW");
                ui.separator();

                ui.columns(2, "overview_grid", true);
                ui.text("Frame Rate");
                ui.next_column();
                ui.text(format!("{:.1} FPS", fps));
                ui.next_column();
                ui.text("Total Entities");
                ui.next_column();
                ui.text(entity_count.to_string());
                ui.columns(1, "", false);

                ui.spacing();
                ui.checkbox("Network Diagnostics", &mut self.show_network);
                ui.checkbox("ECS Diagnostics", &mut self.show_ecs);
                ui.checkbox("Physics Diagnostics", &mut self.show_physics);

                ui.separator();

                if self.show_network {
                    ui.text_colored([0.7, 0.4, 0.2, 1.0], "NETWORK");
                    if let Some(s) = network_stats {
                        ui.columns(2, "net_grid", true);
                        ui.text("Sent");
                        ui.next_column();
                        ui.text(format!("{} pkts", s.packets_sent));
                        ui.next_column();
                        ui.text("Received");
                        ui.next_column();
                        ui.text(format!("{} pkts", s.packets_received));
                        ui.next_column();
                        ui.text("Bandwidth");
                        ui.next_column();
                        ui.text(format!("{:.1} KB/s", s.bandwidth_kbps));
                        ui.columns(1, "", false);
                    } else {
                        ui.text_disabled("No active connection");
                    }
                }

                if self.show_ecs {
                    ui.spacing();
                    ui.text_colored([0.7, 0.4, 0.2, 1.0], "ECS");
                    if let Some(s) = ecs_stats {
                        ui.columns(2, "ecs_grid", true);
                        ui.text("Entities");
                        ui.next_column();
                        ui.text(s.entity_count.to_string());
                        ui.next_column();
                        ui.text("Archetypes");
                        ui.next_column();
                        ui.text(s.archetype_count.to_string());
                        ui.columns(1, "", false);
                    } else {
                        ui.text_disabled("No world data available");
                    }
                }

                if self.show_physics {
                    ui.spacing();
                    ui.text_colored([0.7, 0.4, 0.2, 1.0], "PHYSICS");
                    if let Some(s) = physics_stats {
                        ui.columns(2, "phys_grid", true);
                        ui.text("Bodies");
                        ui.next_column();
                        ui.text(s.body_count.to_string());
                        ui.next_column();
                        ui.text("Contacts");
                        ui.next_column();
                        ui.text(s.contact_count.to_string());
                        ui.columns(1, "", false);
                    } else {
                        ui.text_disabled("No physics world active");
                    }
                }

                ui.separator();
                ui.text_disabled("Developer Console: Press ~ to toggle");
            });
    }

    pub fn toggle_network(&mut self) {
        self.show_network = !self.show_network;
    }
    pub fn toggle_physics(&mut self) {
        self.show_physics = !self.show_physics;
    }
    pub fn toggle_ecs(&mut self) {
        self.show_ecs = !self.show_ecs;
    }
}

impl Default for DebugView {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EcsStats {
    pub entity_count: usize,
    pub archetype_count: usize,
    pub component_count: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PhysicsStats {
    pub body_count: usize,
    pub collider_count: usize,
    pub contact_count: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NetworkStats {
    pub packets_sent: u32,
    pub packets_received: u32,
    pub bandwidth_kbps: f32,
}
