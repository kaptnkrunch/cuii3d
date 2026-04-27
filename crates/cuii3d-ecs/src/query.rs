//! Query module - for querying entities with specific component types

use crate::entity::Entity;
use crate::world::World;

/// Trait for types that can be fetched from the World for a given entity.
pub trait QueryComponents<'a>: 'static {
    type Item: 'a;
    fn fetch(world: &'a World, entity: Entity) -> Option<Self::Item>;
}

impl<'a, T: 'static> QueryComponents<'a> for (T,) {
    type Item = &'a T;
    fn fetch(world: &'a World, entity: Entity) -> Option<Self::Item> {
        world.get::<T>(entity)
    }
}

impl<'a, T1: 'static, T2: 'static> QueryComponents<'a> for (T1, T2) {
    type Item = (&'a T1, &'a T2);
    fn fetch(world: &'a World, entity: Entity) -> Option<Self::Item> {
        let c1 = world.get::<T1>(entity)?;
        let c2 = world.get::<T2>(entity)?;
        Some((c1, c2))
    }
}

/// Generic query for iterating over entities with specific component types.
pub struct Query<'a, C: QueryComponents<'a>> {
    world: &'a World,
    _phantom: std::marker::PhantomData<C>,
}

impl<'a, C: QueryComponents<'a>> Query<'a, C> {
    pub fn new(world: &'a World) -> Self {
        Query {
            world,
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn iter(&self) -> QueryIter<'a, C> {
        QueryIter {
            world: self.world,
            index: 0,
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn first(&self) -> Option<(Entity, C::Item)> {
        self.iter().next()
    }

    pub fn count(&self) -> usize {
        self.iter().count()
    }
}

pub struct QueryIter<'a, C: QueryComponents<'a>> {
    world: &'a World,
    index: usize,
    _phantom: std::marker::PhantomData<C>,
}

impl<'a, C: QueryComponents<'a>> Iterator for QueryIter<'a, C> {
    type Item = (Entity, C::Item);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let entities = self.world.entities();
            if self.index >= entities.len() {
                return None;
            }

            let entity = entities[self.index];
            self.index += 1;

            if let Some(item) = C::fetch(self.world, entity) {
                return Some((entity, item));
            }
        }
    }
}
