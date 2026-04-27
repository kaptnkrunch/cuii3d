use glam::Vec3;

#[derive(Clone, Debug)]
pub struct AreaOfInterest {
    pub center: Vec3,
    pub radius: f32,
    pub entity_id: u32,
}

impl AreaOfInterest {
    pub fn new(entity_id: u32, center: Vec3, radius: f32) -> Self {
        Self {
            entity_id,
            center,
            radius,
        }
    }

    pub fn contains(&self, pos: Vec3) -> bool {
        self.center.distance(pos) <= self.radius
    }

    pub fn update_center(&mut self, new_center: Vec3) {
        self.center = new_center;
    }

    pub fn update_radius(&mut self, new_radius: f32) {
        self.radius = new_radius;
    }
}

pub struct InterestManager {
    aois: Vec<AreaOfInterest>,
    grid_cell_size: f32,
}

impl InterestManager {
    pub fn new(cell_size: f32) -> Self {
        Self {
            aois: Vec::new(),
            grid_cell_size: cell_size,
        }
    }

    pub fn add_aoi(&mut self, aoi: AreaOfInterest) {
        self.aois.push(aoi);
    }

    pub fn remove_aoi(&mut self, entity_id: u32) {
        self.aois.retain(|a| a.entity_id != entity_id);
    }

    pub fn update_aoi(&mut self, entity_id: u32, new_center: Vec3) {
        if let Some(aoi) = self.aois.iter_mut().find(|a| a.entity_id == entity_id) {
            aoi.update_center(new_center);
        }
    }

    pub fn get_visible_entities(
        &self,
        observer_id: u32,
        all_positions: &[(u32, Vec3)],
    ) -> Vec<u32> {
        let observer_aoi = self.aois.iter().find(|a| a.entity_id == observer_id);

        let mut visible = Vec::new();

        if let Some(aoi) = observer_aoi {
            for (id, pos) in all_positions {
                if *id != observer_id && aoi.contains(*pos) {
                    visible.push(*id);
                }
            }
        }

        visible
    }

    pub fn get_visible_count(&self) -> usize {
        self.aois.len()
    }

    pub fn get_grid_cell(&self, pos: Vec3) -> (i32, i32, i32) {
        let x = (pos.x / self.grid_cell_size).floor() as i32;
        let y = (pos.y / self.grid_cell_size).floor() as i32;
        let z = (pos.z / self.grid_cell_size).floor() as i32;
        (x, y, z)
    }

    pub fn get_nearby_cells(&self, center: Vec3, range: i32) -> Vec<(i32, i32, i32)> {
        let (cx, cy, cz) = self.get_grid_cell(center);
        let mut cells = Vec::new();

        for x in (cx - range)..=(cx + range) {
            for y in (cy - range)..=(cy + range) {
                for z in (cz - range)..=(cz + range) {
                    cells.push((x, y, z));
                }
            }
        }

        cells
    }
}

impl Default for InterestManager {
    fn default() -> Self {
        Self::new(50.0)
    }
}
