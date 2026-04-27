//! `.cu` package format — read and write mod archives.
//!
//! A `.cu` file is a standard ZIP archive with the following layout:
//! ```text
//! mod.cu
//! ├── meta.json        — mod identity (id, name, version, author, description)
//! ├── manifest.toml    — content file list with SHA-256 hashes
//! ├── content/         — mod assets: maps, scripts, textures, sounds …
//! └── preview.png      — 256×256 thumbnail (optional)
//! ```
//!
//! # Example
//! ```no_run
//! use cuii3d_mods::package::{Meta, ModPackage};
//! use std::path::Path;
//!
//! // Read a .cu from disk
//! let pkg = ModPackage::open(Path::new("my-mod.cu")).unwrap();
//! println!("{} v{}", pkg.meta.name, pkg.meta.version);
//!
//! // Build and write a .cu
//! let meta = Meta {
//!     id: "my-mod".into(),
//!     name: "My Mod".into(),
//!     version: "1.0.0".into(),
//!     author: "Dev".into(),
//!     description: "A test mod".into(),
//!     depends: vec![],
//! };
//! let pkg = ModPackage::builder(meta)
//!     .add_content("content/map.json", b"{}")
//!     .build();
//! pkg.write(Path::new("my-mod.cu")).unwrap();
//! ```

use crate::{
    cas::hex_sha256,
    error::{ModError, Result},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
};
use zip::{write::FileOptions, CompressionMethod, ZipArchive, ZipWriter};

// ── Meta ──────────────────────────────────────────────────────────────────────

/// Mod identity stored in `meta.json` inside the `.cu` archive.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    /// Unique, kebab-case identifier, e.g. `"my-cool-map"`.
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Semantic version string, e.g. `"1.2.0"`.
    pub version: String,
    /// Author name or handle.
    pub author: String,
    /// Short description (one line).
    pub description: String,
    /// Mod IDs this mod depends on (loaded before this mod).
    #[serde(default)]
    pub depends: Vec<String>,
}

// ── Manifest ──────────────────────────────────────────────────────────────────

/// Content manifest stored in `manifest.toml` inside the `.cu` archive.
///
/// Maps each content file path to its expected SHA-256 hex digest so that
/// the installer can verify integrity after extraction.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Manifest {
    /// `{ "content/map.json" => "<sha256-hex>" }`
    pub files: HashMap<String, String>,
}

impl Manifest {
    /// Record a file entry (path → hash).
    pub fn insert(&mut self, path: impl Into<String>, hash: impl Into<String>) {
        self.files.insert(path.into(), hash.into());
    }

    /// Verify that `data` matches the recorded hash for `path`.
    pub fn verify_entry(&self, path: &str, data: &[u8]) -> Result<()> {
        let expected = self
            .files
            .get(path)
            .ok_or_else(|| ModError::InvalidPackage {
                reason: format!("'{path}' not in manifest"),
            })?;
        let actual = hex_sha256(data);
        if actual != *expected {
            return Err(ModError::HashMismatch {
                path: path.to_string(),
                expected: expected.clone(),
                actual,
            });
        }
        Ok(())
    }
}

// ── ModPackage ────────────────────────────────────────────────────────────────

/// An in-memory representation of a `.cu` mod package.
pub struct ModPackage {
    /// Mod identity.
    pub meta: Meta,
    /// Content manifest (path → SHA-256).
    pub manifest: Manifest,
    /// Raw content files (path → bytes).
    pub content: HashMap<String, Vec<u8>>,
    /// Optional 256×256 PNG thumbnail.
    pub preview: Option<Vec<u8>>,
}

impl ModPackage {
    // ── Read ─────────────────────────────────────────────────────────────

    /// Open and parse a `.cu` archive from disk.
    ///
    /// Reads `meta.json` and `manifest.toml` eagerly; content blobs are
    /// loaded on demand via [`ModPackage::content`].
    pub fn open(path: &Path) -> Result<Self> {
        let file = std::fs::File::open(path)?;
        Self::from_reader(file)
    }

    /// Parse a `.cu` archive from any `Read + Seek` source.
    pub fn from_reader<R: Read + std::io::Seek>(reader: R) -> Result<Self> {
        let mut zip = ZipArchive::new(reader)?;

        // meta.json — required
        let meta: Meta = {
            let mut entry = zip
                .by_name("meta.json")
                .map_err(|_| ModError::InvalidPackage {
                    reason: "missing meta.json".into(),
                })?;
            let mut buf = String::new();
            entry.read_to_string(&mut buf)?;
            serde_json::from_str(&buf)?
        };

        // manifest.toml — required
        let manifest: Manifest = {
            let mut entry = zip
                .by_name("manifest.toml")
                .map_err(|_| ModError::InvalidPackage {
                    reason: "missing manifest.toml".into(),
                })?;
            let mut buf = String::new();
            entry.read_to_string(&mut buf)?;
            toml::from_str(&buf)?
        };

        // Load all content/ entries
        let mut content: HashMap<String, Vec<u8>> = HashMap::new();
        let mut preview: Option<Vec<u8>> = None;

        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            let name = entry.name().to_string();
            if name == "meta.json" || name == "manifest.toml" {
                continue;
            }
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            if name == "preview.png" {
                preview = Some(buf);
            } else {
                content.insert(name, buf);
            }
        }

