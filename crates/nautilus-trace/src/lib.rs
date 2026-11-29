//! Traced<T>: values with provenance and data quality.

use nautilus_model::DataQuality;
use serde::{Deserialize, Serialize};

/// Identifier of the calculation method that produced a value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MethodId(pub String);

/// Reference to an emission-factor source and its content digest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactorRef {
    /// Name of the factor source.
    pub source: String,
    /// Content digest of the factor data (e.g. `sha256:...`).
    pub digest: String,
}

/// One node of a provenance tree; `inputs` are the nodes it was derived from, in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Provenance {
    /// Human-readable name of the quantity.
    pub label: String,
    /// The value itself, as JSON, so the audit trail shows the number.
    pub value: serde_json::Value,
    /// Method that produced the value, if any.
    pub method: Option<MethodId>,
    /// Emission factor used, if any.
    pub factor: Option<FactorRef>,
    /// Data quality of the value, if assessed.
    pub quality: Option<DataQuality>,
    /// Provenance of the inputs, in the order given at derivation.
    pub inputs: Vec<Provenance>,
}

/// A value together with its provenance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Traced<T> {
    /// The value itself.
    pub value: T,
    /// How the value came to be.
    pub node: Provenance,
}

impl<T: Serialize> Traced<T> {
    /// A value with no method, factor, quality or inputs.
    pub fn leaf(value: T, label: impl Into<String>) -> Self {
        let json = serde_json::to_value(&value).expect("value must serialize to JSON");
        Self {
            value,
            node: Provenance {
                label: label.into(),
                value: json,
                method: None,
                factor: None,
                quality: None,
                inputs: Vec::new(),
            },
        }
    }

    /// A value derived from `inputs`, which are cloned into the node in the given order.
    pub fn derived(value: T, label: impl Into<String>, inputs: &[&Provenance]) -> Self {
        let mut t = Self::leaf(value, label);
        t.node.inputs = inputs.iter().map(|p| (*p).clone()).collect();
        t
    }
}

impl<T> Traced<T> {
    /// Sets the data quality on the node.
    pub fn with_quality(mut self, q: DataQuality) -> Self {
        self.node.quality = Some(q);
        self
    }

    /// Sets the factor reference on the node.
    pub fn with_factor(mut self, f: FactorRef) -> Self {
        self.node.factor = Some(f);
        self
    }

    /// Sets the method on the node.
    pub fn with_method(mut self, m: MethodId) -> Self {
        self.node.method = Some(m);
        self
    }
}

/// Pretty-printed JSON of a provenance tree (field order fixed by declaration).
pub fn to_json(node: &Provenance) -> String {
    serde_json::to_string_pretty(node)
        .expect("Provenance contains only strings and enums; serialization cannot fail")
}
