//! Asset Streaming Foundation
//!
//! Implements asynchronous loading, priority-based scheduling, and LRU eviction
//! for meshes, textures, SDF primitives, and materials.
//!
//! Rust guideline compliant 2026-02-21

use parking_lot::RwLock;
use std::any::Any;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::oneshot;

/// Trait for procedurally generating assets to reduce VRAM pressure.
pub trait ProceduralGenerator<T: Send + Sync + Clone + 'static>: Send + Sync {
    fn generate(&self, id: &str) -> Result<(Arc<T>, u64), String>;
}

/// Registry for procedural asset generators.
pub struct ProceduralRegistry {
    generators: HashMap<String, Arc<dyn Any + Send + Sync>>,
}

struct GeneratorWrapper<T: 'static> {
    generator: Arc<dyn ProceduralGenerator<T>>,
}

impl ProceduralRegistry {
    pub fn new() -> Self {
        Self {
            generators: HashMap::new(),
        }
    }

    pub fn register<T, G>(&mut self, asset_type: String, generator: G)
    where
        T: Send + Sync + Clone + 'static,
        G: ProceduralGenerator<T> + 'static + Send + Sync,
    {
        let wrapper = GeneratorWrapper {
            generator: Arc::new(generator),
        };
        self.generators.insert(asset_type, Arc::new(wrapper));
    }

    pub fn get_generator<T>(&self, asset_type: &str) -> Option<Arc<dyn ProceduralGenerator<T>>>
    where
        T: Send + Sync + Clone + 'static,
    {
        self.generators
            .get(asset_type)
            .and_then(|g| g.downcast_ref::<GeneratorWrapper<T>>())
            .map(|w| Arc::clone(&w.generator))
    }
}

/// Current status of a requested asset.
#[derive(Clone, Debug)]
pub enum AssetStatus<T: Send + Sync + Clone + 'static> {
    Pending,
    Loading,
    Loaded(Arc<T>),
    Evicted,
    Failed(String),
}

/// A handle to an asset that may be loaded asynchronously.
#[derive(Clone, Debug)]
pub struct AssetHandle<T: Send + Sync + Clone + 'static> {
    pub id: String,
    pub status: Arc<RwLock<AssetStatus<T>>>,
}

impl<T: Send + Sync + Clone + 'static> AssetHandle<T> {
    pub fn new(id: String) -> Self {
        Self {
            id,
            status: Arc::new(RwLock::new(AssetStatus::Pending)),
        }
    }

    pub fn status(&self) -> AssetStatus<T> {
        self.status.read().clone()
    }

    pub fn is_loaded(&self) -> bool {
        matches!(&*self.status.read(), AssetStatus::Loaded(_))
    }

    pub fn get(&self) -> Option<Arc<T>> {
        if let AssetStatus::Loaded(asset) = &*self.status.read() {
            Some(Arc::clone(asset))
        } else {
            None
        }
    }

    pub(crate) fn update_status(&self, new_status: AssetStatus<T>) {
        *self.status.write() = new_status;
    }
}

/// Priority level for asset loading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

/// A request to load an asset.
pub struct AssetRequest {
    pub id: String,
    pub priority: Priority,
    pub load_fn: Box<dyn FnOnce() -> Result<(Box<dyn Any + Send + Sync>, u64), String> + Send>,
    pub on_complete: Box<dyn FnOnce(Result<Box<dyn Any + Send + Sync>, String>) + Send>,
}

/// Manages VRAM budget and LRU eviction.
pub struct VramCache {
    target_budget: u64,
    hard_limit: u64,
    current_usage: u64,
    access_order: VecDeque<String>,
    asset_sizes: HashMap<String, u64>,
}

impl VramCache {
    pub fn new(target_budget: u64, hard_limit: u64) -> Self {
        Self {
            target_budget,
            hard_limit,
            current_usage: 0,
            access_order: VecDeque::new(),
            asset_sizes: HashMap::new(),
        }
    }

    pub fn touch(&mut self, id: &str) {
        if let Some(pos) = self.access_order.iter().position(|x| x == id) {
            self.access_order.remove(pos);
        }
        self.access_order.push_back(id.to_string());
    }

    pub fn record_allocation(&mut self, id: String, size: u64) {
        self.current_usage += size;
        self.asset_sizes.insert(id.clone(), size);
        self.access_order.push_back(id);
    }

    pub fn record_eviction(&mut self, id: &str) -> Option<u64> {
        if let Some(size) = self.asset_sizes.remove(id) {
            self.current_usage -= size;
            self.access_order.retain(|x| x != id);
            Some(size)
        } else {
            None
        }
    }

    pub fn needs_aggressive_eviction(&self) -> bool {
        self.current_usage > self.hard_limit
    }

    pub fn needs_gradual_eviction(&self) -> bool {
        self.current_usage > self.target_budget
    }

    pub fn get_next_eviction_target(&mut self) -> Option<String> {
        self.access_order.pop_front()
    }

