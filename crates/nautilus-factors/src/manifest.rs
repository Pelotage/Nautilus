//! Factorset manifest and loading.

use crate::{FactorError, Table, parse_csv, sha256_hex};
use nautilus_trace::FactorRef;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Whether a factorset may be redistributed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Redistributable {
    /// Redistribution allowed.
    Yes,
    /// Redistribution not allowed.
    No,
    /// Not yet confirmed.
    Unconfirmed,
}

/// Parsed `manifest.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    /// Source identifier.
    pub id: String,
    /// Publisher name.
    pub publisher: String,
    /// Data vintage (year).
    pub vintage: u16,
    /// Licence identifier.
    pub license: String,
    /// Redistribution status.
    pub redistributable: Redistributable,
    /// Where the data came from.
    pub source_url: String,
    /// Free-form method notes.
    pub notes: String,
    /// String-valued metadata.
    pub metadata: BTreeMap<String, String>,
    /// File name to `sha256:<hex>`.
    pub files: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    id: String,
    publisher: String,
    vintage: u16,
    license: String,
    redistributable: Redistributable,
    source_url: String,
    notes: String,
    #[serde(default)]
    metadata: BTreeMap<String, toml::Value>,
    files: BTreeMap<String, String>,
}

impl Manifest {
    /// Parses manifest text, validating metadata types and file names.
    pub fn parse(text: &str) -> Result<Self, FactorError> {
        let raw: Raw = toml::from_str(text).map_err(|e| FactorError::Manifest(e.to_string()))?;
        let mut metadata = BTreeMap::new();
        for (k, v) in raw.metadata {
            match v {
                toml::Value::String(s) => metadata.insert(k, s),
                _ => {
                    return Err(FactorError::Manifest(format!(
                        "metadata key {k} must be a string"
                    )));
                }
            };
        }
        if raw.files.is_empty() {
            return Err(FactorError::Manifest("files is empty".into()));
        }
        for name in raw.files.keys() {
            if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
                return Err(FactorError::Manifest(format!(
                    "file name {name} must be a plain name"
                )));
            }
        }
        Ok(Self {
            id: raw.id,
            publisher: raw.publisher,
            vintage: raw.vintage,
            license: raw.license,
            redistributable: raw.redistributable,
            source_url: raw.source_url,
            notes: raw.notes,
            metadata,
            files: raw.files,
        })
    }
}

/// A verified factorset: manifest, its digest and the parsed CSV tables.
#[derive(Debug, Clone, PartialEq)]
pub struct Factorset {
    /// The manifest.
    pub manifest: Manifest,
    /// `sha256:` digest of the manifest bytes; addresses the whole set.
    pub digest: String,
    /// Parsed `*.csv` files by name.
    pub tables: BTreeMap<String, Table>,
}

fn read(path: &Path) -> Result<Vec<u8>, FactorError> {
    std::fs::read(path).map_err(|e| FactorError::Io {
        path: path.display().to_string(),
        msg: e.to_string(),
    })
}

impl Factorset {
    /// Loads `dir/manifest.toml`, verifies every listed file's digest, parses CSVs.
    pub fn load(dir: &Path) -> Result<Self, FactorError> {
        let bytes = read(&dir.join("manifest.toml"))?;
        let text = std::str::from_utf8(&bytes).map_err(|e| FactorError::Manifest(e.to_string()))?;
        let manifest = Manifest::parse(text)?;
        let mut tables = BTreeMap::new();
        for (name, expected) in &manifest.files {
            let data = read(&dir.join(name))?;
            let actual = sha256_hex(&data);
            if &actual != expected {
                return Err(FactorError::DigestMismatch {
                    file: name.clone(),
                    expected: expected.clone(),
                    actual,
                });
            }
            if name.ends_with(".csv") {
                let t = std::str::from_utf8(&data)
                    .map_err(|e| FactorError::Manifest(format!("{name}: {e}")))?;
                tables.insert(name.clone(), parse_csv(t, name)?);
            }
        }
        Ok(Self {
            digest: sha256_hex(&bytes),
            manifest,
            tables,
        })
    }

    /// Like [`Factorset::load`] but fails unless the manifest digest equals `expected_digest`.
    pub fn load_pinned(dir: &Path, expected_digest: &str) -> Result<Self, FactorError> {
        let fs = Self::load(dir)?;
        if fs.digest != expected_digest {
            return Err(FactorError::PinMismatch {
                expected: expected_digest.into(),
                actual: fs.digest,
            });
        }
        Ok(fs)
    }

    /// The table loaded from `file`.
    pub fn table(&self, file: &str) -> Result<&Table, FactorError> {
        self.tables
            .get(file)
            .ok_or_else(|| FactorError::MissingTable(file.into()))
    }

    /// The metadata value for `key`.
    pub fn meta(&self, key: &str) -> Result<&str, FactorError> {
        self.manifest
            .metadata
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| FactorError::MissingMeta(key.into()))
    }

    /// Trace reference: source is the manifest id, digest the factorset digest.
    pub fn factor_ref(&self) -> FactorRef {
        FactorRef {
            source: self.manifest.id.clone(),
            digest: self.digest.clone(),
        }
    }
}
