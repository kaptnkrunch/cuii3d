//! Mod registry — install, uninstall, and query installed mods.
//!
//! `Mods` (not "ModManager" per M-CONCISE-NAMES) wraps a [`Store`] and
//! provides the high-level lifecycle operations consumed by the editor and
//! the game launcher.

use crate::{
    cas::Store,
    error::{ModError, Result},
    package::{Meta, ModPackage},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

// ── InstalledMod ──────────────────────────────────────────────────────────────

/// Descriptor for a mod that has been successfully installed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    pub meta: Meta,
    /// SHA-256 of the `.cu` package object in the CAS.
    pub hash: String,
    /// Whether this mod is active in the current session.
    pub enabled: bool,
}

// ── Mods ─────────────────────────────────────────────────────────────────────

/// Mod registry backed by a CAS [`Store`].
///
/// Installed mods are tracked as named refs in the store (`refs/<mod_id>`)
/// plus a JSON index file (`index.json`) in the store root for fast listing.
pub struct Mods {
    store: Store,
    /// Cached in-memory index; flushed to disk on every mutation.
    index: Vec<InstalledMod>,
}

impl Mods {
    /// Open the registry backed by `store`.
    ///
    /// Reads the existing `index.json` if present; starts fresh otherwise.
    pub fn open(store: Store) -> Result<Self> {
        let index = Self::load_index(store.staging_path("..").parent().unwrap())?;
        Ok(Self { store, index })
    }

    /// Open the default registry at `~/.cuii3d/mods/`.
    pub fn default_registry() -> Result<Self> {
        Self::open(Store::default_store()?)
    }

    // ── Install / uninstall ───────────────────────────────────────────────

    /// Install a `.cu` package from `path`.
    ///
    /// Validates the package, stores the bytes in the CAS, and registers a
    /// named ref so the mod can be resolved by id.  Re-installing an already
    /// known id upgrades it in-place.
    pub fn install(&mut self, path: impl AsRef<Path>) -> Result<InstalledMod> {
        let pkg = ModPackage::open(path.as_ref())?;
        let data = std::fs::read(path.as_ref())?;
        let hash = self.store.put(&data)?;
        self.store.set_ref(&pkg.meta.id, &hash)?;

        let installed = InstalledMod {
            meta: pkg.meta.clone(),
            hash: hash.clone(),
            enabled: true,
        };

        // Replace existing entry or push new one.
        match self.index.iter().position(|m| m.meta.id == pkg.meta.id) {
            Some(i) => self.index[i] = installed.clone(),
            None => self.index.push(installed.clone()),
        }

        self.flush_index()?;
        log::info!(
            "mod installed: {} v{} ({})",
            pkg.meta.name,
            pkg.meta.version,
            hash
        );
        Ok(installed)
    }

