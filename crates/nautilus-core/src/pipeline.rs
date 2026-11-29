//! The per-mode pipeline contract.

use crate::{CoreError, Ctx, MethodProfile};
use nautilus_model::{Consignment, Leg, Mode};
use nautilus_trace::Traced;
use nautilus_units::GramsCO2e;
use serde::Serialize;

/// Emissions of one chain element (a leg or a hub stay).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ElementResult {
    /// Element identifier.
    pub element_id: String,
    /// Mode; `None` for hub stays.
    pub mode: Option<Mode>,
    /// Tank-to-wheel emissions.
    pub ttw: Traced<GramsCO2e>,
    /// Well-to-tank emissions.
    pub wtt: Traced<GramsCO2e>,
    /// Well-to-wheel emissions.
    pub wtw: Traced<GramsCO2e>,
}

/// A mode's calculation pipeline.
pub trait ModePipeline {
    /// The mode served.
    fn mode(&self) -> Mode;
    /// Whether this pipeline can compute the leg.
    fn supports(&self, leg: &Leg) -> bool;
    /// Method profiles this pipeline offers.
    fn profiles(&self) -> &[&dyn MethodProfile];
    /// Computes a leg. `consignment` is added compared with plan 0001 because a leg needs the mass.
    fn compute_leg(
        &self,
        leg: &Leg,
        consignment: &Consignment,
        p: &dyn MethodProfile,
        ctx: &Ctx,
    ) -> Result<ElementResult, CoreError>;
}