        Ok(Self {
            meta,
            manifest,
            content,
            preview,
        })
    }

    // ── Verify ────────────────────────────────────────────────────────────

    /// Verify every content file against the manifest.
    ///
    /// Returns `Ok(())` when all hashes match, or the first `HashMismatch`
    /// encountered.
    pub fn verify(&self) -> Result<()> {
        for (path, expected) in &self.manifest.files {
            let data = self
                .content
                .get(path)
                .ok_or_else(|| ModError::InvalidPackage {
                    reason: format!("manifest references missing file '{path}'"),
                })?;
            let actual = hex_sha256(data);
            if &actual != expected {
                return Err(ModError::HashMismatch {
                    path: path.clone(),
                    expected: expected.clone(),
                    actual,
                });
            }
        }
        Ok(())
    }

    // ── Write ─────────────────────────────────────────────────────────────

    /// Serialise the package to a `.cu` file on disk.
    pub fn write(&self, path: &Path) -> Result<()> {
        let file = std::fs::File::create(path)?;
        self.write_to(file)
    }

    /// Serialise the package to any `Write + Seek` sink.
    pub fn write_to<W: Write + std::io::Seek>(&self, sink: W) -> Result<()> {
        let opts: FileOptions<'static, ()> =
            FileOptions::default().compression_method(CompressionMethod::Deflated);

        let mut zip = ZipWriter::new(sink);

        // meta.json
        zip.start_file("meta.json", opts)?;
        zip.write_all(&serde_json::to_vec_pretty(&self.meta)?)?;

        // manifest.toml
        zip.start_file("manifest.toml", opts)?;
        zip.write_all(toml::to_string_pretty(&self.manifest)?.as_bytes())?;

        // content files
        for (rel_path, data) in &self.content {
            zip.start_file(rel_path, opts)?;
            zip.write_all(data)?;
        }

        // preview (optional)
        if let Some(png) = &self.preview {
            zip.start_file("preview.png", opts)?;
            zip.write_all(png)?;
        }

        zip.finish()?;
        Ok(())
    }

    // ── Builder ───────────────────────────────────────────────────────────

    /// Start building a package with the given identity.
    pub fn builder(meta: Meta) -> PackageBuilder {
        PackageBuilder {
            meta,
            content: HashMap::new(),
            preview: None,
        }
    }
}

// ── PackageBuilder ────────────────────────────────────────────────────────────

/// Fluent builder for [`ModPackage`].
///
/// Computes SHA-256 hashes automatically; callers only supply raw bytes.
pub struct PackageBuilder {
    meta: Meta,
    content: HashMap<String, Vec<u8>>,
    preview: Option<Vec<u8>>,
}

impl PackageBuilder {
    /// Add a content file.  `path` should be relative to the archive root,
    /// e.g. `"content/map.json"`.
    pub fn add_content(mut self, path: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        self.content.insert(path.into(), data.into());
        self
    }

    /// Set the optional 256×256 preview thumbnail.
    pub fn preview(mut self, png: Vec<u8>) -> Self {
        self.preview = Some(png);
        self
    }

    /// Consume the builder and produce a [`ModPackage`] with a computed manifest.
    pub fn build(self) -> ModPackage {
        let mut manifest = Manifest::default();
        for (path, data) in &self.content {
            manifest.insert(path, hex_sha256(data));
        }
        ModPackage {
            meta: self.meta,
            manifest,
            content: self.content,
            preview: self.preview,
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn sample_meta() -> Meta {
        Meta {
            id: "test-mod".into(),
            name: "Test Mod".into(),
            version: "0.1.0".into(),
            author: "Tester".into(),
            description: "Unit test package".into(),
            depends: vec![],
        }
    }

    #[test]
    fn build_write_open_roundtrip() {
        let pkg = ModPackage::builder(sample_meta())
            .add_content("content/map.json", br#"{"name":"test"}"#.to_vec())
            .add_content("content/script.lua", b"print('hi')".to_vec())
            .build();

        // Serialise to an in-memory buffer
        let mut buf = Vec::new();
        pkg.write_to(Cursor::new(&mut buf)).unwrap();

        // Read back
        let loaded = ModPackage::from_reader(Cursor::new(&buf)).unwrap();
        assert_eq!(loaded.meta.id, "test-mod");
        assert_eq!(loaded.meta.version, "0.1.0");
        assert!(loaded.content.contains_key("content/map.json"));
        assert!(loaded.content.contains_key("content/script.lua"));
    }

    #[test]
    fn manifest_hashes_verified() {
        let pkg = ModPackage::builder(sample_meta())
            .add_content("content/data.bin", b"binary data".to_vec())
            .build();

        let mut buf = Vec::new();
        pkg.write_to(Cursor::new(&mut buf)).unwrap();

        let loaded = ModPackage::from_reader(Cursor::new(&buf)).unwrap();
        loaded.verify().unwrap(); // must not error
    }

    #[test]
    fn verify_detects_tamper() {
        let mut pkg = ModPackage::builder(sample_meta())
            .add_content("content/data.bin", b"original".to_vec())
            .build();

        // Tamper: wrong hash in manifest but correct content
        pkg.manifest
            .files
            .insert("content/data.bin".into(), "deadbeef".into());

        assert!(pkg.verify().is_err());
    }

    #[test]
    fn meta_fields_preserved() {
        let meta = sample_meta();
        let pkg = ModPackage::builder(meta).build();
        assert_eq!(pkg.meta.author, "Tester");
        assert_eq!(pkg.meta.description, "Unit test package");
    }
}
