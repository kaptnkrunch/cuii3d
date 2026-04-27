// Rust guideline compliant 2026-02-21

//! Profiler — state wrapper around L1 math.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use cuii3d_math::stats::LabelStats;
use cuii3d_math::stats::ProfilerStats;
use cuii3d_math::stats::stats_from_us;
use cuii3d_math::basic;

#[derive(Debug, Clone, Copy)]
pub struct FrameTime {
    pub total_ms: f32,
    pub cpu_ms: f32,
    pub gpu_ms: f32,
    pub render_ms: f32,
    pub physics_ms: f32,
    pub audio_ms: f32,
    pub network_ms: f32,
    pub script_ms: f32,
}

#[derive(Debug, Clone)]
struct RawSpan {
    label: &'static str,
    duration_us: u32,
}

pub struct Span<'a> {
    label: &'static str,
    start: Instant,
    profiler: &'a Profiler,
}

impl Drop for Span<'_> {
    fn drop(&mut self) {
        let us = self.start.elapsed().as_micros() as u32;
        self.profiler.record(self.label, us);
    }
}

pub struct Profiler {
    history_frames: usize,
    current: RefCell<Vec<RawSpan>>,
    history: RefCell<HashMap<&'static str, Vec<u32>>>,
    frame_idx: RefCell<usize>,
    pub total_frames: RefCell<u64>,
}

impl Profiler {
    pub fn new(history_frames: usize) -> Self {
        assert!(history_frames > 0, "history_frames must be at least 1");
        Self {
            history_frames,
            current: RefCell::new(Vec::with_capacity(64)),
            history: RefCell::new(HashMap::new()),
            frame_idx: RefCell::new(0),
            total_frames: RefCell::new(0),
        }
    }

    pub fn begin_frame(&self) {
        self.current.borrow_mut().clear();
    }

    pub fn end_frame(&self) {
        let spans = self.current.borrow();
        let mut history = self.history.borrow_mut();
        let frame_idx = *self.frame_idx.borrow();

        for span in spans.iter() {
            let ring = history
                .entry(span.label)
                .or_insert_with(|| vec![0u32; self.history_frames]);
            ring[frame_idx % self.history_frames] = span.duration_us;
        }

        *self.frame_idx.borrow_mut() = (frame_idx + 1) % self.history_frames;
        *self.total_frames.borrow_mut() = *self.total_frames.borrow() + 1;
    }

    pub fn span(&self, label: &'static str) -> Span<'_> {
        Span {
            label,
            start: Instant::now(),
            profiler: self,
        }
    }

    pub fn stats(&self) -> ProfilerStats {
        stats_from_us(&self.history.borrow(), self.history_frames)
    }

    pub fn record_frame(&self, _frame_time: FrameTime) {
        let mut total = self.total_frames.borrow_mut();
        *total = *total + 1;
    }

    fn record(&self, label: &'static str, duration_us: u32) {
        self.current
            .borrow_mut()
            .push(RawSpan { label, duration_us });
    }
}