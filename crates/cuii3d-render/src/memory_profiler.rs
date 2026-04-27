//! Memory profiling for the render engine.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemoryCategory {
    Texture,
    Buffer,
    BvhData,
    FrameHistory,
    PostProcess,
    BindGroup,
    Pipeline,
    Sampler,
    Other,
}

#[derive(Debug, Clone, Copy)]
pub struct TextureAllocation {
    pub width: u32,
    pub height: u32,
    pub bytes_per_pixel: u32,
    pub texture_id: u64,
    pub category: MemoryCategory,
}

pub struct MemoryProfiler {
    allocations: HashMap<u64, TextureAllocation>,
    category_usage: HashMap<MemoryCategory, u64>,
    current_usage: u64,
    peak_usage: u64,
    total_allocations: u64,
}

impl MemoryProfiler {
    pub fn new() -> Self {
        Self {
            allocations: std::collections::HashMap::new(),
            category_usage: std::collections::HashMap::new(),
            current_usage: 0,
            peak_usage: 0,
            total_allocations: 0,
        }
    }

    pub fn current_gpu_usage(&self) -> u64 {
        self.current_usage
    }

    pub fn gpu_budget(&self) -> u64 {
        // Fallback: return a large value or a configured budget
        1024 * 1024 * 1024 * 8 // 8GB fallback
    }

    pub fn allocate_texture(
        &mut self,
        width: u32,
        height: u32,
        bytes_per_pixel: u32,
        category: MemoryCategory,
    ) -> u64 {
        let texture_id = self.total_allocations + 1;
        let size = (width as u64) * (height as u64) * (bytes_per_pixel as u64);

        self.current_usage += size;
        self.peak_usage = self.peak_usage.max(self.current_usage);
        self.total_allocations += 1;

        *self.category_usage.entry(category).or_insert(0) += size;

        self.allocations.insert(
            texture_id,
            TextureAllocation {
                width,
                height,
                bytes_per_pixel,
                texture_id,
                category,
            },
        );
        texture_id
    }

    pub fn allocate_buffer(&mut self, size: u64, category: MemoryCategory) -> u64 {
        let buffer_id = self.total_allocations + 1;
        self.current_usage += size;
        self.peak_usage = self.peak_usage.max(self.current_usage);
        self.total_allocations += 1;

        *self.category_usage.entry(category).or_insert(0) += size;

        buffer_id
    }

    pub fn deallocate_texture(&mut self, texture_id: u64) -> bool {
        if let Some(allocation) = self.allocations.remove(&texture_id) {
            let size = (allocation.width as u64) * (allocation.height as u64) * (allocation.bytes_per_pixel as u64);
            self.current_usage -= size;
            true
        } else {
            false
        }
    }

    pub fn total_usage(&self) -> u64 {
        self.current_usage
    }

    pub fn total_allocations(&self) -> u64 {
        self.total_allocations
    }

    pub fn peak_usage(&self) -> u64 {
        self.peak_usage
    }

    pub fn reset(&mut self) {
        self.allocations.clear();
        self.category_usage.clear();
        self.current_usage = 0;
        self.peak_usage = 0;
        self.total_allocations = 0;
    }
}

impl Default for MemoryProfiler {
    fn default() -> Self {
        Self::new()
    }
}
