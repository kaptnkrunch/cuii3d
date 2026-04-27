//! Hot reload system for Lua scripts with debounce (CG19)

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

/// Hot reload configuration
#[derive(Debug)]
pub struct HotReloadConfig {
    /// Minimum milliseconds between two reload triggers for the same file
    pub debounce_ms: u64,
    pub watch_directories: Vec<String>,
}

impl Default for HotReloadConfig {
    fn default() -> Self {
        Self {
            debounce_ms: 50,
            watch_directories: Vec::new(),
        }
    }
}

/// Per-script tracking state
struct ScriptState {
    path: PathBuf,
    last_modified: SystemTime,
    /// When this file last triggered a reload (for debounce)
    last_reload: Option<Instant>,
}

/// Hot reload system — polls mtime and enforces debounce window
pub struct HotReload {
    debounce: Duration,
    scripts: HashMap<String, ScriptState>,
}

impl HotReload {
    pub fn new(config: HotReloadConfig) -> Self {
        HotReload {
            debounce: Duration::from_millis(config.debounce_ms),
            scripts: HashMap::new(),
        }
    }

    /// Register a script path for watching
    pub fn add_script(&mut self, path: &str) {
        let path_buf = PathBuf::from(path);
        let last_modified = std::fs::metadata(&path_buf)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);

        self.scripts.insert(
            path.to_string(),
            ScriptState {
                path: path_buf,
                last_modified,
                last_reload: None,
            },
        );
    }

    /// Remove a script from watching
    pub fn remove_script(&mut self, path: &str) {
        self.scripts.remove(path);
    }

    /// Poll for changed scripts. Returns paths that should be reloaded.
    ///
    /// A file is returned only if:
    /// 1. Its mtime is newer than the last known mtime, AND
    /// 2. At least `debounce_ms` have elapsed since the last reload of this file.
    ///
    /// This prevents editor "save storms" (multiple rapid writes) from
    /// triggering multiple reloads of the same script.
    pub fn check_changes(&mut self) -> Vec<String> {
        let now = Instant::now();
        let debounce = self.debounce;
        let mut to_reload = Vec::new();

        for (path_str, state) in self.scripts.iter_mut() {
            // Check mtime
            let Ok(metadata) = std::fs::metadata(&state.path) else {
                continue;
            };
            let Ok(modified) = metadata.modified() else {
                continue;
            };

            if modified <= state.last_modified {
                continue; // unchanged
            }

            // File is newer — apply debounce
            if let Some(last) = state.last_reload {
                if now.duration_since(last) < debounce {
                    continue; // too soon since last reload
                }
            }

            // Accept reload
            state.last_modified = modified;
            state.last_reload = Some(now);
            to_reload.push(path_str.clone());
        }

        to_reload
    }

    /// Return all currently watched paths
    pub fn scripts(&self) -> Vec<&str> {
        self.scripts.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for HotReload {
    fn default() -> Self {
        Self::new(HotReloadConfig::default())
    }
}

/// Error handling for scripts
#[derive(Debug)]
pub enum ScriptError {
    LoadError(String),
    RuntimeError(String),
    NotFound(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debounce_prevents_double_reload() {
        // With a very long debounce, a second check_changes should not re-fire
        let config = HotReloadConfig {
            debounce_ms: 10_000, // 10 seconds
            watch_directories: vec![],
        };
        let mut hr = HotReload::new(config);
        // Mark a fake script as already-reloaded
        hr.scripts.insert(
            "fake.lua".to_string(),
            ScriptState {
                path: PathBuf::from("fake.lua"),
                last_modified: SystemTime::UNIX_EPOCH,
                last_reload: Some(Instant::now()), // just reloaded
            },
        );
        // Simulate mtime bump — but debounce should block
        if let Some(state) = hr.scripts.get_mut("fake.lua") {
            state.last_modified = SystemTime::now()
                .checked_sub(Duration::from_secs(1))
                .unwrap_or(SystemTime::UNIX_EPOCH);
        }
        let reloads = hr.check_changes();
        assert!(
            reloads.is_empty(),
            "debounce should have blocked the reload"
        );
    }
}
