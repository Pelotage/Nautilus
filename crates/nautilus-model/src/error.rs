//! Validation errors.

use std::fmt;

/// Errors raised when validating domain objects.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelError {
    /// An identifier is empty; names the field.
    EmptyId(&'static str),
    /// A number is non-finite or out of range; names the field.
    InvalidNumber {
        /// Field name.
        field: &'static str,
        /// Offending value.
        value: f64,
    },
    /// Latitude outside [-90, 90] or NaN.
    LatitudeOutOfRange(f64),
    /// Longitude outside [-180, 180] or NaN.
    LongitudeOutOfRange(f64),
    /// A chain with no elements.
    EmptyChain,
    /// Consecutive elements do not share a location.
    Disconnected {
        /// Id of the earlier element.
        after: String,
        /// Id of the later element.
        before: String,
    },
    /// An element id appears more than once in a chain.
    DuplicateId(String),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelError::EmptyId(w) => write!(f, "empty id: {w}"),
            ModelError::InvalidNumber { field, value } => {
                write!(f, "invalid number for {field}: {value}")
            }
            ModelError::LatitudeOutOfRange(v) => write!(f, "latitude out of range: {v}"),
            ModelError::LongitudeOutOfRange(v) => write!(f, "longitude out of range: {v}"),
            ModelError::EmptyChain => write!(f, "transport chain has no elements"),
            ModelError::Disconnected { after, before } => {
                write!(f, "element {before} does not start where {after} ends")
            }
            ModelError::DuplicateId(id) => write!(f, "duplicate element id: {id}"),
        }
    }
}

impl std::error::Error for ModelError {}
