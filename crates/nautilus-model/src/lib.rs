//! Domain types and validation (Shipment, TransportChain, Leg, Hub...). No math, no I/O.

pub mod chain;
pub mod error;
pub mod location;
pub mod quality;

pub use chain::*;
pub use error::ModelError;
pub use location::*;
pub use quality::*;
