//! Trait seams the engine computes through.

use crate::{CoreError, EmissionIntensity, GwpSet};
use nautilus_model::{Consignment, HocKey, Location, Mode, TocKey};
use nautilus_trace::{MethodId, Traced};
use nautilus_units::{Kilometres, Ratio, Tonnes};
use serde::{Deserialize, Serialize};

/// Which emission scope a method reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scope {
    /// Tank-to-wheel.
    Ttw,
    /// Well-to-tank.
    Wtt,
    /// Well-to-wheel.
    Wtw,
}

/// Origin and destination of a leg.
#[derive(Debug, Clone, PartialEq)]
pub struct OriginDestination {
    /// Origin.
    pub origin: Location,
    /// Destination.
    pub destination: Location,
}

/// Vehicle-level activity used for allocation.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleActivity {
    /// Payload carried by the vehicle.
    pub payload: Tonnes,
}

/// Per-calculation inputs, such as reporting date, arrive here in later milestones.
#[derive(Debug, Clone, Default)]
pub struct Ctx {}

/// Supplies transport operation category intensities.
pub trait TocProvider {
    /// Intensity (g per t·km) for the TOC.
    fn intensity(&self, k: &TocKey, c: &Ctx) -> Result<Traced<EmissionIntensity>, CoreError>;
}

/// Supplies hub operation category intensities.
pub trait HocProvider {
    /// Intensity (g per t) for the HOC.
    fn intensity(&self, k: &HocKey, c: &Ctx) -> Result<Traced<EmissionIntensity>, CoreError>;
}

/// Computes the distance of a leg.
pub trait DistanceModel {
    /// Distance between origin and destination for the mode.
    fn distance(&self, od: &OriginDestination, m: Mode) -> Result<Traced<Kilometres>, CoreError>;
}

/// Allocates vehicle emissions to a consignment.
pub trait AllocationRule {
    /// Share of the vehicle activity attributed to the consignment.
    fn share(&self, c: &Consignment, v: &VehicleActivity) -> Result<Traced<Ratio>, CoreError>;
}

/// A bundle of seams defining a calculation method.
pub trait MethodProfile {
    /// TOC intensity source.
    fn toc_provider(&self) -> &dyn TocProvider;
    /// HOC intensity source.
    fn hoc_provider(&self) -> &dyn HocProvider;
    /// Distance model.
    fn distance_model(&self) -> &dyn DistanceModel;
    /// Allocation rule.
    fn allocation(&self) -> &dyn AllocationRule;
    /// GWP set.
    fn gwp(&self) -> &dyn GwpSet;
    /// Reported scope.
    fn scope(&self) -> Scope;
    /// Method identifier.
    fn id(&self) -> MethodId;
}
