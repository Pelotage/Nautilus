//! Factorset loading, pinning, digest verification, license metadata.

mod digest;
mod error;
mod manifest;
mod table;

pub use digest::sha256_hex;
pub use error::FactorError;
pub use manifest::{Factorset, Manifest, Redistributable};
pub use table::{Table, parse_csv, parse_f64};