    pub fn current_usage(&self) -> u64 {
        self.current_usage
    }
}

/// Handles background loading and prioritization.
pub struct StreamingScheduler {
    queue: VecDeque<AssetRequest>,
    active_loads: Vec<(
        oneshot::Receiver<Result<(String, Box<dyn Any + Send + Sync>, u64), String>>,
        usize,
    )>,
    pub cache: VramCache,
    pub procedural_registry: ProceduralRegistry,
    completions:
        HashMap<String, Box<dyn FnOnce(Result<Box<dyn Any + Send + Sync>, String>) + Send>>,
}

impl StreamingScheduler {
    pub fn new(target_budget: u64, hard_limit: u64) -> Self {
        Self {
            queue: VecDeque::new(),
            active_loads: Vec::new(),
            cache: VramCache::new(target_budget, hard_limit),
            procedural_registry: ProceduralRegistry::new(),
            completions: HashMap::new(),
        }
    }

    pub fn update_priorities(&mut self, quality: Priority) {
        self.queue.make_contiguous().sort_by(|a, b| {
            let p_a = if a.priority < quality {
                quality
            } else {
                a.priority
            };
            let p_b = if b.priority < quality {
                quality
            } else {
                b.priority
            };
            p_b.cmp(&p_a)
        });
    }

    pub fn request_procedural_asset<T: Send + Sync + Clone + 'static>(
        &mut self,
        asset_type: String,
        id: String,
        priority: Priority,
        handle: AssetHandle<T>,
    ) -> Result<(), String> {
        let generator = self
            .procedural_registry
            .get_generator::<T>(&asset_type)
            .ok_or_else(|| format!("No generator for type {}", asset_type))?;

        let generator = Arc::clone(&generator);
        let id_clone = id.clone();
        let load_fn = Box::new(move || generator.generate(&id_clone));

        self.request_asset(id, priority, handle, load_fn);
        Ok(())
    }

    pub fn request_asset<T: Send + Sync + Clone + 'static>(
        &mut self,
        id: String,
        priority: Priority,
        handle: AssetHandle<T>,
        load_fn: Box<dyn FnOnce() -> Result<(Arc<T>, u64), String> + Send>,
    ) {
        let handle_clone = handle.clone();

        let on_complete =
            Box::new(
                move |result: Result<Box<dyn Any + Send + Sync>, String>| match result {
                    Ok(any_asset) => {
                        if let Some(asset) = any_asset.downcast_ref::<Arc<T>>() {
                            handle_clone.update_status(AssetStatus::Loaded(Arc::clone(asset)));
                        }
                    }
                    Err(e) => {
                        handle_clone.update_status(AssetStatus::Failed(e));
                    }
                },
            );

        let request = AssetRequest {
            id: id.clone(),
            priority,
            load_fn: Box::new(move || {
                let res = load_fn();
                res.map(|(asset, size)| (Box::new(asset) as Box<dyn Any + Send + Sync>, size))
            }),
            on_complete,
        };

        if priority == Priority::Critical {
            self.queue.push_front(request);
        } else {
            self.queue.push_back(request);
            self.queue
                .make_contiguous()
                .sort_by(|a, b| b.priority.cmp(&a.priority));
        }
    }

    pub fn tick(&mut self) {
        let mut completed = Vec::new();

        // Process completed loads using try_recv inside a loop that can mutate
        let mut still_pending = Vec::new();
        std::mem::swap(&mut still_pending, &mut self.active_loads);

        for (mut rx, idx) in still_pending {
            match rx.try_recv() {
                Ok(Ok(res)) => {
                    completed.push(res);
                }
                _ => {
                    self.active_loads.push((rx, idx));
                }
            }
        }

        for (id, asset, size) in completed {
            self.cache.record_allocation(id.clone(), size);
            if let Some(completion) = self.completions.remove(&id) {
                completion(Ok(asset));
            }
        }

        while self.active_loads.len() < 4 && !self.queue.is_empty() {
            if let Some(req) = self.queue.pop_front() {
                let (tx, rx) = oneshot::channel();
                let load_fn = req.load_fn;
                let id = req.id.clone();
                let on_complete = req.on_complete;

                self.completions.insert(id.clone(), on_complete);

                tokio::task::spawn_blocking(move || {
                    let result = load_fn();
                    match result {
                        Ok((asset, size)) => {
                            let _ = tx.send(Ok((id, asset, size)));
                        }
                        Err(e) => {
                            let _ = tx.send(Err(e));
                        }
                    }
                });
                self.active_loads.push((rx, self.active_loads.len()));
            }
        }

        if self.cache.needs_aggressive_eviction() {
            while self.cache.needs_aggressive_eviction() {
                if let Some(id) = self.cache.get_next_eviction_target() {
                    self.cache.record_eviction(&id);
                } else {
                    break;
                }
            }
        } else if self.cache.needs_gradual_eviction() {
            if let Some(id) = self.cache.get_next_eviction_target() {
                self.cache.record_eviction(&id);
            }
        }
    }
}
