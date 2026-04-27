//! Interest Management / Area of Interest System
//!
//! MF07: Interest Management
//! Spatial hash grid for entity replication filtering based on client AOI

use glam::Vec3;
use std::collections::{HashMap, HashSet};

const DEFAULT_CELL_SIZE: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn new(center: Vec3, half_extent: Vec3) -> Self {
        Self {
            min: center - half_extent,
            max: center + half_extent,
        }
    }

    pub fn contains_point(&self, point: &Vec3) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    pub fn intersects_sphere(&self, center: Vec3, radius: f32) -> bool {
        let closest = Vec3::new(
            center.x.clamp(self.min.x, self.max.x),
            center.y.clamp(self.min.y, self.max.y),
            center.z.clamp(self.min.z, self.max.z),
        );
        (center - closest).length_squared() <= radius * radius
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellCoord {
    x: i32,
    y: i32,
    z: i32,
}

impl CellCoord {
    pub fn new(position: Vec3, cell_size: f32) -> Self {
        Self {
            x: (position.x / cell_size).floor() as i32,
            y: (position.y / cell_size).floor() as i32,
            z: (position.z / cell_size).floor() as i32,
        }
    }

    pub fn neighbors(&self) -> [CellCoord; 26] {
        let mut neighbors = [CellCoord { x: 0, y: 0, z: 0 }; 26];
        let mut idx = 0;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    neighbors[idx] = CellCoord {
                        x: self.x + dx,
                        y: self.y + dy,
                        z: self.z + dz,
                    };
                    idx += 1;
                }
            }
        }
        neighbors
    }
}

pub struct SpatialHashGrid {
    cell_size: f32,
    cells: HashMap<CellCoord, HashSet<u32>>,
}

impl SpatialHashGrid {
    pub fn new(cell_size: f32) -> Self {
        Self {
            cell_size,
            cells: HashMap::new(),
        }
    }

    pub fn insert(&mut self, entity_id: u32, position: Vec3) {
        let coord = CellCoord::new(position, self.cell_size);
        self.cells
            .entry(coord)
            .or_insert_with(HashSet::new)
            .insert(entity_id);
    }

    pub fn remove(&mut self, entity_id: u32, position: Vec3) {
        let coord = CellCoord::new(position, self.cell_size);
        if let Some(cell) = self.cells.get_mut(&coord) {
            cell.remove(&entity_id);
            if cell.is_empty() {
                self.cells.remove(&coord);
            }
        }
    }

    pub fn update(&mut self, entity_id: u32, old_pos: Vec3, new_pos: Vec3) {
        self.remove(entity_id, old_pos);
        self.insert(entity_id, new_pos);
    }

    pub fn query_radius(&self, center: Vec3, radius: f32) -> HashSet<u32> {
        let center_cell = CellCoord::new(center, self.cell_size);
        let radius_cells = (radius / self.cell_size).ceil() as i32;

        let mut result = HashSet::new();

        for dx in -radius_cells..=radius_cells {
            for dy in -radius_cells..=radius_cells {
                for dz in -radius_cells..=radius_cells {
                    let coord = CellCoord {
                        x: center_cell.x + dx,
                        y: center_cell.y + dy,
                        z: center_cell.z + dz,
                    };
                    if let Some(cell) = self.cells.get(&coord) {
                        for &entity_id in cell {
                            let entity_pos = Vec3::ZERO;
                            if Aabb::new(center, Vec3::splat(radius))
                                .intersects_sphere(entity_pos, radius)
                            {
                                result.insert(entity_id);
                            }
                        }
                    }
                }
            }
        }

        result
    }

    pub fn query_aabb(&self, aabb: &Aabb) -> HashSet<u32> {
        let min_cell = CellCoord::new(aabb.min, self.cell_size);
        let max_cell = CellCoord::new(aabb.max, self.cell_size);

        let mut result = HashSet::new();

        for x in min_cell.x..=max_cell.x {
            for y in min_cell.y..=max_cell.y {
                for z in min_cell.z..=max_cell.z {
                    let coord = CellCoord { x, y, z };
                    if let Some(cell) = self.cells.get(&coord) {
                        result.extend(cell);
                    }
                }
            }
        }

        result
    }

    pub fn clear(&mut self) {
        self.cells.clear();
    }

    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }
}

impl Default for SpatialHashGrid {
    fn default() -> Self {
        Self::new(DEFAULT_CELL_SIZE)
    }
}

pub struct InterestManager {
    spatial_grid: SpatialHashGrid,
    client_aoi: HashMap<u32, ClientAoi>,
    entity_positions: HashMap<u32, Vec3>,
    next_client_id: u32,
}

#[derive(Debug, Clone)]
pub struct ClientAoi {
    pub client_id: u32,
    pub center: Vec3,
    pub radius: f32,
    pub visible_entities: HashSet<u32>,
    pub subscribed_entities: HashSet<u32>,
}

