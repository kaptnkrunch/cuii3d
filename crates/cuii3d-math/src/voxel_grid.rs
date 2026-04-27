//! Voxel grid utilities for generative processes.

pub struct VoxelGrid {
    pub data: Vec<bool>,
    pub size: [usize; 3],
}

impl VoxelGrid {
    pub fn new(width: usize, height: usize, depth: usize) -> Self {
        Self {
            data: vec![false; width * height * depth],
            size: [width, height, depth],
        }
    }

    pub fn set(&mut self, x: isize, y: isize, z: isize, value: bool) {
        if x >= 0 && x < self.size[0] as isize &&
           y >= 0 && y < self.size[1] as isize &&
           z >= 0 && z < self.size[2] as isize {
            let idx = (x as usize) + self.size[0] * ((y as usize) + self.size[1] * (z as usize));
            self.data[idx] = value;
        }
    }

    pub fn get(&self, x: isize, y: isize, z: isize) -> bool {
        if x >= 0 && x < self.size[0] as isize &&
           y >= 0 && y < self.size[1] as isize &&
           z >= 0 && z < self.size[2] as isize {
            let idx = (x as usize) + self.size[0] * ((y as usize) + self.size[1] * (z as usize));
            self.data[idx]
        } else {
            false
        }
    }
}
