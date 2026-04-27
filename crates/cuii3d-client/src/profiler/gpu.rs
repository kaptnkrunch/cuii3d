//! GPU profiling using WGPU timestamp queries.
//!
//! Provides accurate GPU timing for render pass analysis and frame budget verification.
//!
//! ## Developer
//!
//! - Uses WGPU `QuerySet` with timestamp queries to measure GPU section durations
//! - Timestamps are resolved via staging buffer and read back to CPU
//! - `timestamp_period` is queried from device for accurate nanosecond conversion
//! - RAII `GpuTimerScope` for automatic begin/end section pairing
//!
//! ## User
//!
//! - Enable via `set_enabled(true)` to collect timing data
//! - Results available in `last_results` after `read_results()` completes
//! - Log output via `log::info!` for each completed section
//!
//! ## Example
//!
//! ```ignore
//! let mut profiler = GpuProfiler::new(device, queue);
//! let scope = GpuTimerScope::new("pbr_forward", &mut profiler, &mut encoder);
//! // ... GPU work ...
//! drop(scope);
//! profiler.resolve(&mut encoder);
//! profiler.read_results(&device, &queue);
//! let pbr_time = profiler.last_results.get("pbr_forward");
//! ```

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use wgpu::{Buffer, BufferUsages, CommandEncoder, Device, QuerySet, QueryType, Queue};

/// GPU profiler using WGPU timestamp queries for accurate render pass timing.
///
/// Timestamps are collected via GPU query sets and read back through a staging buffer.
/// The `timestamp_period` is queried from the device for nanosecond accuracy.
///
/// ## Developer
///
/// - `begin_section` / `end_section`: Manually mark timing regions
/// - `GpuTimerScope`: RAII wrapper for automatic section timing
/// - `read_results`: Reads timestamps back to CPU, stores in `last_results`
///
/// ## User
///
/// - Results appear in logs and `last_results` HashMap after each frame
/// - Green/Warning/Over budget indicators available for HUD display
///
/// ## Errors
///
/// - Query pool exhausted: Wraps around at 1024 queries
/// - GPU not ready: Retries up to 1 second for timestamp resolution
///
/// ## Panics
///
/// - None in release builds; debug builds may panic on encoder errors
///
/// ## Safety
///
/// - Requires valid WGPU device and queue handles
/// - Staging buffer mapped/unmapped following WGPU async pattern
pub struct GpuProfiler {
    query_set: QuerySet,
    resolve_buffer: Buffer,
    staging_buffer: Buffer,
    current_query_idx: u32,
    active_spans: Vec<(String, u32)>,
    completed_spans: Vec<(String, u32, u32)>,
    enabled: bool,
    /// Timing results from the last resolved frame.
    /// Keys are section names, values are durations.
    pub last_results: HashMap<String, Duration>,
    timestamp_period: f32,
}

