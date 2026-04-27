//! Query system for iterating over component combinations.
//!
//! Queries allow efficient, cache-friendly iteration over entities
//! that have a specific set of components.

use crate::restir::entity::Entity;
use crate::restir::component::Component;
use crate::restir::world::World;

/// A query for entities with components `(T1, T2, ...)`.
///
/// Currently supports up to 2 components for simplicity.
/// In a full implementation, this would use macros for arbitrary arity.
pub struct Query<'w, T1: Component, T2: Component = ()> {
    _world: &'w World,
    _phantom: std::marker::PhantomData<(T1, T2)>,
}

impl<'w, T1: Component, T2: Component> Query<'w, T1, T2> {
    /// Creates a new query against the world.
    pub fn new(world: &'w World) -> Self {
        Self { _world: world, _phantom: std::marker::PhantomData }
    }

    /// Iterates over all matching entities.
    pub fn iter(&self) -> QueryIter<'w, T1, T2> {
        QueryIter::new(self._world)
    }
}

/// Iterator over query results.
pub struct QueryIter<'w, T1: Component, T2: Component> {
    _world: &'w World,
    storage1: Option<&'w crate::restir::component::Storage<T1>>,
    storage2: Option<&'w crate::restir::component::Storage<T2>>,
    index: usize,
}

impl<'w, T1: Component, T2: Component> QueryIter<'w, T1, T2> {
    fn new(world: &'w World) -> Self {
        let storage1 = world.storage::<T1>();
        let storage2 = if std::any::TypeId::of::<T2>() != std::any::TypeId::of::<()>() {
            world.storage::<T2>()
        } else {
            None
        };
        Self { _world: world, storage1, storage2, index: 0 }
    }
}

impl<'w, T1: Component, T2: Component> Iterator for QueryIter<'w, T1, T2> {
    type Item = (Entity, &'w T1, Option<&'w T2>);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let storage1 = self.storage1?;
            if self.index >= storage1.len() {
                return None;
            }
            let (entity, c1) = storage1.iter().nth(self.index)?;
            self.index += 1;

            // If T2 is not (), check that entity has T2
            if let Some(storage2) = self.storage2 {
                if let Some(c2) = storage2.get(entity) {
                    return Some((entity, c1, Some(c2)));
                }
                // Entity doesn't have T2, skip
            } else {
                return Some((entity, c1, None));
            }
        }
    }
}
