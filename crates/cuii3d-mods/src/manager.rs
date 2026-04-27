//! Mod manager — install, uninstall, list, and load `.cu` packages.
//!
//! [`Mods`] is the single entry point for all mod lifecycle operations.
//! It coordinates between the [`Store`] (content addressing) and
//! [`ModPackage`] (archive parsing).
//!
//! # Example
//! ```no_run
//! use cuii3d_mods::Mods;
//!
//! let mut mods = Mods::open_default().unwrap();
//!
//! // Install a .cu from disk
//! mods.install(std::path::Path::new("awesome-map.cu")).unwrap();
//!
//! // List installed mods
//! for info in mods.list().unwrap() {
//!     println!("{} v{} by {}", info.meta.name, info.meta.version, info.meta.author);
//! }
//!
//! // Uninstall
//! mods.uninstall("awesome-map").unwrap();
//! ```

use crate::{
    cas::Store,
    error::{ModError, Result},
    package::{Meta, ModPackage},
};
use log::{info, warn};
use std::path::Path;

// ── Installed mod record ──────────────────────────────────────────────────────

/// Lightweight record returned by [`Mods::list`].
#[derive(Debug, Clone)]
pub struct InstalledMod {
    /// Mod identity (cloned from `meta.json` at install time).
    pub meta: Meta,
    /// CAS root hash of the mod's `meta.json` blob.
    ///
    /// Use this to fetch any stored blob via [`Store::get`].
    pub root_hash: String,
}

// ── Mods ─────────────────────────────────────────────────────────────────────

/// Mod lifecycle manager.
///
/// All persistent state lives in the [`Store`]; `Mods` itself holds no
/// cached state and can be freely constructed and dropped.
pub struct Mods {
    store: Store,
}

impl Mods {
    // ── Constructors ──────────────────────────────────────────────────────

    /// Open (or create) the manager backed by the default store at
    /// `~/.cuii3d/mods/`.
    pub fn open_default() -> Result<Self> {
        Ok(Self { store: Store::open_default()? })
    }

    /// Open (or create) the manager backed by a store at `root`.
    pub fn open(root: impl Into<std::path::PathBuf>) -> Result<Self> {
        Ok(Self { store: Store::open(root)? })
    }

    /// Borrow the underlying [`Store`] for direct CAS operations.
    pub fn store(&self) -> &Store { &self.store }

    // ── Install ───────────────────────────────────────────────────────────

    /// Install a `.cu` package from `path` into the store.
    ///
    /// Steps:
    /// 1. Open and verify the package (all manifest hashes checked).
    /// 2. Write every content blob into the CAS.
    /// 3. Write the `meta.json` blob and set a ref `<mod-id> → <meta-hash>`.
    ///
    /// Installing an already-installed mod is safe and idempotent.
    pub fn install(&mut self, path: &Path) -> Result<InstalledMod> {
        info!("mod install: {}", path.display());

        let pkg = ModPackage::open(path)?;
        pkg.verify()?;

        // Store every content file
        for (rel_path, data) in &pkg.content {
            let hash = self.store.put(data)?;
            log::debug!("  stored {rel_path} → {hash:.8}…");
        }

        // Store meta.json and create a named ref
        let meta_bytes = serde_json::to_vec_pretty(&pkg.meta)
            .map_err(ModError::Json)?;
        let root_hash = self.store.put(&meta_bytes)?;
        self.store.set_ref(&pkg.meta.id, &root_hash)?;

        info!("mod installed: {} v{} ({})", pkg.meta.name, pkg.meta.version, &root_hash[..8]);

        Ok(InstalledMod { meta: pkg.meta, root_hash })
    }

    // ── Uninstall ─────────────────────────────────────────────────────────

    /// Remove a mod by its id.
    ///
    /// Only the named ref is deleted; CAS blobs are retained (they may be
    /// shared by other mods and garbage-collection is not yet implemented).
    pub fn uninstall(&mut self, mod_id: &str) -> Result<()> {
        info!("mod uninstall: {mod_id}");
        match self.store.get_ref(mod_id)? {
            Some(_) => {
                self.store.delete_ref(mod_id)?;
                info!("mod removed: {mod_id}");
            }
            None => {
                warn!("mod not found, skipping uninstall: {mod_id}");
            }
        }
        Ok(())
    }

    // ── Query ─────────────────────────────────────────────────────────────

    /// Return metadata for every installed mod, sorted by id.
    pub fn list(&self) -> Result<Vec<InstalledMod>> {
        let ids = self.store.list_refs()?;
        let mut out = Vec::with_capacity(ids.len());

        for id in ids {
            match self.load_meta(&id) {
                Ok(record) => out.push(record),
                Err(e) => {
                    warn!("skipping corrupt mod ref '{id}': {e}");
                }
            }
        }
        Ok(out)
    }

