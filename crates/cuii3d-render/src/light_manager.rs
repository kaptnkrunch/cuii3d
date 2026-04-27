//! Light management system.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LightType {
    Directional,
    Point,
    Spot,
}

#[derive(Debug)]
pub struct Light {
    pub id: u64,
    pub light_type: LightType,
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub intensity: f32,
    pub radius: f32,
    pub inner_cone_angle: f32,
    pub outer_cone_angle: f32,
}

pub type LightId = u64;

pub struct LightManager {
    pub lights: Vec<Light>,
}

impl LightManager {
    pub fn new() -> Self {
        Self { lights: Vec::new() }
    }

    pub fn add_light(&mut self, light: Light) -> LightId {
        let id = light.id;
        self.lights.push(light);
        id
    }

    pub fn remove_light(&mut self, id: LightId) -> bool {
        if let Some(pos) = self.lights.iter().position(|l| l.id == id) {
            self.lights.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn get_light(&self, id: LightId) -> Option<&Light> {
        self.lights.iter().find(|l| l.id == id)
    }

    pub fn get_light_mut(&mut self, id: LightId) -> Option<&mut Light> {
        self.lights.iter_mut().find(|l| l.id == id)
    }
}

pub fn create_default_lights() -> Vec<Light> {
    vec![
        Light {
            id: 1,
            light_type: LightType::Directional,
            position: [0.0, 100.0, 0.0],
            color: [1.0, 1.0, 1.0],
            intensity: 1.0,
            radius: 0.0,
            inner_cone_angle: 0.0,
            outer_cone_angle: 0.0,
        },
    ]
}
