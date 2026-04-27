//! Cellular Automata based crystalline growth generation.

use glam::Vec3;
use rand::rngs::StdRng;
use rand::SeedableRng;
use cuii3d_math::voxel_grid::VoxelGrid;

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
    pub fn grow_crystal(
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
                            cuii3d_math::generative::count_voxel_neighbors(&grid, x as isize, y as isize, z as isize);
                        let is_alive = grid.get(x as isize, y as isize, z as isize);

                        if cuii3d_math::generative::evaluate_crystal_growth(is_alive, neighbors) {
                            next_grid.set(x as isize, y as isize, z as isize, true);
                        }
                    }
                }
            }
            grid = next_grid;
        }
        grid
    }

    // count_neighbors removed as it's now in cuii3d_math::generative
}
