//! Asset Hot Reloading - File system watcher
//!
//! MF14: Asset Hot-Reloading
//! Uses notify crate for file system watching

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

pub struct AssetWatcher {
    watcher: RecommendedWatcher,
    receiver: Receiver<Result<Event, notify::Error>>,
    last_events: HashMap<PathBuf, Instant>,
    debounce_ms: u64,
    watch_paths: Vec<PathBuf>,
}

impl AssetWatcher {
    pub fn new(debounce_ms: u64) -> Result<Self, notify::Error> {
        let (tx, rx) = channel();

        let watcher = RecommendedWatcher::new(
            move |res| {
                let _ = tx.send(res);
            },
            Config::default().with_poll_interval(Duration::from_millis(500)),
        )?;

        Ok(Self {
            watcher,
            receiver: rx,
            last_events: HashMap::new(),
            debounce_ms,
            watch_paths: Vec::new(),
        })
    }

    pub fn watch(&mut self, path: PathBuf) -> Result<(), notify::Error> {
        self.watcher.watch(&path, RecursiveMode::Recursive)?;
        self.watch_paths.push(path);
        Ok(())
    }

    pub fn check_changes(&mut self) -> Vec<AssetChange> {
        let mut changes = Vec::new();

        while let Ok(result) = self.receiver.try_recv() {
            if let Ok(event) = result {
                let paths = self.filter_paths(&event.paths);

                for path in paths {
                    // Debounce check
                    let now = Instant::now();
                    if let Some(last) = self.last_events.get(&path) {
                        if now.duration_since(*last).as_millis() < self.debounce_ms as u128 {
                            continue;
                        }
                    }
                    self.last_events.insert(path.clone(), now);

                    let change_type = match event.kind {
                        EventKind::Create(_) => AssetChangeType::Created,
                        EventKind::Modify(_) => AssetChangeType::Modified,
                        EventKind::Remove(_) => AssetChangeType::Removed,
                        _ => continue,
                    };

                    changes.push(AssetChange {
                        path: path.clone(),
                        change_type,
                        extension: path
                            .extension()
                            .and_then(|s| s.to_str())
                            .map(|s| s.to_string()),
                    });
                }
            }
        }

        changes
    }

    fn filter_paths(&self, paths: &[PathBuf]) -> Vec<PathBuf> {
        paths
            .iter()
            .filter(|p| {
                if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                    // Watch common asset extensions
                    matches!(
                        ext,
                        "wgsl" | "glsl" | "hlsl" |  // Shaders
                        "png" | "jpg" | "jpeg" | "ktx" | "ktx2" | "dds" | // Textures
                        "gltf" | "glb" | "obj" | "fbx" | // Models
                        "wav" | "ogg" | "mp3" | // Audio
                        "cu" | "lua" | // Scripts
                        "toml" | "json" // Configs
                    )
                } else {
                    false
                }
            })
            .cloned()
            .collect()
    }

    pub fn watch_path(&mut self, path: &str) -> Result<(), notify::Error> {
        self.watch(PathBuf::from(path))
    }
}

#[derive(Debug, Clone)]
pub struct AssetChange {
    pub path: PathBuf,
    pub change_type: AssetChangeType,
    pub extension: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssetChangeType {
    Created,
    Modified,
    Removed,
}

impl AssetChange {
    pub fn is_shader(&self) -> bool {
        matches!(self.extension.as_deref(), Some("wgsl" | "glsl" | "hlsl"))
    }

    pub fn is_texture(&self) -> bool {
        matches!(
            self.extension.as_deref(),
            Some("png" | "jpg" | "jpeg" | "ktx" | "ktx2" | "dds")
        )
    }

    pub fn is_model(&self) -> bool {
        matches!(
            self.extension.as_deref(),
            Some("gltf" | "glb" | "obj" | "fbx")
        )
    }

    pub fn is_script(&self) -> bool {
        matches!(self.extension.as_deref(), Some("cu" | "lua"))
    }
}
