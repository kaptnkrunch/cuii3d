//! Component storage and trait definitions.
//!
//! Components are plain data types associated with entities.
//! Storage uses a sparse-dense mapping for cache-friendly iteration.

use crate::restir::entity::{Entity, EntityId};
use hashbrown::HashMap;

/// A component is a plain data type that can be attached to entities.
///
/// All components must be `Send + Sync` for parallel rendering systems,
/// and `bytemuck::Pod` for GPU upload.
pub trait Component: Send + Sync + Clone + 'static {}

/// Unique identifier for a component type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ComponentId(pub std::any::TypeId);

impl ComponentId {
    /// Returns the `ComponentId` for a type.
    pub fn of<T: Component>() -> Self {
        Self(std::any::TypeId::of::<T>())
    }
}

/// Dense storage for a single component type.
///
/// Uses a sparse index map from `EntityId` to dense array index,
/// allowing O(1) lookup and cache-friendly iteration.
#[derive(Debug, Clone)]
pub struct Storage<T: Component> {
    /// Maps entity index → dense array index (or `None`).
    sparse: Vec<Option<u32>>,
    /// Dense array of component data.
    dense: Vec<T>,
    /// Maps dense index → entity (for iteration).
    entities: Vec<Entity>,
    /// Reverse map: entity id → dense index (for fast lookup).
    entity_to_dense: HashMap<EntityId, u32>,
}

impl<T: Component> Storage<T> {
    /// Creates an empty storage.
    pub fn new() -> Self {
        Self {
            sparse: Vec::new(),
            dense: Vec::new(),
            entities: Vec::new(),
            entity_to_dense: HashMap::new(),
        }
    }

    /// Inserts or replaces a component for an entity.
    pub fn insert(&mut self, entity: Entity, component: T) {
        if let Some(&dense_idx) = self.entity_to_dense.get(&entity.id) {
            self.dense[dense_idx as usize] = component;
        } else {
            let dense_idx = self.dense.len() as u32;
            // Grow sparse if needed
            if entity.id as usize >= self.sparse.len() {
                self.sparse.resize(entity.id as usize + 1, None);
            }
            self.sparse[entity.id as usize] = Some(dense_idx);
            self.dense.push(component);
            self.entities.push(entity);
            self.entity_to_dense.insert(entity.id, dense_idx);
        }
    }

    /// Removes a component for an entity, returning it if present.
    pub fn remove(&mut self, entity: Entity) -> Option<T> {
        let dense_idx = *self.entity_to_dense.get(&entity.id)?;
        let last_idx = (self.dense.len() - 1) as u32;

        // Swap-remove for O(1) removal
        if dense_idx != last_idx {
            self.dense.swap(dense_idx as usize, last_idx as usize);
            self.entities.swap(dense_idx as usize, last_idx as usize);
            let moved_entity = self.entities[dense_idx as usize];
            self.sparse[moved_entity.id as usize] = Some(dense_idx);
            self.entity_to_dense.insert(moved_entity.id, dense_idx);
        }

        self.sparse[entity.id as usize] = None;
        self.entity_to_dense.remove(&entity.id);
        self.entities.pop();
        self.dense.pop()
    }

    /// Returns a reference to the component for an entity, if present.
    pub fn get(&self, entity: Entity) -> Option<&T> {
        let dense_idx = *self.entity_to_dense.get(&entity.id)?;
        self.dense.get(dense_idx as usize)
    }

    /// Returns a mutable reference to the component for an entity, if present.
    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        let dense_idx = *self.entity_to_dense.get(&entity.id)?;
        self.dense.get_mut(dense_idx as usize)
    }

    /// Returns true if the entity has this component.
    pub fn contains(&self, entity: Entity) -> bool {
        self.entity_to_dense.contains_key(&entity.id)
    }

    /// Returns the number of entities with this component.
    pub fn len(&self) -> usize {
        self.dense.len()
    }

    /// Returns true if no entities have this component.
    pub fn is_empty(&self) -> bool {
        self.dense.is_empty()
    }

    /// Iterates over all (entity, component) pairs.
    pub fn iter(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.entities.iter().copied().zip(self.dense.iter())
    }

    /// Iterates mutably over all (entity, component) pairs.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut T)> {
        self.entities.iter().copied().zip(self.dense.iter_mut())
    }
}

impl<T: Component> Default for Storage<T> {
    fn default() -> Self {
        Self::new()
    }
}


impl Component for () {}
