//! Networking utilities for timestamping and buffer management.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

/// A generic ring buffer based on VecDeque.
#[derive(Debug, Clone)]
pub struct RingBuffer<T> {
    buffer: VecDeque<T>,
    max_size: usize,
}

impl<T> RingBuffer<T> {
    /// Creates a new RingBuffer with the specified maximum size.
    pub fn new(max_size: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(max_size),
            max_size,
        }
    }

    /// Pushes an item to the back of the buffer, removing the oldest item if full.
    pub fn push(&mut self, item: T) {
        if self.buffer.len() >= self.max_size {
            self.buffer.pop_front();
        }
        self.buffer.push_back(item);
    }

    /// Pushes an item to the front of the buffer.
    pub fn push_front(&mut self, item: T) {
        self.buffer.push_front(item);
    }

    /// Removes and returns the oldest item from the buffer.
    pub fn pop_front(&mut self) -> Option<T> {
        self.buffer.pop_front()
    }

    /// Returns a reference to the most recent item.
    pub fn back(&self) -> Option<&T> {
        self.buffer.back()
    }

    /// Returns an iterator over the buffer's elements.
    pub fn iter(&self) -> std::collections::vec_deque::Iter<'_, T> {
        self.buffer.iter()
    }

    /// Returns the number of items currently in the buffer.
    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    /// Checks if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    /// Clears all items from the buffer.
    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

/// Returns the current Unix timestamp in seconds as a f64.
pub fn current_timestamp() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}
