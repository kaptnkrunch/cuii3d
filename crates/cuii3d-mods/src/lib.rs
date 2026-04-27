//! `cuii3d-mods` — Cuii3D mod system.
//!
//! ## Overview
//!
//! | Module | Responsibility |
//! |--------|----------------|
//! | [`cas`] | Content-addressed object store (SHA-256 keyed blobs) |
//! | [`package`] | `.cu` ZIP format: read, write, manifest verification |
//! | [`registry`] | Install/uninstall/query installed mods (`Mods`) |
//! | [`error`] | Unified `ModError` + `Result<T>` alias |
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use cuii3d_mods::{Mods, Meta, ModPackage};
//!
//! // Build and write a package
//! let meta = Meta {
//!     id: "com.example.my-mod".into(),
//!     name: "My Mod".into(),
//!     version: "1.0.0".into(),
//!     author: "Me".into(),
//!     description: "Does cool things".into(),
//!     depends: vec![],
//! };
//! let pkg = ModPackage::builder(meta)
//!     .add_content("content/map.json", br#"{"name":"my_map"}"#.to_vec())
//!     .build();
//! pkg.write(std::path::Path::new("my-mod.cu")).unwrap();
//!
//! // Install via the registry
//! let mut mods = Mods::default_registry().unwrap();
//! mods.install("my-mod.cu").unwrap();
//!
//! for m in mods.enabled() {
//!     println!("active: {} v{}", m.meta.name, m.meta.version);
//! }
//! ```

pub mod cas;
pub mod cdn;
pub mod dependency;
pub mod error;
pub mod package;
pub mod registry;

pub use cas::Store;
pub use dependency::{DependencyError, DependencyResolver};
pub use error::{ModError, Result};
pub use package::{Manifest, Meta, ModPackage};
pub use registry::{InstalledMod, Mods};
