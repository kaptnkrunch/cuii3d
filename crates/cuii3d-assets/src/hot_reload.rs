use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub enum AssetType {
    Texture,
    Mesh,
    Shader,
    Script,
    Config,
}

impl AssetType {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "ktx2" | "hdr" => Some(AssetType::Texture),
            "gltf" | "glb" | "obj" => Some(AssetType::Mesh),
            "wgsl" | "glsl" => Some(AssetType::Shader),
            "lua" | "cu" => Some(AssetType::Script),
            "toml" | "yaml" | "json" => Some(AssetType::Config),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AssetWatch {
    path: PathBuf,
    last_modified: u64,
    asset_type: AssetType,
}

impl AssetWatch {
    pub fn new(path: PathBuf, asset_type: AssetType) -> Self {
        let last_modified = Self::get_modified_time(&path);
        Self {
            path,
            last_modified,
            asset_type,
        }
    }

    fn get_modified_time(path: &Path) -> u64 {
        path.metadata()
            .and_then(|m| m.modified())
            .map(|t| t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs())
            .unwrap_or(0)
    }

    pub fn check_for_changes(&self) -> bool {
        if !self.path.exists() {
            return false;
        }

        let current_modified = Self::get_modified_time(&self.path);
        current_modified > self.last_modified
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn asset_type(&self) -> &AssetType {
        &self.asset_type
    }
}

pub struct HotReloader {
    watchers: Vec<AssetWatch>,
    on_reload: Option<Box<dyn Fn(&Path, &AssetType) + Send + Sync>>,
}

impl HotReloader {
    pub fn new() -> Self {
        Self {
            watchers: Vec::new(),
            on_reload: None,
        }
    }

    pub fn watch(&mut self, path: PathBuf) -> Result<(), String> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .ok_or("No file extension")?;

        let asset_type =
            AssetType::from_extension(ext).ok_or_else(|| format!("Unknown asset type: {}", ext))?;

        self.watchers.push(AssetWatch::new(path, asset_type));
        Ok(())
    }

    pub fn watch_directory(&mut self, dir: &Path, extensions: &[&str]) -> Result<usize, String> {
        if !dir.is_dir() {
            return Err("Not a directory".to_string());
        }

        let mut count = 0;

        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        if extensions.contains(&ext) {
                            if self.watch(path).is_ok() {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }

        Ok(count)
    }

    pub fn set_reload_callback<F>(&mut self, callback: F)
    where
        F: Fn(PathBuf, AssetType) + Send + Sync + 'static,
    {
        self.on_reload = Some(Box::new(move |path, asset_type| callback(path.to_path_buf(), asset_type.clone())));
    }

    pub fn poll(&mut self) -> Vec<(PathBuf, AssetType)> {
        let mut changed = Vec::new();

        for watcher in &mut self.watchers {
            if watcher.check_for_changes() {
                let path = watcher.path();
                let asset_type = watcher.asset_type().clone();

                changed.push((path.to_path_buf(), asset_type.clone()));

                if let Some(ref callback) = self.on_reload {
                    callback(path, &asset_type);
                }
            }
        }

        changed
    }

    pub fn watched_count(&self) -> usize {
        self.watchers.len()
    }
}

impl Default for HotReloader {
    fn default() -> Self {
        Self::new()
    }
}
