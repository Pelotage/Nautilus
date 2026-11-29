//! Consignments, legs, hubs and transport chains.

use std::collections::HashSet;

use nautilus_units::{Kilometres, Tonnes};
use serde::{Deserialize, Serialize};

use crate::{
    error::ModelError,
    location::Location,
    quality::{DataQuality, Mode},
};

fn non_empty(s: &str, field: &'static str) -> Result<(), ModelError> {
    if s.is_empty() {
        Err(ModelError::EmptyId(field))
    } else {
        Ok(())
    }
}

/// Goods being moved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Consignment {
    /// Identifier.
    pub id: String,
    /// Mass.
    pub mass: Tonnes,
}

impl Consignment {
    /// Checks id non-empty and mass finite and positive.
    pub fn validate(&self) -> Result<(), ModelError> {
        non_empty(&self.id, "consignment.id")?;
        let m = self.mass.0;
        if !(m.is_finite() && m > 0.0) {
            return Err(ModelError::InvalidNumber {
                field: "consignment.mass",
                value: m,
            });
        }
        Ok(())
    }
}

/// A consignment made of a number of parcels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParcelConsignment {
    /// The consignment.
    pub consignment: Consignment,
    /// Number of parcels.
    pub parcel_count: u32,
}

/// Key of a transport operation category.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TocKey {
    /// Mode.
    pub mode: Mode,
    /// Identifier.
    pub id: String,
}

/// Key of a hub operation category.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct HocKey {
    /// Identifier.
    pub id: String,
}

/// Where a leg's data came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LegSource {
    /// Supplied by the user.
    Supplied {
        /// Data quality.
        quality: DataQuality,
    },
    /// Filled in by an inference rule.
    Inferred {
        /// Rule identifier.
        rule_id: String,
    },
}

/// One movement between two locations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Leg {
    /// Identifier.
    pub id: String,
    /// Mode.
    pub mode: Mode,
    /// Start.
    pub origin: Location,
    /// End.
    pub destination: Location,
    /// Distance, if known.
    pub distance: Option<Kilometres>,
    /// Transport operation category.
    pub toc: TocKey,
    /// Provenance.
    pub source: LegSource,
}

impl Leg {
    /// Checks ids, locations, distance, TOC key and source.
    pub fn validate(&self) -> Result<(), ModelError> {
        non_empty(&self.id, "leg.id")?;
        self.origin.validate()?;
        self.destination.validate()?;
        if let Some(d) = self.distance
            && !(d.0.is_finite() && d.0 >= 0.0)
        {
            return Err(ModelError::InvalidNumber {
                field: "leg.distance",
                value: d.0,
            });
        }
        non_empty(&self.toc.id, "leg.toc.id")?;
        if let LegSource::Inferred { rule_id } = &self.source {
            non_empty(rule_id, "leg.source.rule_id")?;
        }
        Ok(())
    }
}

/// Kind of hub.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HubKind {
    /// Seaport.
    Port,
    /// Airport.
    Airport,
    /// Warehouse.
    Warehouse,
    /// Parcel sorting hub.
    ParcelSortingHub,
    /// Intermodal terminal.
    Terminal,
}

/// A transshipment or storage site.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hub {
    /// Identifier.
    pub id: String,
    /// Kind.
    pub kind: HubKind,
    /// Position.
    pub location: Location,
}

/// A stay at a hub.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HubStay {
    /// Identifier.
    pub id: String,
    /// The hub.
    pub hub: Hub,
    /// Hub operation category.
    pub hoc: HocKey,
}

impl HubStay {
    /// Checks ids, hub location and HOC key.
    pub fn validate(&self) -> Result<(), ModelError> {
        non_empty(&self.id, "hub_stay.id")?;
        non_empty(&self.hub.id, "hub.id")?;
        self.hub.location.validate()?;
        non_empty(&self.hoc.id, "hub_stay.hoc.id")
    }
}

/// A delivery stop with a parcel count.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    /// Position.
    pub location: Location,
    /// Parcels delivered.
    pub parcels: u32,
}

/// An element of a chain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ChainElement {
    /// A leg.
    Leg(Leg),
    /// A hub stay.
    Hub(HubStay),
}

impl ChainElement {
    /// The element's id.
    pub fn id(&self) -> &str {
        match self {
            ChainElement::Leg(l) => &l.id,
            ChainElement::Hub(h) => &h.id,
        }
    }
    fn start(&self) -> &str {
        match self {
            ChainElement::Leg(l) => &l.origin.id,
            ChainElement::Hub(h) => &h.hub.location.id,
        }
    }
    fn end(&self) -> &str {
        match self {
            ChainElement::Leg(l) => &l.destination.id,
            ChainElement::Hub(h) => &h.hub.location.id,
        }
    }
    fn validate(&self) -> Result<(), ModelError> {
        match self {
            ChainElement::Leg(l) => l.validate(),
            ChainElement::Hub(h) => h.validate(),
        }
    }
}

/// A consignment's ordered journey.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransportChain {
    /// The goods.
    pub consignment: Consignment,
    /// Legs and hub stays in order.
    pub elements: Vec<ChainElement>,
}

impl TransportChain {
    /// Validates consignment and elements, then id uniqueness and connectivity.
    pub fn validate(&self) -> Result<(), ModelError> {
        self.consignment.validate()?;
        if self.elements.is_empty() {
            return Err(ModelError::EmptyChain);
        }
        for e in &self.elements {
            e.validate()?;
        }
        let mut seen = HashSet::new();
        for e in &self.elements {
            if !seen.insert(e.id()) {
                return Err(ModelError::DuplicateId(e.id().to_string()));
            }
        }
        for w in self.elements.windows(2) {
            if w[0].end() != w[1].start() {
                return Err(ModelError::Disconnected {
                    after: w[0].id().to_string(),
                    before: w[1].id().to_string(),
                });
            }
        }
        Ok(())
    }
}

/// A shipment: an id and its chain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shipment {
    /// Identifier.
    pub id: String,
    /// The chain.
    pub chain: TransportChain,
}

impl Shipment {
    /// Checks id and chain.
    pub fn validate(&self) -> Result<(), ModelError> {
        non_empty(&self.id, "shipment.id")?;
        self.chain.validate()
    }
}
