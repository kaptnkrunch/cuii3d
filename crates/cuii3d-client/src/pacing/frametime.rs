use std::collections::VecDeque;
use std::time::{Duration, Instant};

const HISTORY_SIZE: usize = 120;

pub struct FrameTimer {
    target_frametime: Duration,
    frame_times: VecDeque<Duration>,
    last_frame: Instant,
    frame_count: u64,
    fps_sample_time: Instant,
    fps_sample_count: u32,
    current_fps: f32,
}

impl FrameTimer {
    pub fn new(target_fps: u32) -> Self {
        Self {
            target_frametime: Duration::from_millis(1000 / target_fps as u64),
            frame_times: VecDeque::with_capacity(HISTORY_SIZE),
            last_frame: Instant::now(),
            frame_count: 0,
            fps_sample_time: Instant::now(),
            fps_sample_count: 0,
            current_fps: 0.0,
        }
    }

    pub fn target_frametime(&self) -> Duration {
        self.target_frametime
    }

    pub fn target_fps(&self) -> u32 {
        (1000.0 / self.target_frametime.as_millis() as f32) as u32
    }

    pub fn set_target_fps(&mut self, fps: u32) {
        self.target_frametime = Duration::from_millis(1000 / fps as u64);
    }

    pub fn current_fps(&self) -> f32 {
        self.current_fps
    }

    pub fn average_frametime(&self) -> Duration {
        if self.frame_times.is_empty() {
            return Duration::ZERO;
        }

        let total: Duration = self.frame_times.iter().sum();
        total / self.frame_times.len() as u32
    }

    pub fn min_frametime(&self) -> Option<Duration> {
        self.frame_times.iter().min().copied()
    }

    pub fn max_frametime(&self) -> Option<Duration> {
        self.frame_times.iter().max().copied()
    }

    pub fn variance(&self) -> f64 {
        if self.frame_times.is_empty() {
            return 0.0;
        }

        let avg = self.average_frametime().as_secs_f64();
        let sum: f64 = self
            .frame_times
            .iter()
            .map(|d| {
                let diff = d.as_secs_f64() - avg;
                diff * diff
            })
            .sum();

        sum / self.frame_times.len() as f64
    }

    pub fn std_dev(&self) -> f64 {
        self.variance().sqrt()
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn begin_frame(&mut self) -> Instant {
        self.last_frame = Instant::now();
        self.last_frame
    }

    pub fn end_frame(&mut self) {
        let now = Instant::now();
        let frame_time = now.duration_since(self.last_frame);

        self.frame_times.push_back(frame_time);
        if self.frame_times.len() > HISTORY_SIZE {
            self.frame_times.pop_front();
        }

        self.frame_count += 1;
        self.fps_sample_count += 1;

        let elapsed = now.duration_since(self.fps_sample_time);
        if elapsed >= Duration::from_secs(1) {
            self.current_fps = self.fps_sample_count as f32 / elapsed.as_secs_f32();
            self.fps_sample_count = 0;
            self.fps_sample_time = now;
        }
    }

    pub fn budget_usage(&self) -> f32 {
        let avg = self.average_frametime();
        if self.target_frametime.is_zero() {
            return 0.0;
        }
        avg.as_secs_f32() / self.target_frametime.as_secs_f32()
    }

    pub fn is_stuttering(&self) -> bool {
        if self.frame_times.len() < 10 {
            return false;
        }

        let std_dev = self.std_dev();
        let avg = self.average_frametime().as_secs_f64();

        std_dev > avg * 0.3
    }

    pub fn recent_frame_times(&self) -> impl Iterator<Item = &Duration> {
        self.frame_times.iter().rev().take(60)
    }
}

impl Default for FrameTimer {
    fn default() -> Self {
        Self::new(144)
    }
}

// Rust guideline compliant 2026-02-21
