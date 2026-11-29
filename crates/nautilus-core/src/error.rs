//! Engine errors.

use nautilus_model::{HocKey, ModelError, TocKey};
use std::fmt;

/// Errors raised by the engine and its seams.
#[derive(Debug, Clone, PartialEq)]
pub enum CoreError {
    /// Invalid domain input.
    Model(ModelError),
    /// No intensity for this TOC.
    UnknownToc(TocKey),
    /// No intensity for this HOC.
    UnknownHoc(HocKey),
    /// A quantity was NaN or infinite; names the quantity.
    NonFinite(&'static str),
    /// An allocation share outside [0, 1] or not finite.
    InvalidShare(f64),
    /// A distance model failed; carries its message.
    Distance(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(e) => write!(f, "model error: {e}"),
            Self::UnknownToc(k) => write!(f, "unknown TOC: {}", k.id),
            Self::UnknownHoc(k) => write!(f, "unknown HOC: {}", k.id),
            Self::NonFinite(w) => write!(f, "non-finite value: {w}"),
            Self::InvalidShare(s) => write!(f, "invalid allocation share: {s}"),
            Self::Distance(m) => write!(f, "distance: {m}"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<ModelError> for CoreError {
    fn from(e: ModelError) -> Self {
        Self::Model(e)
    }
}
