use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub struct TripleBuffer<T> {
    buffers: [T; 3],
    write_index: Arc<AtomicUsize>,
    read_index: Arc<AtomicUsize>,
    render_index: Arc<AtomicUsize>,
}

impl<T: Default> TripleBuffer<T> {
    pub fn new() -> Self {
        Self {
            buffers: [T::default(), T::default(), T::default()],
            write_index: Arc::new(AtomicUsize::new(0)),
            read_index: Arc::new(AtomicUsize::new(0)),
            render_index: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn get_write_buffer(&self) -> &T {
        let idx = self.write_index.load(Ordering::Acquire);
        &self.buffers[idx]
    }

    pub fn get_read_buffer(&self) -> &T {
        let idx = self.read_index.load(Ordering::Acquire);
        &self.buffers[idx]
    }

    pub fn get_render_buffer(&self) -> &T {
        let idx = self.render_index.load(Ordering::Acquire);
        &self.buffers[idx]
    }

    pub fn swap_write(&self) {
        let current = self.write_index.load(Ordering::Acquire);
        let next = (current + 1) % 3;
        self.write_index.store(next, Ordering::Release);
    }

    pub fn swap_read(&self) {
        let write_idx = self.write_index.load(Ordering::Acquire);
        let read_idx = self.read_index.load(Ordering::Acquire);

        if write_idx != read_idx {
            self.read_index.store(write_idx, Ordering::Release);
        }
    }

    pub fn swap_render(&self) {
        let read_idx = self.read_index.load(Ordering::Acquire);
        let render_idx = self.render_index.load(Ordering::Acquire);

        if read_idx != render_idx {
            self.render_index.store(read_idx, Ordering::Release);
        }
    }

    pub fn is_write_buffer_ready(&self) -> bool {
        let write_idx = self.write_index.load(Ordering::Acquire);
        let read_idx = self.read_index.load(Ordering::Acquire);
        let render_idx = self.render_index.load(Ordering::Acquire);

        write_idx != read_idx && write_idx != render_idx
    }
}

impl<T> Default for TripleBuffer<T>
where
    T: Default,
{
    fn default() -> Self {
        Self::new()
    }
}

pub struct StagingBuffer<T> {
    data: Option<T>,
    ready: bool,
}

impl<T> StagingBuffer<T> {
    pub fn new() -> Self {
        Self {
            data: None,
            ready: false,
        }
    }

    pub fn write(&mut self, data: T) {
        self.data = Some(data);
        self.ready = true;
    }

    pub fn take(&mut self) -> Option<T> {
        if self.ready {
            self.ready = false;
            self.data.take()
        } else {
            None
        }
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }
}

impl<T> Default for StagingBuffer<T> {
    fn default() -> Self {
        Self::new()
    }
}

// Rust guideline compliant 2026-02-21