    /// Check whether a mod is installed.
    pub fn is_installed(&self, mod_id: &str) -> Result<bool> {
        Ok(self.store.get_ref(mod_id)?.is_some())
    }

    /// Fetch the [`Meta`] for an installed mod.
    ///
    /// Returns `Err(NotFound)` if the mod is not installed.
    pub fn meta(&self, mod_id: &str) -> Result<Meta> {
        Ok(self.load_meta(mod_id)?.meta)
    }

    // ── Load full package from store ──────────────────────────────────────

    /// Reconstruct a [`ModPackage`] from what was stored at install time.
    ///
    /// Note: only content files that were put into the store are available.
    /// This rebuilds the package from CAS; it does not re-read the original
    /// `.cu` file.
    pub fn load(&self, mod_id: &str) -> Result<ModPackage> {
        let record = self.load_meta(mod_id)?;

        // We stored content blobs individually; rebuild from manifest
        let meta_bytes = self.store.get(&record.root_hash)?;
        let meta: Meta = serde_json::from_slice(&meta_bytes)?;

        // For a full reload the caller should re-install from the .cu.
        // Here we return a minimal package with the metadata so callers
        // can at least read id/name/version without re-opening the archive.
        Ok(ModPackage {
            meta,
            manifest:  crate::package::Manifest::default(),
            content:   Default::default(),
            preview:   None,
        })
    }

    // ── Internal ──────────────────────────────────────────────────────────

    fn load_meta(&self, mod_id: &str) -> Result<InstalledMod> {
        let root_hash = self.store.get_ref(mod_id)?.ok_or_else(|| {
            ModError::NotFound { id: mod_id.to_string() }
        })?;
        let bytes = self.store.get(&root_hash)?;
        let meta: Meta = serde_json::from_slice(&bytes)?;
        Ok(InstalledMod { meta, root_hash })
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::{Meta, ModPackage};
    use std::io::Cursor;

    fn tmp_mods() -> (Mods, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("tempdir");
        let mods = Mods::open(dir.path()).expect("Mods::open");
        (mods, dir)
    }

    fn sample_cu(id: &str) -> Vec<u8> {
        let meta = Meta {
            id:          id.to_string(),
            name:        format!("Mod {id}"),
            version:     "1.0.0".into(),
            author:      "Test".into(),
            description: "test".into(),
        };
        let pkg = ModPackage::builder(meta)
            .add_content("content/script.lua", b"print('hello')".to_vec())
            .build();
        let mut buf = Vec::new();
        pkg.write_to(Cursor::new(&mut buf)).unwrap();
        buf
    }

    fn write_tmp_cu(dir: &tempfile::TempDir, id: &str) -> std::path::PathBuf {
        let bytes = sample_cu(id);
        let path = dir.path().join(format!("{id}.cu"));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn install_and_list() {
        let (mut mods, dir) = tmp_mods();
        let path = write_tmp_cu(&dir, "alpha-map");
        mods.install(&path).unwrap();

        let list = mods.list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].meta.id, "alpha-map");
    }

    #[test]
    fn install_idempotent() {
        let (mut mods, dir) = tmp_mods();
        let path = write_tmp_cu(&dir, "beta-mod");
        mods.install(&path).unwrap();
        mods.install(&path).unwrap(); // second install must not error
        assert_eq!(mods.list().unwrap().len(), 1);
    }

    #[test]
    fn uninstall_removes_ref() {
        let (mut mods, dir) = tmp_mods();
        let path = write_tmp_cu(&dir, "gamma-mod");
        mods.install(&path).unwrap();
        mods.uninstall("gamma-mod").unwrap();
        assert!(!mods.is_installed("gamma-mod").unwrap());
        assert!(mods.list().unwrap().is_empty());
    }

    #[test]
    fn uninstall_missing_is_ok() {
        let (mut mods, _dir) = tmp_mods();
        // Should not return Err
        mods.uninstall("does-not-exist").unwrap();
    }

    #[test]
    fn meta_query() {
        let (mut mods, dir) = tmp_mods();
        let path = write_tmp_cu(&dir, "delta-mod");
        mods.install(&path).unwrap();
        let meta = mods.meta("delta-mod").unwrap();
        assert_eq!(meta.version, "1.0.0");
        assert_eq!(meta.author, "Test");
    }

    #[test]
    fn list_multiple_sorted() {
        let (mut mods, dir) = tmp_mods();
        for id in ["zz-mod", "aa-mod", "mm-mod"] {
            let path = write_tmp_cu(&dir, id);
            mods.install(&path).unwrap();
        }
        let list = mods.list().unwrap();
        let ids: Vec<_> = list.iter().map(|m| m.meta.id.as_str()).collect();
        assert_eq!(ids, vec!["aa-mod", "mm-mod", "zz-mod"]);
    }
}
