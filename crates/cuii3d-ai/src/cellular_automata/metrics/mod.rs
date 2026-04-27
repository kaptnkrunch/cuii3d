use std::time::Instant;

/// Real-time performance metrics for Cellular Automata system
#[derive(Debug)]
pub struct CAMetrics {
    pub total_cells: usize,
    pub active_cells: usize,
    pub updates_per_second: f32,
    pub avg_update_time_us: f32,
    pub peak_update_time_us: f32,
    pub last_update: Instant,
    pub update_count: u32,
    pub total_changed: u64,
}

impl Default for CAMetrics {
    fn default() -> Self {
        Self {
            total_cells: 0,
            active_cells: 0,
            updates_per_second: 0.0,
            avg_update_time_us: 0.0,
            peak_update_time_us: 0.0,
            last_update: Instant::now(),
            update_count: 0,
            total_changed: 0,
        }
    }
}

impl CAMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_update(&mut self, changed: usize, duration_us: f32) {
        self.update_count += 1;
        self.total_changed += changed as u64;
        self.avg_update_time_us = (self.avg_update_time_us * 0.9) + (duration_us * 0.1);
        self.peak_update_time_us = self.peak_update_time_us.max(duration_us);

        if self.last_update.elapsed().as_secs() >= 1 {
            self.updates_per_second = self.update_count as f32;
            self.update_count = 0;
            self.last_update = Instant::now();
        }

        self.active_cells = self.total_changed as usize / 10;
    }

    pub fn report(&self) -> String {
        format!(
            "CA Metrics | Active: {} | UPS: {:.1} | Avg: {:.1}µs | Peak: {:.1}µs | Changed total: {}",
            self.active_cells, self.updates_per_second, self.avg_update_time_us, self.peak_update_time_us, self.total_changed
        )
    }
}