impl InterestManager {
    pub fn new() -> Self {
        Self {
            spatial_grid: SpatialHashGrid::default(),
            client_aoi: HashMap::new(),
            entity_positions: HashMap::new(),
            next_client_id: 0,
        }
    }

    pub fn register_entity(&mut self, entity_id: u32, position: Vec3) {
        self.entity_positions.insert(entity_id, position);
        self.spatial_grid.insert(entity_id, position);
    }

    pub fn update_entity_position(&mut self, entity_id: u32, new_position: Vec3) {
        if let Some(old_position) = self.entity_positions.get(&entity_id).copied() {
            self.spatial_grid
                .update(entity_id, old_position, new_position);
        }
        self.entity_positions.insert(entity_id, new_position);
    }

    pub fn unregister_entity(&mut self, entity_id: u32) {
        if let Some(position) = self.entity_positions.get(&entity_id).copied() {
            self.spatial_grid.remove(entity_id, position);
        }
        self.entity_positions.remove(&entity_id);

        for client in self.client_aoi.values_mut() {
            client.visible_entities.remove(&entity_id);
            client.subscribed_entities.remove(&entity_id);
        }
    }

    pub fn register_client(&mut self, center: Vec3, radius: f32) -> u32 {
        let client_id = self.next_client_id;
        self.next_client_id += 1;

        let aoi = ClientAoi {
            client_id,
            center,
            radius,
            visible_entities: HashSet::new(),
            subscribed_entities: HashSet::new(),
        };

        self.client_aoi.insert(client_id, aoi);
        self.update_client_interest(client_id);

        client_id
    }

    pub fn update_client_center(&mut self, client_id: u32, center: Vec3) {
        if let Some(client) = self.client_aoi.get_mut(&client_id) {
            client.center = center;
            self.update_client_interest(client_id);
        }
    }

    pub fn set_client_radius(&mut self, client_id: u32, radius: f32) {
        if let Some(client) = self.client_aoi.get_mut(&client_id) {
            client.radius = radius;
            self.update_client_interest(client_id);
        }
    }

    pub fn unregister_client(&mut self, client_id: u32) {
        self.client_aoi.remove(&client_id);
    }

    fn update_client_interest(&mut self, client_id: u32) {
        if let Some(client) = self.client_aoi.get_mut(&client_id) {
            let visible = self.spatial_grid.query_radius(client.center, client.radius);

            let newly_visible: HashSet<_> = visible
                .clone()
                .difference(&client.visible_entities)
                .copied()
                .collect();
            let became_invisible: HashSet<_> = client
                .visible_entities
                .difference(&visible)
                .copied()
                .collect();

            client.visible_entities = visible;

            for entity_id in newly_visible {
                client.subscribed_entities.insert(entity_id);
            }
            for entity_id in became_invisible {
                client.subscribed_entities.remove(&entity_id);
            }
        }
    }

    pub fn get_visible_entities(&self, client_id: u32) -> Option<&HashSet<u32>> {
        self.client_aoi.get(&client_id).map(|c| &c.visible_entities)
    }

    pub fn get_subscribed_entities(&self, client_id: u32) -> Option<&HashSet<u32>> {
        self.client_aoi
            .get(&client_id)
            .map(|c| &c.subscribed_entities)
    }

    pub fn get_replication_list(&self, client_id: u32) -> Vec<u32> {
        self.client_aoi
            .get(&client_id)
            .map(|c| c.subscribed_entities.iter().copied().collect())
            .unwrap_or_default()
    }

    pub fn tick(&mut self) {
        let client_ids: Vec<_> = self.client_aoi.keys().copied().collect();
        for client_id in client_ids {
            self.update_client_interest(client_id);
        }
    }
}

impl Default for InterestManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spatial_hash_insert_and_query() {
        let mut grid = SpatialHashGrid::new(10.0);

        grid.insert(1, Vec3::new(5.0, 0.0, 0.0));
        grid.insert(2, Vec3::new(15.0, 0.0, 0.0));

        let nearby = grid.query_radius(Vec3::new(0.0, 0.0, 0.0), 20.0);
        assert!(nearby.contains(&1), "Should find entity 1");
    }

    #[test]
    fn test_interest_manager_client_registration() {
        let mut im = InterestManager::new();

        im.register_entity(1, Vec3::new(0.0, 0.0, 0.0));

        let client_id = im.register_client(Vec3::new(50.0, 0.0, 0.0), 100.0);

        let visible = im.get_visible_entities(client_id);
        assert!(visible.is_some());
    }

    #[test]
    fn test_entity_movement_updates_interest() {
        let mut im = InterestManager::new();

        im.register_entity(1, Vec3::new(0.0, 0.0, 0.0));
        let client_id = im.register_client(Vec3::new(200.0, 0.0, 0.0), 100.0);

        assert!(!im.get_visible_entities(client_id).unwrap().contains(&1));

        im.update_entity_position(1, Vec3::new(150.0, 0.0, 0.0));

        assert!(im.get_visible_entities(client_id).unwrap().contains(&1));
    }
}