impl GpuProfiler {
    /// Creates a new GPU profiler with a 1024-query pool.
    ///
    /// # Arguments
    ///
    /// * `device` - WGPU device for query set and buffer creation
    /// * `queue` - WGPU queue for command submission
    ///
    /// # Example
    ///
    /// ```ignore
    /// let profiler = GpuProfiler::new(device, queue);
    /// ```
    pub fn new(device: Arc<Device>, queue: Arc<Queue>) -> Self {
        let max_queries = 1024;
        let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("gpu_profiler_query_set"),
            ty: QueryType::Timestamp,
            count: max_queries,
        });

        let resolve_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu_profiler_resolve_buffer"),
            size: (max_queries as usize * 8) as u64,
            usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu_profiler_staging_buffer"),
            size: (max_queries as usize * 8) as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let timestamp_period = queue.get_timestamp_period();

        Self {
            query_set,
            resolve_buffer,
            staging_buffer,
            current_query_idx: 0,
            active_spans: Vec::new(),
            completed_spans: Vec::new(),
            enabled: true,
            last_results: HashMap::new(),
            timestamp_period,
        }
    }

    /// Enables or disables GPU profiling.
    ///
    /// When disabled, `begin_section` and `end_section` are no-ops.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Returns whether profiling is currently enabled.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Begins a named timing section.
    ///
    /// Must be paired with `end_section` using the same name.
    ///
    /// # Arguments
    ///
    /// * `name` - Unique identifier for this timing section
    /// * `encoder` - Command encoder to write timestamp query
    ///
    /// # Example
    ///
    /// ```ignore
    /// profiler.begin_section("shadow_pass", &mut encoder);
    /// // ... GPU work ...
    /// profiler.end_section("shadow_pass", &mut encoder);
    /// ```
    pub fn begin_section(&mut self, name: &str, encoder: &mut CommandEncoder) {
        if !self.enabled {
            return;
        }

        if self.current_query_idx >= 1024 {
            self.current_query_idx = 0;
            self.active_spans.clear();
        }

        encoder.write_timestamp(&self.query_set, self.current_query_idx);
        self.active_spans
            .push((name.to_string(), self.current_query_idx));
        self.current_query_idx += 1;
    }

    /// Ends a named timing section.
    ///
    /// # Arguments
    ///
    /// * `name` - Must match the name used in corresponding `begin_section`
    /// * `encoder` - Command encoder to write timestamp query
    pub fn end_section(&mut self, name: &str, encoder: &mut CommandEncoder) {
        if !self.enabled {
            return;
        }

        encoder.write_timestamp(&self.query_set, self.current_query_idx);

        if let Some(pos) = self.active_spans.iter().rposition(|(n, _)| n == name) {
            let (span_name, start_idx) = self.active_spans.remove(pos);
            let end_idx = self.current_query_idx;
            self.completed_spans.push((span_name, start_idx, end_idx));
        }

        self.current_query_idx += 1;
    }

    /// Resolves all pending timestamp queries into the staging buffer.
    ///
    /// Must be called before `read_results`.
    pub fn resolve(&mut self, encoder: &mut CommandEncoder) {
        if !self.enabled {
            return;
        }

        encoder.resolve_query_set(&self.query_set, 0..1024, &self.resolve_buffer, 0);
    }

    /// Reads resolved timestamps back to CPU.
    ///
    /// Results are stored in `last_results` and logged via `log::info!`.
    /// Blocks for up to 1 second waiting for GPU to finish.
    ///
    /// # Arguments
    ///
    /// * `device` - WGPU device for polling
    /// * `queue` - WGPU queue for command submission
    ///
    /// # Example
    ///
    /// ```ignore
    /// profiler.resolve(&mut encoder);
    /// profiler.read_results(&device, &queue);
    /// for (name, duration) in &profiler.last_results {
    ///     println!("{}: {:?}", name, duration);
    /// }
    /// ```
    pub fn read_results(&mut self, device: &Device, queue: &Queue) {
        if !self.enabled {
            return;
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("gpu_profiler_read_encoder"),
        });

        encoder.copy_buffer_to_buffer(
            &self.resolve_buffer,
            0,
            &self.staging_buffer,
            0,
            (1024 * 8) as u64,
        );

        queue.submit(Some(encoder.finish()));

        let buffer_slice = self.staging_buffer.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
         buffer_slice.map_async(wgpu::MapMode::Read, move |v| {
             let _ = sender.send(v);
         });

        let mut attempts = 0;
        while receiver.try_recv().is_err() && attempts < 1000 {
            let _ = device.poll(wgpu::PollType::Poll);
            std::thread::sleep(std::time::Duration::from_millis(1));
            attempts += 1;
        }

        if let Ok(Ok(_)) = receiver.recv() {
            let data = buffer_slice.get_mapped_range();
            let timestamps: &[u64] = bytemuck::cast_slice(&data);
            let period = self.timestamp_period;

            for (name, start, end) in &self.completed_spans {
                if (*start as usize) < timestamps.len() && (*end as usize) < timestamps.len() {
                    let delta =
                        timestamps[*end as usize].saturating_sub(timestamps[*start as usize]);
                    let duration =
                        Duration::from_secs_f64(delta as f64 * period as f64 / 1_000_000_000.0);
                    log::info!("[GPU Profiler] {}: {:?}", name, duration);
                    self.last_results.insert(name.clone(), duration);
                }
            }

            drop(data);
            self.staging_buffer.unmap();
        }

        self.current_query_idx = 0;
        self.active_spans.clear();
        self.completed_spans.clear();
    }
}

/// RAII guard for GPU timing sections.
///
/// Automatically ends the timing section when dropped.
///
/// ## Developer
///
/// Use `GpuTimerScope::new()` to begin timing, drop to end.
///
/// ## Example
///
/// ```ignore
/// {
///     let _scope = GpuTimerScope::new("pbr_pass", &mut profiler, &mut encoder);
///     render_pbr();
/// } // timing ends here
/// ```
pub struct GpuTimerScope<'a> {
    name: &'a str,
    profiler: &'a mut GpuProfiler,
    encoder: &'a mut CommandEncoder,
}

impl<'a> GpuTimerScope<'a> {
    /// Creates a new timing scope, beginning the section immediately.
    ///
    /// # Arguments
    ///
    /// * `name` - Section name for identification
    /// * `profiler` - GPU profiler instance
    /// * `encoder` - Command encoder for timestamp writes
    pub fn new(
        name: &'a str,
        profiler: &'a mut GpuProfiler,
        encoder: &'a mut CommandEncoder,
    ) -> Self {
        profiler.begin_section(name, encoder);
        Self {
            name,
            profiler,
            encoder,
        }
    }
}

impl<'a> Drop for GpuTimerScope<'a> {
    fn drop(&mut self) {
        self.profiler.end_section(self.name, self.encoder);
    }
}

// Rust guideline compliant 2026-02-21
