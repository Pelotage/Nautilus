//! Data-quality classification and transport modes.

use serde::{Deserialize, Serialize};

/// Transport mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Mode {
    /// Air freight.
    Air,
    /// Ocean freight.
    Ocean,
    /// Road freight.
    Road,
    /// Parcel network.
    Parcel,
}

/// ISO 14083 data category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    /// Measured primary data.
    Primary,
    /// Modelled data.
    Modelled,
    /// Default values.
    Default,
}

/// GHG Protocol Scope 3 data source kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceKind {
    /// Primary data.
    Primary,
    /// Secondary data.
    Secondary,
    /// Spend-based estimate.
    SpendBased,
}

/// Quality of a data point on both axes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataQuality {
    /// ISO 14083 data category.
    pub tier: Tier,
    /// GHG Protocol source kind.
    pub source_kind: SourceKind,
}
