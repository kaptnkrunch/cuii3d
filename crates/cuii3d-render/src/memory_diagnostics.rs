//! Memory Diagnostics for real-time GPU memory monitoring
//!
//! Provides high-level metrics aggregated from the MemoryProfiler and TexturePool,
//! including allocation rates and budget usage.
//!
//! Rust guideline compliant 2026-02-21

use crate::degradation_manager::DegradationManager;
use crate::memory_profiler::MemoryProfiler;
use crate::texture_pool::TexturePool;
use std::time::Instant;
use wgpu::TextureView;

/// Real-time memory diagnostics for GPU resources
#[derive(Debug, Default)]
pub struct MemoryDiagnostics {
    last_update: Option<Instant>,
    last_total_allocs: u64,
    last_evictions: u64,

    pub current_alloc_rate: f32,
    pub current_eviction_rate: f32,
    pub usage_ratio: f32,
}

impl MemoryDiagnostics {
    /// Creates a new MemoryDiagnostics instance
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates diagnostic metrics based on current profiler and pool state
    ///
    /// # Arguments
    /// * `profiler` - The GPU memory profiler
    /// * `pool` - The texture pool
    /// * `degradation` - The degradation manager for budget information
    pub fn update(
        &mut self,
        profiler: &MemoryProfiler,
        pool: &TexturePool<TextureView>,
        degradation: &DegradationManager,
    ) {
        let now = Instant::now();

        if let Some(last_time) = self.last_update {
            let delta = now.duration_since(last_time).as_secs_f32();

            if delta > 0.0 {
                let total_allocs = profiler.total_allocations();
                let evictions = pool.eviction_count();

                self.current_alloc_rate = (total_allocs - self.last_total_allocs) as f32 / delta;
                self.current_eviction_rate = (evictions - self.last_evictions) as f32 / delta;

                self.last_total_allocs = total_allocs;
                self.last_evictions = evictions;
            }
        } else {
            self.last_total_allocs = profiler.total_allocations();
            self.last_evictions = pool.eviction_count();
        }

        self.last_update = Some(now);

        let budget = degradation.budget();
        if budget > 0 {
            self.usage_ratio = profiler.current_gpu_usage() as f32 / budget as f32;
        } else {
            self.usage_ratio = 0.0;
        }
    }
}
