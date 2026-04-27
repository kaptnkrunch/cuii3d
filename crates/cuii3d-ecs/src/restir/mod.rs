//! # ReSTIR ECS (Layer 1)
//!
//! A minimal entity-component-system for scene representation.
//!
//! This ECS is designed for rendering workloads: it stores components
//! in dense, cache-friendly arrays and supports efficient iteration.
//! It depends only on `restir-common` (Layer 0).
//!
//! ## Design
//!
//! - `Entity` is a lightweight handle (generation + index).
//! - `Component` types are stored in `Storage<T>`.
//! - `World` owns all storages and entities.
//! - Queries allow type-safe iteration over component combinations.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod archetype;
pub mod component;
pub mod entity;
pub mod world;
pub mod query;

pub use entity::{Entity, EntityId, Generation};
pub use component::{Component, ComponentId, Storage};
pub use world::World;
pub use query::{Query, QueryIter};
pub use archetype::Archetype;