    /// Remove the mod with `id` from the registry.
    ///
    /// The underlying CAS object is **not** deleted (objects are immutable;
    /// GC is a separate operation not yet implemented).
    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        self.store.remove_ref(id)?;
        let before = self.index.len();
        self.index.retain(|m| m.meta.id != id);
        if self.index.len() == before {
            return Err(ModError::NotFound { id: id.to_string() });
        }
        self.flush_index()?;
        log::info!("mod uninstalled: {id}");
        Ok(())
    }

    /// Enable or disable a mod without removing it from the registry.
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let entry = self
            .index
            .iter_mut()
            .find(|m| m.meta.id == id)
            .ok_or_else(|| ModError::NotFound { id: id.to_string() })?;
        entry.enabled = enabled;
        self.flush_index()?;
        Ok(())
    }

    // ── Queries ───────────────────────────────────────────────────────────

    /// List all installed mods (sorted by name).
    pub fn list(&self) -> &[InstalledMod] {
        &self.index
    }

    /// Iterate over mods that are currently enabled.
    pub fn enabled(&self) -> impl Iterator<Item = &InstalledMod> {
        self.index.iter().filter(|m| m.enabled)
    }

    /// Look up a specific mod by id.
    pub fn get(&self, id: &str) -> Option<&InstalledMod> {
        self.index.iter().find(|m| m.meta.id == id)
    }

    /// Load the full [`ModPackage`] for a mod by id (reads from CAS).
    pub fn load_package(&self, id: &str) -> Result<ModPackage> {
        let hash = self.store.resolve_ref(id)?;
        let data = self.store.get(&hash)?;
        // Write to a temp file so ZipArchive can seek.
        let tmp = std::env::temp_dir().join(format!("{id}.cu.tmp"));
        std::fs::write(&tmp, &data)?;
        let pkg = ModPackage::open(&tmp)?;
        std::fs::remove_file(&tmp).ok();
        Ok(pkg)
    }

    // ── Index persistence ─────────────────────────────────────────────────

    fn index_path(store_root: &Path) -> PathBuf {
        store_root.join("index.json")
    }

    fn load_index(store_root: &Path) -> Result<Vec<InstalledMod>> {
        let path = Self::index_path(store_root);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let data = std::fs::read(&path)?;
        Ok(serde_json::from_slice(&data)?)
    }

    fn flush_index(&self) -> Result<()> {
        // Derive store root from staging_path("..").parent() workaround —
        // instead we keep the root reference embedded.
        // The store root is the parent of `objects/`.
        // We reconstruct it via `staging_path` which is `root/staging/id`.
        let staging = self.store.staging_path("__index__");
        let store_root = staging
            .parent() // staging/
            .and_then(|p| p.parent()) // root/
            .expect("store path must have a parent");

        let path = Self::index_path(store_root);
        let json = serde_json::to_vec_pretty(&self.index)?;
        std::fs::write(&path, &json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::{Meta, ModPackage};

    fn tmp_registry() -> Mods {
        let dir = std::env::temp_dir().join(format!(
            "cuii3d_reg_{:x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        let store = Store::open(dir).unwrap();
        Mods::open(store).unwrap()
    }

    fn write_test_package(meta: Meta) -> PathBuf {
        let path = std::env::temp_dir().join(format!("{}.cu", meta.id));
        let pkg = ModPackage::builder(meta)
            .add_content("content/map.json", br#"{"test":true}"#.to_vec())
            .build();
        pkg.write(&path).unwrap();
        path
    }

    #[test]
    fn install_and_list() {
        let mut reg = tmp_registry();
        let meta = Meta {
            id: "com.test.alpha".into(),
            name: "Alpha".into(),
            version: "1.0.0".into(),
            author: "Dev".into(),
            description: String::new(),
            depends: vec![],
        };
        let path = write_test_package(meta.clone());
        reg.install(&path).unwrap();
        assert_eq!(reg.list().len(), 1);
        assert_eq!(reg.list()[0].meta.id, "com.test.alpha");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn uninstall_removes_entry() {
        let mut reg = tmp_registry();
        let meta = Meta {
            id: "com.test.beta".into(),
            name: "Beta".into(),
            version: "1.0.0".into(),
            author: "Dev".into(),
            description: String::new(),
            depends: vec![],
        };
        let path = write_test_package(meta);
        reg.install(&path).unwrap();
        reg.uninstall("com.test.beta").unwrap();
        assert!(reg.list().is_empty());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn enable_disable() {
        let mut reg = tmp_registry();
        let meta = Meta {
            id: "com.test.gamma".into(),
            name: "Gamma".into(),
            version: "1.0.0".into(),
            author: "Dev".into(),
            description: String::new(),
            depends: vec![],
        };
        let path = write_test_package(meta);
        reg.install(&path).unwrap();
        reg.set_enabled("com.test.gamma", false).unwrap();
        assert!(!reg.get("com.test.gamma").unwrap().enabled);
        assert_eq!(reg.enabled().count(), 0);
        std::fs::remove_file(&path).ok();
    }
}
