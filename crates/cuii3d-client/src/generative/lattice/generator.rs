use super::mesher::generate_mesh_from_grid;
use cuii3d_gateway::common::VoxelGrid;
use crate::assets::manager::GltfMesh;
use glam::Vec3;
use rand::rngs::StdRng;
use rand::SeedableRng;
use wgpu::{Device, Queue};

pub struct LatticeGenerator {
    rng: StdRng,
}

impl LatticeGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: SeedableRng::seed_from_u64(seed),
        }
    }

    pub fn rng(&self) -> &rand::rngs::StdRng {
        &self.rng
    }

    /// Simulates a 3D Cellular Automata growth process.
    fn grow_crystal(
        &mut self,
        width: usize,
        height: usize,
        depth: usize,
        seed_pos: Vec3,
        iterations: usize,
    ) -> VoxelGrid {
        let mut grid = VoxelGrid::new(width, height, depth);

        // Initial seed
        grid.set(
            seed_pos.x as isize,
            seed_pos.y as isize,
            seed_pos.z as isize,
            true,
        );

        for _ in 0..iterations {
            let mut next_grid = VoxelGrid::new(width, height, depth);
            for z in 0..depth {
                for y in 0..height {
                    for x in 0..width {
                        let neighbors =
                            self.count_neighbors(&grid, x as isize, y as isize, z as isize);
                        let is_alive = grid.get(x as isize, y as isize, z as isize);

                        // Crystalline Growth Rule:
                        // - If alive and has 2-3 neighbors, stays alive
                        // - If dead and has exactly 3 neighbors, becomes alive
                        // - Otherwise dies (overpopulation or loneliness)
                         if is_alive && (neighbors == 2 || neighbors == 3) {
                             next_grid.set(x as isize, y as isize, z as isize, true);
                         } else if !is_alive && neighbors == 3 {
                             next_grid.set(x as isize, y as isize, z as isize, true);
                         }
                    }
                }
            }
            grid = next_grid;
        }
        grid
    }

    fn count_neighbors(&self, grid: &VoxelGrid, x: isize, y: isize, z: isize) -> usize {
        let mut count = 0;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    if grid.get(x + dx, y + dy, z + dz) {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    pub fn generate_block(&mut self, scale: f32, device: &Device, queue: &Queue) -> GltfMesh {
        let grid = self.grow_crystal(10, 10, 10, Vec3::new(5.0, 5.0, 5.0), 5);
        let mut mesh = generate_mesh_from_grid(&grid, device, queue);
        mesh.scale(scale);
        mesh.add_crystalline_material();
        mesh
    }

    pub fn generate_beehive(&mut self, scale: f32, device: &Device, queue: &Queue) -> GltfMesh {
        let grid = self.grow_crystal(12, 12, 12, Vec3::new(6.0, 6.0, 6.0), 8);
        let mut mesh = generate_mesh_from_grid(&grid, device, queue);
        mesh.scale(scale);
        mesh.add_crystalline_material();
        mesh
    }

    pub fn generate_glider(&mut self, scale: f32, device: &Device, queue: &Queue) -> GltfMesh {
        let grid = self.grow_crystal(16, 16, 16, Vec3::new(8.0, 8.0, 8.0), 12);
        let mut mesh = generate_mesh_from_grid(&grid, device, queue);
        mesh.scale(scale);
        mesh.add_crystalline_material();
        mesh
    }

    pub fn generate_spaceship(&mut self, scale: f32, device: &Device, queue: &Queue) -> GltfMesh {
        let grid = self.grow_crystal(20, 20, 20, Vec3::new(10.0, 10.0, 10.0), 15);
        let mut mesh = generate_mesh_from_grid(&grid, device, queue);
        mesh.scale(scale);
        mesh.add_crystalline_material();
        mesh
    }

    pub fn generate_breeder(&mut self, scale: f32, device: &Device, queue: &Queue) -> GltfMesh {
        let grid = self.grow_crystal(24, 24, 24, Vec3::new(12.0, 12.0, 12.0), 20);
        let mut mesh = generate_mesh_from_grid(&grid, device, queue);
        mesh.scale(scale);
        mesh.add_crystalline_material();
        mesh
    }

    pub fn generate_oscillator(&mut self, scale: f32, device: &Device, queue: &Queue) -> GltfMesh {
        let grid = self.grow_crystal(14, 14, 14, Vec3::new(7.0, 7.0, 7.0), 10);
        let mut mesh = generate_mesh_from_grid(&grid, device, queue);
        mesh.scale(scale);
        mesh.add_crystalline_material();
        mesh
    }

    pub fn generate_glider_mesh(&mut self, scale: f32, device: &Device, queue: &Queue) -> GltfMesh {
        self.generate_glider(scale, device, queue)
    }

    pub fn generate_breeder_mesh(
        &mut self,
        scale: f32,
        device: &Device,
        queue: &Queue,
    ) -> GltfMesh {
        self.generate_breeder(scale, device, queue)
    }

    pub fn generate_oscillator_mesh(
        &mut self,
        scale: f32,
        device: &Device,
        queue: &Queue,
    ) -> GltfMesh {
        self.generate_oscillator(scale, device, queue)
    }

    pub fn generate_crystal_cluster(
        &mut self,
        scale: f32,
        device: &Device,
        queue: &Queue,
    ) -> GltfMesh {
        let grid = self.grow_crystal(10, 10, 10, Vec3::new(5.0, 5.0, 5.0), 5);
        let mut mesh = generate_mesh_from_grid(&grid, device, queue);
        mesh.scale(scale);
        mesh.add_crystalline_material();
        mesh
    }
}
