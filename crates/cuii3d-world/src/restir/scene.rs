//! Scene graph and world representation.
//!
//! The scene owns all geometry, materials, lights, and the acceleration
//! structure used for ray tracing. It is built from ECS components.

use cuii3d_ecs::restir::World;
use cuii3d_math::restir::vec::Mat4;
use cuii3d_math::restir::geometry::{Triangle, Aabb};
use cuii3d_math::restir::transform::Transform;
use crate::restir::material::{MaterialHandle, MaterialRegistry};
use crate::restir::light::Light;
use crate::restir::accel::AccelerationStructure;

/// A renderable scene containing all geometry and lighting.
///
/// The scene is the central data structure passed to the renderer.
/// It is immutable during rendering; updates require rebuilding.
#[derive(Debug, Clone)]
pub struct Scene {
    /// All triangle meshes in the scene.
    pub meshes: Vec<MeshInstance>,
    /// Material registry.
    pub materials: MaterialRegistry,
    /// Light sources.
    pub lights: Vec<LightInstance>,
    /// Axis-aligned bounds of the entire scene.
    pub bounds: Aabb,
    /// Acceleration structure for ray tracing.
    pub accel: AccelerationStructure,
}

impl Default for Scene {
    fn default() -> Self {
        Self::empty()
    }
}

impl Scene {
    /// Creates an empty scene.
    pub fn empty() -> Self {
        Self {
            meshes: Vec::new(),
            materials: MaterialRegistry::new(),
            lights: Vec::new(),
            bounds: Aabb::empty(),
            accel: AccelerationStructure::empty(),
        }
    }

    /// Builds the scene from an ECS world.
    ///
    /// Extracts `MeshComponent`, `MaterialComponent`, and `LightComponent`
    /// from the world and constructs the acceleration structure.
    pub fn from_world(_world: &World) -> Self {
        let scene = Self::empty();
        // In a full implementation, iterate ECS components here
        scene
    }

    /// Rebuilds the acceleration structure.
    pub fn rebuild_accel(&mut self) {
        self.accel = AccelerationStructure::build_bvh(&self.meshes);
    }
}

/// An instanced mesh in the scene.
#[derive(Debug, Clone)]
pub struct MeshInstance {
    /// Local-space triangles.
    pub triangles: Vec<Triangle>,
    /// World transform.
    pub transform: Transform,
    /// Material assigned to this mesh.
    pub material: MaterialHandle,
    /// Axis-aligned bounds in world space.
    pub world_bounds: Aabb,
}

/// An instanced light in the scene.
#[derive(Debug, Clone)]
pub struct LightInstance {
    /// The light definition.
    pub light: Light,
    /// World transform.
    pub transform: Transform,
    /// Handle to the material (for emissive surfaces).
    pub material: Option<MaterialHandle>,
}

/// ECS component tag for renderable mesh objects.
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct MeshComponent {
    /// Index into the scene's mesh array.
    pub mesh_index: u32,
    /// Index into the scene's material array.
    pub material_index: u32,
}

impl cuii3d_ecs::restir::Component for MeshComponent {}

/// ECS component tag for light objects.
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct LightComponent {
    /// Index into the scene's light array.
    pub light_index: u32,
}

impl cuii3d_ecs::restir::Component for LightComponent {}

/// ECS component for transform data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformComponent {
    /// Local-to-world transform.
    pub transform: Mat4,
}

impl cuii3d_ecs::restir::Component for TransformComponent {}
