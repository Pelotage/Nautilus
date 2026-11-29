//! The ocean [`ModePipeline`].

use nautilus_core::{CoreError, Ctx, ElementResult, MethodProfile, ModePipeline};
use nautilus_model::{Consignment, Leg, Mode};

/// Ocean pipeline over borrowed method profiles.
pub struct OceanPipeline<'a> {
    /// Offered profiles.
    pub profiles: Vec<&'a dyn MethodProfile>,
}

impl ModePipeline for OceanPipeline<'_> {
    fn mode(&self) -> Mode {
        Mode::Ocean
    }
    fn supports(&self, leg: &Leg) -> bool {
        leg.mode == Mode::Ocean
    }
    fn profiles(&self) -> &[&dyn MethodProfile] {
        &self.profiles
    }
    /// A caller-supplied leg distance is treated as SFD (no further DAF is applied).
    fn compute_leg(
        &self,
        leg: &Leg,
        consignment: &Consignment,
        p: &dyn MethodProfile,
        ctx: &Ctx,
    ) -> Result<ElementResult, CoreError> {
        nautilus_core::compute_leg(leg, consignment, p, ctx)
    }
}
