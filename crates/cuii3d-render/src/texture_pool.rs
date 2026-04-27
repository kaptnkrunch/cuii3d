//! LRU-based texture pooling system for efficient texture reuse and memory management
//!
//! This module provides a `TexturePool` that manages a fixed number of `TextureView`
//! resources using a Least Recently Used (LRU) eviction policy to limit GPU memory usage.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

/// LRU Texture Pool for efficient texture reuse and memory management.
///
/// The pool maintains a fixed capacity of textures. When the capacity is reached,
/// the least recently used texture is evicted to make room for new ones.
///
/// # Complexity
/// - `get_texture`: O(N) where N is the pool size (due to `VecDeque` search).
/// - `insert_texture`: O(N) where N is the pool size (due to `VecDeque` search).
/// - `evict_lru`: O(1).
pub struct TexturePool<V> {
    budget_bytes: u64,
    current_bytes: u64,
    textures: HashMap<String, (Arc<V>, u64)>,
    lru_order: VecDeque<String>,
    eviction_count: u64,
}

impl<V> TexturePool<V> {
    /// Creates a new `TexturePool` with the specified byte budget.
    pub fn new(budget_bytes: u64) -> Self {
        Self {
            budget_bytes,
            current_bytes: 0,
            textures: HashMap::new(),
            lru_order: VecDeque::new(),
            eviction_count: 0,
        }
    }

    /// Retrieves a texture from the pool and marks it as most recently used.
    pub fn get_texture(&mut self, id: &str) -> Option<Arc<V>> {
        if let Some((texture, _size)) = self.textures.get(id) {
            if let Some(pos) = self.lru_order.iter().position(|k| k == id) {
                self.lru_order.remove(pos);
            }
            self.lru_order.push_front(id.to_string());
            Some(texture.clone())
        } else {
            None
        }
    }

    /// Inserts a texture into the pool, evicting LRU textures if budget is exceeded.
    pub fn insert_texture(&mut self, id: &str, tex: Arc<V>, size: u64) {
        if let Some((_old_tex, old_size)) = self.textures.insert(id.to_string(), (tex, size)) {
            self.current_bytes = self.current_bytes - old_size + size;
            if let Some(pos) = self.lru_order.iter().position(|k| k == id) {
                self.lru_order.remove(pos);
            }
        } else {
            self.current_bytes += size;
            self.lru_order.push_front(id.to_string());
        }

        while self.current_bytes > self.budget_bytes && !self.lru_order.is_empty() {
            self.evict_lru();
        }
    }

    /// Evicts the least recently used texture from the pool.
    pub fn evict_lru(&mut self) {
        if let Some(oldest_key) = self.lru_order.pop_back() {
            if let Some((_, size)) = self.textures.remove(&oldest_key) {
                self.current_bytes -= size;
                self.eviction_count += 1;
            }
        }
    }

    /// Gets a texture from the pool or inserts it using the provided factory function.
    pub fn get_or_insert<F>(&mut self, id: &str, size: u64, factory: F) -> Arc<V>
    where
        F: FnOnce() -> Arc<V>,
    {
        if let Some(tex) = self.get_texture(id) {
            return tex;
        }
        let tex = factory();
        self.insert_texture(id, tex.clone(), size);
        tex
    }

    /// Removes a texture from the pool.
    pub fn remove(&mut self, id: &str) -> bool {
        if let Some((_, size)) = self.textures.remove(id) {
            self.current_bytes -= size;
            if let Some(pos) = self.lru_order.iter().position(|k| k == id) {
                self.lru_order.remove(pos);
            }
            true
        } else {
            false
        }
    }

    /// Clears all textures from the pool.
    pub fn clear(&mut self) {
        self.textures.clear();
        self.lru_order.clear();
        self.current_bytes = 0;
    }

    /// Returns the current number of textures in the pool.
    pub fn size(&self) -> usize {
        self.textures.len()
    }

    /// Returns the maximum byte budget of the pool.
    pub fn budget(&self) -> u64 {
        self.budget_bytes
    }

    /// Returns total number of textures evicted from the pool.
    pub fn eviction_count(&self) -> u64 {
        self.eviction_count
    }
}
