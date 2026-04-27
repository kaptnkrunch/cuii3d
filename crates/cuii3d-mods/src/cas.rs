//! Content-Addressed Store (CAS) for mod objects.
//!
//! Directory layout under `~/.cuii3d/mods/`:
//! ```text
//! objects/   — immutable blobs keyed by SHA-256 hex (first 2 chars = subdir)
//! refs/      — named version pointers: files whose content is an object hash
//! staging/   — incomplete downloads; safe to delete on startup
//! ```
//!
//! Object keys use the git-style two-char prefix so `objects/` never exceeds
//! 256 subdirectories regardless of how many mods are installed.

use crate::error::{ModError, Result};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

/// Prefix length used for the two-character object subdirectory.
///
/// Value of 2 matches the git object store convention and limits the
/// `objects/` directory to at most 256 subdirs (00–ff).
const HASH_PREFIX_LEN: usize = 2;

/// Content-addressed object store.
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// Open (or create) the store rooted at `path`.
    ///
    /// Creates `objects/`, `refs/`, and `staging/` if they do not exist.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self> {
        let root: PathBuf = path.into();
        for sub in &["objects", "refs", "staging"] {
            std::fs::create_dir_all(root.join(sub))?;
        }
        log::info!("CAS store opened at {}", root.display());
        Ok(Self { root })
    }

    /// Open the default store at `~/.cuii3d/mods/`.
    ///
    /// Falls back to `$TMPDIR/.cuii3d/mods/` when the home directory cannot
    /// be resolved (e.g. in sandboxed CI environments).
    pub fn default_store() -> Result<Self> {
        let base = dirs::home_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join(".cuii3d")
            .join("mods");
        Self::open(base)
    }

    // ── Object storage ────────────────────────────────────────────────────

    /// Write `data` into the object store; returns its hex SHA-256 key.
    ///
    /// The write is idempotent: if the object already exists the existing
    /// file is left untouched and the hash is returned without error.
    pub fn put(&self, data: &[u8]) -> Result<String> {
        let hash = hex_sha256(data);
        let dest = self.object_path(&hash);

        if dest.exists() {
            log::debug!("CAS hit  {hash}");
            return Ok(hash);
        }

        std::fs::create_dir_all(dest.parent().unwrap())?;
        std::fs::write(&dest, data)?;
        log::debug!("CAS put  {hash}  ({} bytes)", data.len());
        Ok(hash)
    }

    /// Read the object identified by `hash`.
    pub fn get(&self, hash: &str) -> Result<Vec<u8>> {
        let path = self.object_path(hash);
        if !path.exists() {
            return Err(ModError::NotFound {
                id: hash.to_string(),
            });
        }
        Ok(std::fs::read(&path)?)
    }

    /// Return `true` if the object exists in the store.
    pub fn contains(&self, hash: &str) -> bool {
        self.object_path(hash).exists()
    }

    /// Verify that the stored bytes for `hash` still match the expected hash.
    pub fn verify(&self, hash: &str) -> Result<()> {
        let data = self.get(hash)?;
        let actual = hex_sha256(&data);
        if actual != hash {
            return Err(ModError::HashMismatch {
                path: self.object_path(hash).display().to_string(),
                expected: hash.to_string(),
                actual,
            });
        }
        Ok(())
    }

    // ── Named refs ────────────────────────────────────────────────────────

    /// Create or update a named ref (e.g. a mod id) pointing to `hash`.
    pub fn set_ref(&self, name: &str, hash: &str) -> Result<()> {
        let path = self.ref_path(name);
        std::fs::write(&path, hash)?;
        log::debug!("ref set  {name} → {hash}");
        Ok(())
    }

    /// Resolve a named ref to its current object hash.
    pub fn resolve_ref(&self, name: &str) -> Result<String> {
        let path = self.ref_path(name);
        if !path.exists() {
            return Err(ModError::NotFound {
                id: name.to_string(),
            });
        }
        Ok(std::fs::read_to_string(&path)?.trim().to_string())
    }

    /// List all named refs (returns mod ids).
    pub fn list_refs(&self) -> Result<Vec<String>> {
        let dir = self.root.join("refs");
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    /// Remove a named ref (does not delete the underlying object).
    pub fn remove_ref(&self, name: &str) -> Result<()> {
        let path = self.ref_path(name);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }

    // ── Staging area ──────────────────────────────────────────────────────

    /// Path inside `staging/` for an in-progress download keyed by `id`.
    pub fn staging_path(&self, id: &str) -> PathBuf {
        self.root.join("staging").join(id)
    }

    /// Commit a finished staging file into the object store, then clean up.
    pub fn commit_staging(&self, id: &str) -> Result<String> {
        let src = self.staging_path(id);
        let data = std::fs::read(&src)?;
        let hash = self.put(&data)?;
        std::fs::remove_file(&src)?;
        Ok(hash)
    }

    /// Remove all staging files (safe to call on startup).
    pub fn clear_staging(&self) -> Result<()> {
        let dir = self.root.join("staging");
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            std::fs::remove_file(entry.path())?;
        }
        Ok(())
    }

    // ── Paths ─────────────────────────────────────────────────────────────

    fn object_path(&self, hash: &str) -> PathBuf {
        let (prefix, rest) = hash.split_at(HASH_PREFIX_LEN.min(hash.len()));
        self.root.join("objects").join(prefix).join(rest)
    }

    fn ref_path(&self, name: &str) -> PathBuf {
        self.root.join("refs").join(name)
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Compute the lowercase hex SHA-256 digest of `data`.
pub fn hex_sha256(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    hex::encode(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_store() -> Store {
        let dir = std::env::temp_dir().join(format!(
            "cuii3d_cas_test_{:x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        Store::open(dir).unwrap()
    }

    #[test]
    fn put_get_roundtrip() {
        let s = tmp_store();
        let data = b"hello cuii3d";
        let hash = s.put(data).unwrap();
        assert_eq!(s.get(&hash).unwrap(), data);
    }

    #[test]
    fn put_idempotent() {
        let s = tmp_store();
        let data = b"idempotent";
        let h1 = s.put(data).unwrap();
        let h2 = s.put(data).unwrap();
        assert_eq!(h1, h2);
    }

    #[test]
    fn ref_roundtrip() {
        let s = tmp_store();
        let hash = s.put(b"ref_test").unwrap();
        s.set_ref("my-mod", &hash).unwrap();
        assert_eq!(s.resolve_ref("my-mod").unwrap(), hash);
        let refs = s.list_refs().unwrap();
        assert!(refs.contains(&"my-mod".to_string()));
    }

    #[test]
    fn verify_passes() {
        let s = tmp_store();
        let hash = s.put(b"verify me").unwrap();
        s.verify(&hash).unwrap();
    }

    #[test]
    fn remove_ref() {
        let s = tmp_store();
        let hash = s.put(b"removable").unwrap();
        s.set_ref("temp", &hash).unwrap();
        s.remove_ref("temp").unwrap();
        assert!(s.resolve_ref("temp").is_err());
    }
}
