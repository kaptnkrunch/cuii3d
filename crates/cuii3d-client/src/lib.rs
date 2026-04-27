//! cuii3d-client — Client crate for Cuii3D / Cuii3D v2.1
//!
//! Provides all client-side systems:
//! - Rendering (wgpu PBR, post-processing, bloom, entity renderer, 3DGS)

pub mod ui;
pub mod world;
pub mod animation;
pub mod game;
pub mod game_config;
pub mod config;
pub mod generative;
pub mod streamline;
pub mod assets;
pub mod client_app;
pub mod imgui_wgpu;
pub mod input;
pub mod main_menu_scene;
