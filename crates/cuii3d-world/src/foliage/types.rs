//! Foliage Types — Core data structures for vegetation.

use cuii3d_ecs::{Handle, EcsMesh};
use glam::{Vec3, Vec4};

#[derive(Debug, Clone)]
pub struct FoliageType {
    pub name: String,
    pub mesh: Handle<EcsMesh>,
    pub collision_shape: CollisionShape,
    pub wind_response: f32,
    pub density_weight: f32,
    pub min_scale: f32,
    pub max_scale: f32,
    pub color_tint: Vec4,
    pub lod_distances: Vec<f32>,
}

impl FoliageType {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            mesh: Handle::new(0),
            collision_shape: CollisionShape::Sphere { radius: 0.5 },
            wind_response: 0.5,
            density_weight: 1.0,
            min_scale: 0.8,
            max_scale: 1.2,
            color_tint: Vec4::new(1.0, 1.0, 1.0, 1.0),
            lod_distances: vec![50.0, 100.0, 200.0],
        }
    }

    pub fn with_mesh(mut self, mesh: Handle<EcsMesh>) -> Self {
        self.mesh = mesh;
        self
    }

    pub fn with_wind_response(mut self, response: f32) -> Self {
        self.wind_response = response.clamp(0.0, 1.0);
        self
    }

    pub fn with_scale_range(mut self, min: f32, max: f32) -> Self {
        self.min_scale = min;
        self.max_scale = max;
        self
    }
}

#[derive(Debug, Clone)]
pub enum CollisionShape {
    Sphere { radius: f32 },
    Capsule { radius: f32, height: f32 },
    Box { half_extents: Vec3 },
}

#[derive(Debug, Clone)]
pub struct FoliageCluster {
    pub center: Vec3,
    pub radius: f32,
    pub types: Vec<(FoliageType, u32)>,
    pub rotation_variance: f32,
}

impl FoliageCluster {
    pub fn new(center: Vec3, radius: f32) -> Self {
        Self {
            center,
            radius,
            types: Vec::new(),
            rotation_variance: std::f32::consts::TAU,
        }
    }

    pub fn add_type(&mut self, foliage_type: FoliageType, count: u32) {
        self.types.push((foliage_type, count));
    }
}

#[derive(Debug, Clone)]
pub struct FoliageLayer {
    pub name: String,
    pub density: f32,
    pub min_altitude: f32,
    pub max_altitude: f32,
    pub min_slope: f32,
    pub max_slope: f32,
    pub biome_mask: Option<Handle<Texture>>,
    pub types: Vec<FoliageType>,
    pub seed: u32,
}

impl FoliageLayer {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            density: 1.0,
            min_altitude: 0.0,
            max_altitude: 1000.0,
            min_slope: 0.0,
            max_slope: 0.5,
            biome_mask: None,
            types: Vec::new(),
            seed: 12345,
        }
    }

    pub fn with_density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }

    pub fn with_altitude_range(mut self, min: f32, max: f32) -> Self {
        self.min_altitude = min;
        self.max_altitude = max;
        self
    }

    pub fn with_slope_range(mut self, min: f32, max: f32) -> Self {
        self.min_slope = min;
        self.max_slope = max;
        self
    }

    pub fn add_foliage_type(&mut self, foliage_type: FoliageType) {
        self.types.push(foliage_type);
    }
}

#[derive(Debug, Clone)]
pub struct FoliageInstance {
    pub position: Vec3,
    pub rotation: f32,
    pub scale: f32,
    pub foliage_type: String,
    pub wind_bend: Vec3,
    pub velocity: Vec3,
}

impl FoliageInstance {
    pub fn new(position: Vec3, rotation: f32, scale: f32, foliage_type: &str) -> Self {
        Self {
            position,
            rotation,
            scale,
            foliage_type: foliage_type.to_string(),
            wind_bend: Vec3::ZERO,
            velocity: Vec3::ZERO,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InteractiveFoliage {
    pub instance: FoliageInstance,
    pub bend_radius: f32,
    pub restore_speed: f32,
    pub is_destroyable: bool,
    pub resource_type: Option<Resource>,
    pub health: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum Resource {
    Wood,
    Fiber,
    Food,
    Medicine,
}

impl InteractiveFoliage {
    pub fn from_instance(instance: FoliageInstance) -> Self {
        Self {
            instance,
            bend_radius: 2.0,
            restore_speed: 2.0,
            is_destroyable: false,
            resource_type: None,
            health: 100.0,
        }
    }

    pub fn with_resources(mut self, resource: Resource, amount: f32) -> Self {
        self.is_destroyable = true;
        self.resource_type = Some(resource);
        self.health = amount;
        self
    }

    pub fn apply_force(&mut self, force: Vec3, position: Vec3) {
        let distance = self.instance.position.distance(position);
        if distance < self.bend_radius {
            let falloff = 1.0 - (distance / self.bend_radius);
            self.instance.velocity += force * falloff;
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.instance.velocity *= 0.95;
        self.instance.wind_bend += self.instance.velocity * dt;
        self.instance.wind_bend *= 1.0 - (self.restore_speed * dt);
    }
}

#[derive(Debug, Clone)]
pub enum Texture {}
