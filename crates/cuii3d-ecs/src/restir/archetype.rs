//! Archetype-based entity grouping.
//!
//! An archetype is a unique combination of component types.
//! Entities with the same archetype are stored together for
//! cache-friendly iteration.

use crate::restir::component::ComponentId;

/// Identifies a unique combination of component types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Archetype {
    /// Sorted set of component type IDs.
    pub components: Vec<ComponentId>,
}

impl Archetype {
    /// Creates an archetype from a list of component IDs.
    pub fn new(mut components: Vec<ComponentId>) -> Self {
        components.sort_by(|a, b| a.0.cmp(&b.0));
        components.dedup_by(|a, b| a.0 == b.0);
        Self { components }
    }

    /// Returns true if this archetype contains the given component.
    pub fn has(&self, id: ComponentId) -> bool {
        self.components.iter().any(|c| c.0 == id.0)
    }

    /// Returns true if this archetype is a superset of another.
    pub fn contains(&self, other: &Archetype) -> bool {
        other.components.iter().all(|c| self.has(*c))
    }
}
