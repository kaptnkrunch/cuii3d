//! Component storage and component types

pub use crate::ecs_types::RenderComponent;
pub use cuii3d_common::Transform;
use rayon::prelude::*;

/// Trait for component storage - allows World to manage different component types
pub trait ComponentStorage: Default {
    type Component;

    fn insert(&mut self, entity: u32, component: Self::Component);
    fn remove(&mut self, entity: u32) -> Option<Self::Component>;
    fn get(&self, entity: u32) -> Option<&Self::Component>;
    fn get_mut(&mut self, entity: u32) -> Option<&mut Self::Component>;
}

/// Vec-based component storage - simple and efficient for most cases
pub struct ComponentVec<T> {
    data: Vec<Option<T>>,
}

impl<T> Default for ComponentVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ComponentVec<T> {
    pub fn new() -> Self {
        ComponentVec { data: Vec::new() }
    }

    pub fn insert(&mut self, entity: u32, component: T) {
        let index = entity as usize;
        if index >= self.data.len() {
            self.data.resize_with(index + 1, || None);
        }
        self.data[index] = Some(component);
    }

    pub fn remove(&mut self, entity: u32) -> Option<T> {
        let index = entity as usize;
        if index < self.data.len() {
            self.data[index].take()
        } else {
            None
        }
    }

    pub fn get(&self, entity: u32) -> Option<&T> {
        let index = entity as usize;
        if index < self.data.len() {
            self.data[index].as_ref()
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, entity: u32) -> Option<&mut T> {
        let index = entity as usize;
        if index < self.data.len() {
            self.data[index].as_mut()
        } else {
            None
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (u32, &T)> {
        self.data
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.as_ref().map(|v| (i as u32, v)))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (u32, &mut T)> {
        self.data
            .iter_mut()
            .enumerate()
            .filter_map(|(i, c)| c.as_mut().map(|v| (i as u32, v)))
    }

    pub fn par_iter(&self) -> impl ParallelIterator<Item = (u32, &T)>
    where
        T: Sync,
    {
        self.data
            .par_iter()
            .enumerate()
            .filter_map(|(i, c): (usize, &Option<T>)| c.as_ref().map(|v| (i as u32, v)))
    }

    pub fn par_iter_mut(&mut self) -> impl ParallelIterator<Item = (u32, &mut T)>
    where
        T: Send,
    {
        self.data
            .par_iter_mut()
            .enumerate()
            .filter_map(|(i, c): (usize, &mut Option<T>)| c.as_mut().map(|v| (i as u32, v)))
    }

    pub fn contains(&self, entity: u32) -> bool {
        let index = entity as usize;
        index < self.data.len() && self.data[index].is_some()
    }
}
