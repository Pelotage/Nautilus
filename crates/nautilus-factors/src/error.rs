//! Factorset errors.

use std::fmt;

/// Failure to load, verify or read a factorset.
#[derive(Debug, Clone, PartialEq)]
pub enum FactorError {
    /// A file could not be read.
    Io {
        /// Path that failed.
        path: String,
        /// OS error message.
        msg: String,
    },
    /// The manifest is malformed.
    Manifest(String),
    /// A file's bytes do not match its manifest digest.
    DigestMismatch {
        /// File name.
        file: String,
        /// Digest in the manifest.
        expected: String,
        /// Digest of the bytes read.
        actual: String,
    },
    /// The manifest digest differs from the pinned one.
    PinMismatch {
        /// Pinned digest.
        expected: String,
        /// Digest of the manifest read.
        actual: String,
    },
    /// No table with this file name.
    MissingTable(String),
    /// No column with this name.
    MissingColumn {
        /// File name.
        file: String,
        /// Column name.
        column: String,
    },
    /// No metadata entry with this key.
    MissingMeta(String),
    /// CSV uses a feature this reader rejects (quoting).
    UnsupportedCsv {
        /// File name.
        file: String,
        /// 1-based line number.
        line: usize,
    },
    /// A row's field count differs from the header's.
    RaggedRow {
        /// File name.
        file: String,
        /// 1-based line number.
        line: usize,
    },
    /// A field is not a finite number.
    BadNumber {
        /// File name.
        file: String,
        /// 1-based data row number.
        line: usize,
        /// Column name.
        column: String,
    },
}

impl fmt::Display for FactorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, msg } => write!(f, "cannot read {path}: {msg}"),
            Self::Manifest(m) => write!(f, "bad manifest: {m}"),
            Self::DigestMismatch {
                file,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "digest mismatch for {file}: expected {expected}, got {actual}"
                )
            }
            Self::PinMismatch { expected, actual } => {
                write!(
                    f,
                    "factorset pin mismatch: expected {expected}, got {actual}"
                )
            }
            Self::MissingTable(t) => write!(f, "missing table {t}"),
            Self::MissingColumn { file, column } => {
                write!(f, "missing column {column} in {file}")
            }
            Self::MissingMeta(k) => write!(f, "missing metadata key {k}"),
            Self::UnsupportedCsv { file, line } => {
                write!(f, "unsupported CSV (quoted field) in {file} line {line}")
            }
            Self::RaggedRow { file, line } => {
                write!(f, "row with wrong field count in {file} line {line}")
            }
            Self::BadNumber { file, line, column } => {
                write!(f, "bad number in {file} row {line} column {column}")
            }
        }
    }
}

impl std::error::Error for FactorError {}
