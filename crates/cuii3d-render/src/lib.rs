pub mod types;
pub use types::{MeshVertex, MeshMaterial, MeshUniforms, MeshLight, Frustum, TonemapCurve, FsrQuality, Mesh};

pub use cuii3d_ecs::component::{RenderComponent, Transform};
pub use cuii3d_gateway::config::{GraphicsQuality, UiTheme};
pub use cuii3d_common::sdf_types::{SdfKind, SdfLayer, SdfOp, SdfPrimitiveDef, SdfPrimitiveKind};
pub use cuii3d_gateway::config::GameSettings;
pub use cuii3d_world::sdf::scene::MapSdfScene;
pub use cuii3d_world::procedural::ProceduralGeneratorFactory;

pub mod traits;
pub use traits::*;

pub mod render_loop;
pub use render_loop::{RenderLoop, RenderLoopConfig, RenderContext};

pub mod render_graph;
pub use render_graph::RenderGraph;

mod mesh_renderer;
pub use mesh_renderer::MeshRenderer;

pub mod post_process;
pub use post_process::PostProcessTuningConfig;

pub mod degradation_manager;
pub use degradation_manager::{DegradationManager, QualityLevel};

pub mod texture_pool;
pub use texture_pool::TexturePool;

pub mod memory_profiler;
pub use memory_profiler::MemoryProfiler;

pub mod vram_pressure;
pub use vram_pressure::{VramPressureManager, VramPressureState};

pub mod memory_tracker;
pub use memory_tracker::ResourceTracker;

pub mod resource_tracker;
pub use resource_tracker::ResourceTracker as RenderResourceTracker;

pub mod memory_diagnostics;
pub use memory_diagnostics::MemoryDiagnostics;

pub mod light_manager;
pub use light_manager::{Light, LightId, LightManager, LightType, create_default_lights};

pub mod sdf_builders;
pub use sdf_builders::*;

pub mod platform_manager;
pub use platform_manager::*;

pub mod render_defaults;
pub use render_defaults::*;
pub mod animation;
pub mod restir;

