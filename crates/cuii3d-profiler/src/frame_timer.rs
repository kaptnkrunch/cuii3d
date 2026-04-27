// Rust guideline compliant 2026-02-21

//! Frame timer — state that calls L1 math.

use cuii3d_math::stats::fps_avg;
use cuii3d_math::basic;

const FPS_WINDOW: usize = 60;

#[derive(Debug)]
pub struct FrameTimer {
    pub last: std::time::Instant,
    pub frame: u64,
    history: [f32; FPS_WINDOW],
    head: usize,
    count: usize,
    pub dt: f32,
}

impl FrameTimer {
    pub fn new() -> Self {
        Self {
            last: std::time::Instant::now(),
            frame: 0,
            history: [0.0; FPS_WINDOW],
            head: 0,
            count: 0,
            dt: 0.0,
        }
    }

    pub fn tick(&mut self) -> f32 {
        let now = std::time::Instant::now();
        let dt = (now - self.last)
            .as_secs_f32()
            .min(0.1);
        self.last = now;
        self.dt = dt;
        self.frame = self.frame + 1;

        self.history[self.head] = dt;
        self.head = (self.head + 1) % FPS_WINDOW;
        if self.count < FPS_WINDOW {
            self.count = self.count + 1;
        }

        dt
    }

    pub fn fps_instant(&self) -> f32 {
        if self.dt > 0.0 { 1.0 / self.dt } else { 0.0 }
    }

    pub fn fps_avg(&self) -> f32 {
        fps_avg(&self.history, self.count)
    }

    pub fn elapsed(&self) -> std::time::Duration {
        self.last.elapsed()
    }
}

impl Default for FrameTimer {
    fn default() -> Self {
        Self::new()
    }
}