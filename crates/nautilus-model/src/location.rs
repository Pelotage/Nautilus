//! Locations.

use serde::{Deserialize, Serialize};

use crate::error::ModelError;

/// A named point on Earth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Location {
    /// Identifier.
    pub id: String,
    /// Latitude in degrees.
    pub lat_deg: f64,
    /// Longitude in degrees.
    pub lon_deg: f64,
}

impl Location {
    /// Checks id non-empty and coordinates finite and in range.
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.id.is_empty() {
            return Err(ModelError::EmptyId("location.id"));
        }
        // Negated range check also rejects NaN.
        if !(-90.0..=90.0).contains(&self.lat_deg) {
            return Err(ModelError::LatitudeOutOfRange(self.lat_deg));
        }
        if !(-180.0..=180.0).contains(&self.lon_deg) {
            return Err(ModelError::LongitudeOutOfRange(self.lon_deg));
        }
        Ok(())
    }
}
