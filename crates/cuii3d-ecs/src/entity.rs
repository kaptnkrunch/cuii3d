//! Entity module - defines Entity type with generation-based validation
//!
//! Entity ID format: [generation: 20 bits][index: 12 bits]
//! This allows O(1) validation without HashMap lookups

use std::fmt;

pub const INDEX_BITS: u32 = 12;
pub const INDEX_MASK: u32 = (1 << INDEX_BITS) - 1;
pub const MAX_ENTITIES: u32 = 1 << INDEX_BITS;

pub const GENERATION_BITS: u32 = 20;
pub const GENERATION_MASK: u32 = (1 << GENERATION_BITS) - 1;

pub const INVALID_ENTITY: u32 = u32::MAX;

fn pack_entity(index: u32, generation: u32) -> u32 {
    (generation << INDEX_BITS) | (index & INDEX_MASK)
}

pub fn unpack_index(entity: u32) -> u32 {
    entity & INDEX_MASK
}

pub fn unpack_generation(entity: u32) -> u32 {
    (entity >> INDEX_BITS) & GENERATION_MASK
}

/// Type alias for Entity ID - using packed u32 (index + generation)
pub type Entity = u32;

/// Get the index portion of an entity ID
#[inline]
pub fn entity_index(entity: Entity) -> u32 {
    unpack_index(entity)
}

/// Get the generation portion of an entity ID
#[inline]
pub fn entity_generation(entity: Entity) -> u32 {
    unpack_generation(entity)
}

/// Create a new entity ID from index and generation
#[inline]
pub fn make_entity(index: u32, generation: u32) -> Entity {
    pack_entity(index, generation)
}

/// Check if entity is valid (not equal to INVALID_ENTITY)
#[inline]
pub fn is_valid(entity: Entity) -> bool {
    entity != INVALID_ENTITY
}

pub fn handle_new<T>(id: u64) -> crate::ecs_types::Handle<T> {
    crate::ecs_types::Handle {
        id,
        _phantom: std::marker::PhantomData,
    }
}

/// Entity ID wrapper that provides type-safe entity handling with generation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId(Entity);

impl EntityId {
    pub fn new(index: u32, generation: u32) -> Self {
        EntityId(pack_entity(index, generation))
    }

    pub fn index(self) -> u32 {
        unpack_index(self.0)
    }

    pub fn generation(self) -> u32 {
        unpack_generation(self.0)
    }

    pub fn is_valid(self) -> bool {
        self.0 != INVALID_ENTITY
    }
}

impl Default for EntityId {
    fn default() -> Self {
        EntityId(INVALID_ENTITY)
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Entity(idx={}, gen={})", self.index(), self.generation())
    }
}

impl From<u32> for EntityId {
    fn from(id: u32) -> Self {
        EntityId(id)
    }
}

impl From<EntityId> for u32 {
    fn from(id: EntityId) -> Self {
        id.0
    }
}
