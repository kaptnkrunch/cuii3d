use crate::memory_tracker::MemoryCategory;
use crate::memory_tracker::ResourceTracker;
use std::ops::Deref;
use std::sync::{Arc, Mutex};

pub struct GpuResource<T> {
    resource: Arc<T>,
    id: u64,
    tracker: Arc<Mutex<ResourceTracker>>,
    profiler: Arc<Mutex<MemoryProfiler>>,
    size: u64,
    category: MemoryCategory,
}

impl<T> GpuResource<T> {
    pub fn new(
        resource: T,
        id: u64,
        tracker: Arc<Mutex<ResourceTracker>>,
        profiler: Arc<Mutex<MemoryProfiler>>,
        size: u64,
        category: MemoryCategory,
    ) -> Self {
        Self {
            resource: Arc::new(resource),
            id,
            tracker,
            profiler,
            size,
            category,
        }
    }

    pub fn get(&self) -> &T {
        &self.resource
    }

    pub fn arc(&self) -> Arc<T> {
        Arc::clone(&self.resource)
    }
}

impl<T> Deref for GpuResource<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.resource
    }
}

impl<T> Drop for GpuResource<T> {
    fn drop(&mut self) {
        if let Ok(mut tracker) = self.tracker.lock() {
            tracker.untrack(self.id);
        }
        if let Ok(mut profiler) = self.profiler.lock() {
            profiler.deallocate_generic(self.size, self.category);
        }
    }
}

impl<T> std::fmt::Debug for GpuResource<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuResource")
            .field("id", &self.id)
            .field("category", &self.category)
            .finish()
    }
}

impl<T> Clone for GpuResource<T> {
    fn clone(&self) -> Self {
        Self {
            resource: Arc::clone(&self.resource),
            id: self.id,
            tracker: Arc::clone(&self.tracker),
            profiler: Arc::clone(&self.profiler),
            size: self.size,
            category: self.category,
        }
    }
}

// Deallocate generic (for MemoryProfiler)
trait DeallocateGeneric {
    fn deallocate_generic(&mut self, size: u64, category: MemoryCategory);
}

impl DeallocateGeneric for MemoryProfiler {
    fn deallocate_generic(&mut self, size: u64, category: MemoryCategory) {
        self.current_usage -= size;
        if let Some(cat_usage) = self.category_usage.get_mut(&category) {
            *cat_usage = cat_usage.saturating_sub(size);
        }
    }
}
