//! World module - ECS World with component storage and generation-based entity validation

use std::any::{Any, TypeId};
use std::collections::{HashMap, HashSet};

use crate::component::ComponentVec;
use crate::entity::{entity_generation, entity_index, is_valid, make_entity, Entity};
use crate::query::{Query};

/// Type-erased component storage for dynamic component management
trait AnyComponentStorage: Any {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn remove_entity(&mut self, entity: Entity);
}

/// Marker type for thread-safe component storage
pub struct ThreadSafe;

impl<T: 'static> AnyComponentStorage for ComponentVec<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn remove_entity(&mut self, entity: Entity) {
        let index = entity_index(entity);
        self.remove(index);
    }
}

/// The ECS World - manages all entities and components with generation validation
pub struct World {
    /// Next available index (for new allocations)
    next_index: u32,
    /// Free indices available for reuse
    free_list: Vec<u32>,
    /// Ordered list for deterministic iteration (packed entity IDs)
    alive: Vec<Entity>,
    /// HashSet of indices for O(1) membership queries
    alive_indices: HashSet<u32>,
    /// Generations per index (for validation)
    pub generations: Vec<u32>,
    component_storages: HashMap<TypeId, Box<dyn AnyComponentStorage>>,
}

unsafe impl Send for World {}
unsafe impl Sync for World {}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    pub fn new() -> World {
        World {
            next_index: 0,
            free_list: Vec::new(),
            alive: Vec::new(),
            alive_indices: HashSet::new(),
            generations: Vec::new(),
            component_storages: HashMap::new(),
        }
    }

    /// Create a new entity with generation-based validation
    pub fn spawn(&mut self) -> Entity {
        // Prefer reusing a freed index if available
        let index = self.free_list.pop().unwrap_or_else(|| {
            let idx = self.next_index;
            self.next_index += 1;
            idx
        });

        let generation = self.generations.get(index as usize).copied().unwrap_or(0);
        let entity = make_entity(index, generation);

        self.alive.push(entity);
        self.alive_indices.insert(index);

        // Ensure generation is in the vec for is_alive validation
        if index as usize >= self.generations.len() {
            self.generations.resize(index as usize + 1, 0);
        }

        entity
    }

    /// Destroy an entity — O(1) lookup, increments generation for reuse
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !is_valid(entity) {
            return false;
        }

        let index = entity_index(entity);
        let expected_gen = entity_generation(entity);

        // Verify generation matches
        let current_gen = self.generations.get(index as usize).copied().unwrap_or(0);
        if current_gen != expected_gen {
            return false; // Entity has been reused
        }

        if !self.alive_indices.remove(&index) {
            return false;
        }

        // swap_remove is O(1) but unordered; acceptable for ECS iteration
        if let Some(pos) = self.alive.iter().position(|&e| entity_index(e) == index) {
            self.alive.swap_remove(pos);
        }

        // Increment generation for this index
        let new_gen = current_gen + 1;
        self.generations[index as usize] = new_gen;

        // Add to free list for reuse
        self.free_list.push(index);

        for storage in self.component_storages.values_mut() {
            storage.remove_entity(index);
        }
        true
    }

    /// Check if entity is alive with generation validation — O(1)
    pub fn is_alive(&self, entity: Entity) -> bool {
        if !is_valid(entity) {
            return false;
        }

        let index = entity_index(entity);
        let expected_gen = entity_generation(entity);

        // Check if index is alive AND generation matches
        self.alive_indices.contains(&index)
            && self.generations.get(index as usize).copied() == Some(expected_gen)
    }

    /// Get current generation for an index
    pub fn generation(&self, index: u32) -> u32 {
        self.generations.get(index as usize).copied().unwrap_or(0)
    }

    /// Get all alive entities
    pub fn entities(&self) -> &[Entity] {
        &self.alive
    }

    /// Insert a component for an entity
    pub fn insert<T: 'static>(&mut self, entity: Entity, component: T) {
        let index = entity_index(entity);
        let type_id = TypeId::of::<T>();

        let storage = self
            .component_storages
            .entry(type_id)
            .or_insert_with(|| Box::new(ComponentVec::<T>::new()));

        let storage = storage
            .as_any_mut()
            .downcast_mut::<ComponentVec<T>>()
            .unwrap_or_else(|| {
                panic!(
                    "Component storage type mismatch for TypeId {:?} (type name: {}). \
                     Two different component types produced the same TypeId, which should \
                     be impossible — this is a compiler or unsafe-code bug.",
                    type_id,
                    std::any::type_name::<T>()
                )
            });

        storage.insert(index, component);
    }

    /// Get a reference to the component storage for a type
    pub fn storage<T: 'static>(&self) -> Option<&ComponentVec<T>> {
        self.get_storage::<T>()
    }

    /// Get a mutable reference to the component storage for a type
    pub fn storage_mut<T: 'static>(&mut self) -> Option<&mut ComponentVec<T>> {
        self.get_storage_mut::<T>()
    }

    fn get_storage<T: 'static>(&self) -> Option<&ComponentVec<T>> {
        let type_id = TypeId::of::<T>();
        self.component_storages
            .get(&type_id)
            .and_then(|s| s.as_any().downcast_ref::<ComponentVec<T>>())
    }

    fn get_storage_mut<T: 'static>(&mut self) -> Option<&mut ComponentVec<T>> {
        let type_id = TypeId::of::<T>();
        self.component_storages
            .get_mut(&type_id)
            .and_then(|s| s.as_any_mut().downcast_mut::<ComponentVec<T>>())
    }

    /// Get a component reference
    pub fn get<T: 'static>(&self, entity: Entity) -> Option<&T> {
        let index = entity_index(entity);
        self.get_storage::<T>()?.get(index)
    }

    /// Get a component mutable reference
    pub fn get_mut<T: 'static>(&mut self, entity: Entity) -> Option<&mut T> {
        let index = entity_index(entity);
        self.get_storage_mut::<T>()?.get_mut(index)
    }

    /// Check if entity has component
    pub fn has<T: 'static>(&self, entity: Entity) -> bool {
        let index = entity_index(entity);
        self.get_storage::<T>().map(|s| s.contains(index)).unwrap_or(false)
    }

    /// Remove a component
    pub fn remove<T: 'static>(&mut self, entity: Entity) -> Option<T> {
        let index = entity_index(entity);
        self.get_storage_mut::<T>()?.remove(index)
    }

    /// Query entities with specific component types
    pub fn query<T: 'static>(&self) -> Query<'_, (T,)> {
        Query::new(self)
    }

    /// Query entities with two component types
    pub fn query2<T1: 'static, T2: 'static>(&self) -> Query<'_, (T1, T2)> {
        Query::new(self)
    }

    /// Get entity count
    pub fn entity_count(&self) -> usize {
        self.alive.len()
    }

    /// Clear all entities and components
    pub fn clear(&mut self) {
        self.alive.clear();
        self.alive_indices.clear();
        self.generations.clear();
        self.free_list.clear();
        self.component_storages.clear();
        self.next_index = 0;
    }
}
