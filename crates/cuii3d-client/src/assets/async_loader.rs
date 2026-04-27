//! Async glTF loading pipeline
//!
//! Loads glTF files on background threads to avoid frame stutter.
//! Returns a future that resolves to a loaded GltfScene.

use std::path::PathBuf;

use super::gltf_impl::{load_gltf, load_gltf_with_textures, GltfError};
use super::gltf_loader::GltfScene;

/// Result of an async glTF load operation
pub struct GltfLoadResult {
    pub scene: Result<GltfScene, GltfError>,
    pub path: PathBuf,
    pub images: Option<Vec<Vec<u8>>>,
}

/// Async load a glTF file (without textures)
///
/// Uses rayon to run the load on a background thread pool.
pub async fn load_gltf_async(path: PathBuf) -> GltfLoadResult {
    let path_clone = path.clone();
    let result = tokio::task::spawn_blocking(move || load_gltf(&path_clone))
        .await
        .expect("Task panicked");

    GltfLoadResult {
        scene: result,
        path,
        images: None,
    }
}

/// Async load a glTF file with textures
///
/// Uses rayon to run the load on a background thread pool.
pub async fn load_gltf_with_textures_async(path: PathBuf) -> GltfLoadResult {
    let path_clone = path.clone();
    let result =
        tokio::task::spawn_blocking(move || load_gltf_with_textures(&path_clone))
            .await
            .expect("Task panicked");

    match result {
        Ok((scene, images)) => GltfLoadResult {
            scene: Ok(scene),
            path,
            images: Some(images),
        },
        Err(e) => GltfLoadResult {
            scene: Err(e),
            path,
            images: None,
        },
    }
}

/// Batch load multiple glTF files in parallel
///
/// Uses rayon's parallel iterator for CPU-bound loading.
pub fn load_gltf_batch(paths: &[PathBuf]) -> Vec<GltfLoadResult> {
    use rayon::prelude::*;

    paths
        .par_iter()
        .map(|path| {
            let result = load_gltf(path);
            GltfLoadResult {
                scene: result,
                path: path.clone(),
                images: None,
            }
        })
        .collect()
}

/// Loading progress tracker
pub struct LoadProgress {
    pub total_files: usize,
    pub completed_files: usize,
    pub current_file: Option<PathBuf>,
    pub total_vertices: usize,
    pub total_indices: usize,
}

impl LoadProgress {
    pub fn new(total_files: usize) -> Self {
        Self {
            total_files,
            completed_files: 0,
            current_file: None,
            total_vertices: 0,
            total_indices: 0,
        }
    }

    pub fn percent_complete(&self) -> f32 {
        if self.total_files == 0 {
            return 1.0;
        }
        self.completed_files as f32 / self.total_files as f32
    }

    pub fn is_complete(&self) -> bool {
        self.completed_files >= self.total_files
    }
}
