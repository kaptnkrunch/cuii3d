//!
//! Assets module for RustEngine
//!
//! Handles loading and generation of mesh assets including:
//! - OBJ model loading
//! - STL mesh loading
//! - Procedural geometry generation (cube, plane, cylinder, torus, sphere)
//! - Texture loading (PNG/JPG) with sampler support
//!
//! ## Usage
//!
//! ```rust
//! use cuii3d::assets::{load_obj_file, generate_cube, MeshData};
//!
//! // Load an OBJ file
//! let mesh = load_obj_file("path/to/model.obj").unwrap();
//!
//! // Generate procedural geometry
//! let cube = generate_cube(1.0);
//! let plane = generate_plane(2.0, 2.0);
//! let cylinder = generate_cylinder(0.5, 1.0, 32);
//! let torus = generate_torus(1.0, 0.3, 32, 16);
//!
//! // Load a texture
//! use cuii3d::assets::texture::{load_texture, ANISOTROPIC_16_SAMPLER};
//! let tex = load_texture(&device, &queue, "path/to/texture.png", Some(ANISOTROPIC_16_SAMPLER)).unwrap();
//! ```

pub mod gltf;
pub mod hdri;
pub mod mesh_loader;
pub mod texture;

pub use mesh_loader::{MeshData, MtlData, Vertex};

/// Load an OBJ file from a path
pub fn load_obj_file<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<MeshData, mesh_loader::MeshError> {
    mesh_loader::load_obj_file(path)
}

/// Load an MTL material library file
pub fn load_mtl_file<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<MtlData, mesh_loader::MeshError> {
    mesh_loader::load_mtl_file(path)
}

/// Load both OBJ and optional MTL files
pub fn load_obj_with_mtl<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<(MeshData, Option<MtlData>), mesh_loader::MeshError> {
    mesh_loader::load_obj_with_mtl(path)
}

/// Load an STL file from a path
pub fn load_stl_file<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<MeshData, mesh_loader::MeshError> {
    mesh_loader::load_stl_file(path)
}

/// Generate a unit cube mesh (1x1x1)
pub fn generate_cube(size: f32) -> MeshData {
    mesh_loader::generate_cube(size)
}

/// Generate a cube mesh with specified dimensions
pub fn generate_cube_extent(width: f32, height: f32, depth: f32) -> MeshData {
    mesh_loader::generate_cube_extent(width, height, depth)
}

/// Generate a plane mesh
pub fn generate_plane(width: f32, depth: f32) -> MeshData {
    mesh_loader::generate_plane(width, depth)
}

/// Generate a plane mesh with subdivisions
pub fn generate_plane_subdivided(
    width: f32,
    depth: f32,
    width_segments: u32,
    depth_segments: u32,
) -> MeshData {
    mesh_loader::generate_plane_subdivided(width, depth, width_segments, depth_segments)
}

/// Generate a cylinder mesh
pub fn generate_cylinder(radius: f32, height: f32, segments: u32) -> MeshData {
    mesh_loader::generate_cylinder(radius, height, segments)
}

/// Generate a torus mesh
pub fn generate_torus(
    major_radius: f32,
    minor_radius: f32,
    major_segments: u32,
    minor_segments: u32,
) -> MeshData {
    mesh_loader::generate_torus(major_radius, minor_radius, major_segments, minor_segments)
}

/// Generate a sphere mesh
pub fn generate_sphere(radius: f32, segments: u32, rings: u32) -> MeshData {
    mesh_loader::generate_sphere(radius, segments, rings)
}

/// Generate an icosphere (better sphere approximation)
pub fn generate_icosphere(radius: f32, subdivisions: u32) -> MeshData {
    mesh_loader::generate_icosphere(radius, subdivisions)
}

/// Generate a capsule mesh
pub fn generate_capsule(radius: f32, height: f32, segments: u32) -> MeshData {
    mesh_loader::generate_capsule(radius, height, segments)
}
