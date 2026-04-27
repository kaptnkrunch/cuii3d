//! Asset Handle — Placeholder for cuii3d_assets crate.
//! Using newtype pattern to avoid trait conflicts.

use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Handle<T> {
    pub id: u64,
    _phantom: PhantomData<T>,
}

impl<T> Handle<T> {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            _phantom: PhantomData,
        }
    }
    pub fn id(&self) -> u64 {
        self.id
    }
}

impl<T> Default for Handle<T> {
    fn default() -> Self {
        Self::new(0)
    }
}

pub struct Mesh {
    pub id: u64,
}

impl Default for Mesh {
    fn default() -> Self {
        Self { id: 0 }
    }
}

impl Clone for Mesh {
    fn clone(&self) -> Self {
        Self { id: self.id }
    }
}

impl std::fmt::Debug for Mesh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mesh").field("id", &self.id).finish()
    }
}
