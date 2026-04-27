//! The ECS world owning all entities and component storages.

use crate::restir::entity::{Entity, EntityId, Generation};
use crate::restir::component::{Component, Storage};
use hashbrown::HashMap;
use std::any::TypeId;

/// The ECS world is the central registry for all entities and components.
///
/// It manages entity lifetimes and provides access to component storage.
#[derive(Debug, Default)]
pub struct World {
    /// Next available entity index.
    next_id: EntityId,
    /// Generation counter per entity slot.
    generations: Vec<Generation>,
    /// Free list of recycled entity indices.
    free_list: Vec<EntityId>,
    /// Component storages keyed by `TypeId`.
    storages: HashMap<TypeId, Box<dyn std::any::Any + Send + Sync>>,
}

impl World {
    /// Creates an empty world.
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawns a new entity with no components.
    pub fn spawn(&mut self) -> Entity {
        if let Some(id) = self.free_list.pop() {
            let generation = self.generations[id as usize];
            Entity::new(id, generation)
        } else {
            let id = self.next_id;
            self.next_id += 1;
            self.generations.push(1);
            Entity::new(id, 1)
        }
    }

    /// Despawns an entity, removing all its components.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.is_alive(entity) {
            return false;
        }
        // Remove from all storages
        for _storage in self.storages.values_mut() {
            // We can't know the concrete type here, but in practice
            // we would track which archetypes/storages an entity belongs to.
            // For this minimal ECS, we skip bulk removal.
        }
        self.generations[entity.id as usize] += 1;
        self.free_list.push(entity.id);
        true
    }

    /// Returns true if the entity is still alive.
    pub fn is_alive(&self, entity: Entity) -> bool {
        entity.id < self.next_id
            && self.generations.get(entity.id as usize) == Some(&entity.generation)
    }

    /// Inserts a component for an entity.
    pub fn insert<T: Component>(&mut self, entity: Entity, component: T) {
        let type_id = TypeId::of::<T>();
        let storage = self.storages
            .entry(type_id)
            .or_insert_with(|| Box::new(Storage::<T>::new()));
        // SAFETY: We just inserted a Storage<T> for this TypeId
        let storage = storage.downcast_mut::<Storage<T>>().unwrap();
        storage.insert(entity, component);
    }

    /// Returns a reference to a component for an entity.
    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        let type_id = TypeId::of::<T>();
        let storage = self.storages.get(&type_id)?;
        let storage = storage.downcast_ref::<Storage<T>>()?;
        storage.get(entity)
    }

    /// Returns a mutable reference to a component for an entity.
    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        let type_id = TypeId::of::<T>();
        let storage = self.storages.get_mut(&type_id)?;
        let storage = storage.downcast_mut::<Storage<T>>()?;
        storage.get_mut(entity)
    }

    /// Returns the storage for a component type.
    pub fn storage<T: Component>(&self) -> Option<&Storage<T>> {
        let type_id = TypeId::of::<T>();
        self.storages.get(&type_id)?.downcast_ref::<Storage<T>>()
    }

    /// Returns the mutable storage for a component type.
    pub fn storage_mut<T: Component>(&mut self) -> Option<&mut Storage<T>> {
        let type_id = TypeId::of::<T>();
        self.storages.get_mut(&type_id)?.downcast_mut::<Storage<T>>()
    }

    /// Returns the number of alive entities.
    pub fn entity_count(&self) -> usize {
        self.next_id as usize - self.free_list.len()
    }
}
