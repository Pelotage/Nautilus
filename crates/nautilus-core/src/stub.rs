//! Fixed-value providers for tests and examples, not real factor data.

use crate::{
    AllocationRule, CoreError, Ctx, DistanceModel, EmissionIntensity, Gwp100, GwpSet, HocProvider,
    MethodProfile, OriginDestination, Scope, TocProvider, VehicleActivity,
};
use nautilus_model::{Consignment, DataQuality, HocKey, Mode, SourceKind, Tier, TocKey};
use nautilus_trace::{FactorRef, MethodId, Traced};
use nautilus_units::{Kilometres, Ratio};
use std::collections::BTreeMap;

fn stub_leaf(i: EmissionIntensity, label: String) -> Traced<EmissionIntensity> {
    Traced::leaf(i, label)
        .with_factor(FactorRef {
            source: "stub".into(),
            digest: "none".into(),
        })
        .with_quality(DataQuality {
            tier: Tier::Default,
            source_kind: SourceKind::Secondary,
        })
}

/// TOC intensities keyed by `TocKey.id`.
pub struct StubTocTable(pub BTreeMap<String, EmissionIntensity>);

impl TocProvider for StubTocTable {
    fn intensity(&self, k: &TocKey, _c: &Ctx) -> Result<Traced<EmissionIntensity>, CoreError> {
        let i = *self
            .0
            .get(&k.id)
            .ok_or_else(|| CoreError::UnknownToc(k.clone()))?;
        Ok(stub_leaf(i, format!("TOC intensity {}", k.id)))
    }
}

/// HOC intensities keyed by `HocKey.id`.
pub struct StubHocTable(pub BTreeMap<String, EmissionIntensity>);

impl HocProvider for StubHocTable {
    fn intensity(&self, k: &HocKey, _c: &Ctx) -> Result<Traced<EmissionIntensity>, CoreError> {
        let i = *self
            .0
            .get(&k.id)
            .ok_or_else(|| CoreError::UnknownHoc(k.clone()))?;
        Ok(stub_leaf(i, format!("HOC intensity {}", k.id)))
    }
}

/// Great-circle distance for any mode.
pub struct GreatCircleDistance;

impl DistanceModel for GreatCircleDistance {
    fn distance(&self, od: &OriginDestination, _m: Mode) -> Result<Traced<Kilometres>, CoreError> {
        let d = nautilus_geo::great_circle(&od.origin, &od.destination);
        Ok(
            Traced::leaf(d, "great-circle distance").with_quality(DataQuality {
                tier: Tier::Modelled,
                source_kind: SourceKind::Secondary,
            }),
        )
    }
}

/// Allocation by consignment mass over vehicle payload.
pub struct MassShare;

impl AllocationRule for MassShare {
    fn share(&self, c: &Consignment, v: &VehicleActivity) -> Result<Traced<Ratio>, CoreError> {
        let s = c.mass.0 / v.payload.0;
        if !s.is_finite() || !(0.0..=1.0).contains(&s) {
            return Err(CoreError::InvalidShare(s));
        }
        Ok(Traced::leaf(Ratio(s), "mass share"))
    }
}

/// A stub method profile: supplied tables, great-circle distance, mass share, AR6, WTW.
pub struct StubProfile {
    /// TOC table.
    pub toc: StubTocTable,
    /// HOC table.
    pub hoc: StubHocTable,
}

static DISTANCE: GreatCircleDistance = GreatCircleDistance;
static ALLOCATION: MassShare = MassShare;
static GWP: Gwp100 = Gwp100::Ar6;

impl MethodProfile for StubProfile {
    fn toc_provider(&self) -> &dyn TocProvider {
        &self.toc
    }
    fn hoc_provider(&self) -> &dyn HocProvider {
        &self.hoc
    }
    fn distance_model(&self) -> &dyn DistanceModel {
        &DISTANCE
    }
    fn allocation(&self) -> &dyn AllocationRule {
        &ALLOCATION
    }
    fn gwp(&self) -> &dyn GwpSet {
        &GWP
    }
    fn scope(&self) -> Scope {
        Scope::Wtw
    }
    fn id(&self) -> MethodId {
        MethodId("stub".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nautilus_units::Tonnes;

    fn cons(t: f64) -> Consignment {
        Consignment {
            id: "c".into(),
            mass: Tonnes(t),
        }
    }

    /// Validates that a missing key yields UnknownToc/UnknownHoc and the message names the key.
    /// Oracle: the key id "missing-lane" supplied by the test.
    #[test]
    fn stub_unknown_key_names_it() {
        let toc = StubTocTable(BTreeMap::new());
        let k = TocKey {
            mode: Mode::Road,
            id: "missing-lane".into(),
        };
        let e = toc.intensity(&k, &Ctx::default()).unwrap_err();
        assert!(matches!(e, CoreError::UnknownToc(_)));
        assert!(e.to_string().contains("missing-lane"));
        let hoc = StubHocTable(BTreeMap::new());
        let k = HocKey {
            id: "missing-lane".into(),
        };
        let e = hoc.intensity(&k, &Ctx::default()).unwrap_err();
        assert!(matches!(e, CoreError::UnknownHoc(_)));
        assert!(e.to_string().contains("missing-lane"));
    }

    /// Validates the share bounds. Oracle: 5/4 = 1.25 (rejected), 2/4 = 0.5, x/0 = non-finite (rejected).
    #[test]
    fn mass_share_rejects_over_one() {
        let v = |p| VehicleActivity { payload: Tonnes(p) };
        assert_eq!(
            MassShare.share(&cons(5.0), &v(4.0)).unwrap_err(),
            CoreError::InvalidShare(1.25)
        );
        assert_eq!(
            MassShare.share(&cons(2.0), &v(4.0)).unwrap().value,
            Ratio(0.5)
        );
        assert!(matches!(
            MassShare.share(&cons(2.0), &v(0.0)),
            Err(CoreError::InvalidShare(_))
        ));
    }

    /// Validates the stub profile's fixed identity. Oracle: values specified in the task/plan.
    #[test]
    fn stub_profile_reports_id_and_scope() {
        let p = StubProfile {
            toc: StubTocTable(BTreeMap::new()),
            hoc: StubHocTable(BTreeMap::new()),
        };
        assert_eq!(p.id(), MethodId("stub".into()));
        assert_eq!(p.scope(), Scope::Wtw);
        assert_eq!(p.gwp().id(), "IPCC-AR6-GWP100");
    }
}
