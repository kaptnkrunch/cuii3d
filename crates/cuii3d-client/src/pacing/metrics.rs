use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct MetricsCollector {
    frame_times: Vec<Duration>,
    gpu_times: HashMap<String, Duration>,
    cpu_times: HashMap<String, Duration>,
    bandwidth_in: u64,
    bandwidth_out: u64,
    start_time: Instant,
    frame_count: u64,
    max_samples: usize,
}

impl MetricsCollector {
    pub fn new(max_samples: usize) -> Self {
        Self {
            frame_times: Vec::with_capacity(max_samples),
            gpu_times: HashMap::new(),
            cpu_times: HashMap::new(),
            bandwidth_in: 0,
            bandwidth_out: 0,
            start_time: Instant::now(),
            frame_count: 0,
            max_samples,
        }
    }

    pub fn record_frame_time(&mut self, duration: Duration) {
        self.frame_times.push(duration);
        if self.frame_times.len() > self.max_samples {
            self.frame_times.remove(0);
        }
        self.frame_count += 1;
    }

    pub fn record_gpu_time(&mut self, name: &str, duration: Duration) {
        self.gpu_times.insert(name.to_string(), duration);
    }

    pub fn record_cpu_time(&mut self, name: &str, duration: Duration) {
        self.cpu_times.insert(name.to_string(), duration);
    }

    pub fn record_bandwidth(&mut self, bytes_in: u64, bytes_out: u64) {
        self.bandwidth_in += bytes_in;
        self.bandwidth_out += bytes_out;
    }

    pub fn average_frame_time(&self) -> Duration {
        if self.frame_times.is_empty() {
            return Duration::ZERO;
        }
        let sum: Duration = self.frame_times.iter().sum();
        sum / self.frame_times.len() as u32
    }

    pub fn average_fps(&self) -> f32 {
        let avg = self.average_frame_time();
        if avg.is_zero() {
            return 0.0;
        }
        1.0 / avg.as_secs_f32()
    }

    pub fn p50_frame_time(&self) -> Duration {
        if self.frame_times.is_empty() {
            return Duration::ZERO;
        }
        let mut sorted = self.frame_times.clone();
        sorted.sort();
        sorted[sorted.len() / 2]
    }

    pub fn p95_frame_time(&self) -> Duration {
        if self.frame_times.is_empty() {
            return Duration::ZERO;
        }
        let mut sorted = self.frame_times.clone();
        sorted.sort();
        let idx = (sorted.len() as f32 * 0.95) as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    pub fn p99_frame_time(&self) -> Duration {
        if self.frame_times.is_empty() {
            return Duration::ZERO;
        }
        let mut sorted = self.frame_times.clone();
        sorted.sort();
        let idx = (sorted.len() as f32 * 0.99) as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    pub fn gpu_time(&self, name: &str) -> Option<Duration> {
        self.gpu_times.get(name).copied()
    }

    pub fn cpu_time(&self, name: &str) -> Option<Duration> {
        self.cpu_times.get(name).copied()
    }

    pub fn total_gpu_time(&self) -> Duration {
        self.gpu_times.values().copied().sum()
    }

    pub fn total_cpu_time(&self) -> Duration {
        self.cpu_times.values().copied().sum()
    }

    pub fn bandwidth_in(&self) -> u64 {
        self.bandwidth_in
    }

    pub fn bandwidth_out(&self) -> u64 {
        self.bandwidth_out
    }

    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn summary(&self) -> MetricsSummary {
        MetricsSummary {
            fps: self.average_fps(),
            avg_frame_time: self.average_frame_time(),
            p50: self.p50_frame_time(),
            p95: self.p95_frame_time(),
            p99: self.p99_frame_time(),
            total_gpu_time: self.total_gpu_time(),
            total_cpu_time: self.total_cpu_time(),
            bandwidth_in: self.bandwidth_in,
            bandwidth_out: self.bandwidth_out,
            frame_count: self.frame_count,
            uptime: self.uptime(),
        }
    }

    pub fn clear(&mut self) {
        self.frame_times.clear();
        self.gpu_times.clear();
        self.cpu_times.clear();
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new(120)
    }
}

#[derive(Debug, Clone)]
pub struct MetricsSummary {
    pub fps: f32,
    pub avg_frame_time: Duration,
    pub p50: Duration,
    pub p95: Duration,
    pub p99: Duration,
    pub total_gpu_time: Duration,
    pub total_cpu_time: Duration,
    pub bandwidth_in: u64,
    pub bandwidth_out: u64,
    pub frame_count: u64,
    pub uptime: Duration,
}

impl std::fmt::Display for MetricsSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "FPS: {:.1} | Frame: {:.2}ms (P50: {:.2}ms, P95: {:.2}ms, P99: {:.2}ms) | GPU: {:.2}ms | CPU: {:.2}ms",
            self.fps,
            self.avg_frame_time.as_secs_f64() * 1000.0,
            self.p50.as_secs_f64() * 1000.0,
            self.p95.as_secs_f64() * 1000.0,
            self.p99.as_secs_f64() * 1000.0,
            self.total_gpu_time.as_secs_f64() * 1000.0,
            self.total_cpu_time.as_secs_f64() * 1000.0
        )
    }
}

// Rust guideline compliant 2026-02-21
