//! Trade-lane TOC provider and method profile (Clean Cargo / GLEC style g CO2e per TEU-km).

use crate::route::{OceanRouteError, PassagePolicy, SeaRouteGraph, SfdDistance};
use nautilus_core::stub::{MassShare, StubHocTable};
use nautilus_core::{
    AllocationRule, CoreError, Ctx, DistanceModel, EmissionIntensity, GasVector, Gwp100, GwpSet,
    HocProvider, MethodProfile, Scope, TocProvider,
};
use nautilus_factors::{FactorError, Factorset, parse_f64};
use nautilus_model::{DataQuality, SourceKind, Tier, TocKey};
use nautilus_trace::{FactorRef, MethodId, Traced};
use std::collections::BTreeMap;
use std::fmt;

/// GLEC Framework default mass per loaded TEU, tonnes (research report "Ocean freight emission
/// drivers", ~line 141).
pub const DEFAULT_TONNES_PER_TEU: f64 = 10.0;

/// Errors from building the ocean trade-lane profile.
#[derive(Debug, Clone, PartialEq)]
pub enum OceanError {
    /// Factorset loading or parsing failed.
    Factors(FactorError),
    /// Sea network failed.
    Route(OceanRouteError),
    /// The lanes factorset breaks the contract; names the problem.
    BadFactorset(String),
}

impl fmt::Display for OceanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Factors(e) => write!(f, "factors: {e}"),
            Self::Route(e) => write!(f, "route: {e}"),
            Self::BadFactorset(m) => write!(f, "bad lanes factorset: {m}"),
        }
    }
}

impl std::error::Error for OceanError {}

impl From<FactorError> for OceanError {
    fn from(e: FactorError) -> Self {
        Self::Factors(e)
    }
}

impl From<OceanRouteError> for OceanError {
    fn from(e: OceanRouteError) -> Self {
        Self::Route(e)
    }
}

fn bad(m: impl Into<String>) -> OceanError {
    OceanError::BadFactorset(m.into())
}

fn meta<'a>(fs: &'a Factorset, key: &str) -> Result<&'a str, OceanError> {
    match fs.meta(key) {
        Ok(v) if !v.trim().is_empty() => Ok(v),
        _ => Err(bad(format!("missing metadata {key}"))),
    }
}

fn meta_f64(fs: &Factorset, key: &str) -> Result<f64, OceanError> {
    let v = meta(fs, key)?;
    v.trim()
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or_else(|| bad(format!("metadata {key} = {v:?} is not a finite number")))
}

fn secondary_default() -> DataQuality {
    DataQuality {
        tier: Tier::Default,
        source_kind: SourceKind::Secondary,
    }
}

/// TOC provider over a trade-lane factorset (`lanes.csv`, g CO2e per TEU-km, WTW source).
#[derive(Debug, Clone)]
pub struct TradeLaneToc {
    /// "lane/cargo" -> (wtw, ttw, wtt, rescale) g CO2e per TEU-km; ttw + wtt == wtw exactly,
    /// `rescale` = published wtw / (ttw + wtt).
    lanes: BTreeMap<String, (f64, f64, f64, f64)>,
    daf_factor: f64,
    tonnes_per_teu: f64,
    factor_ref: FactorRef,
}

impl TradeLaneToc {
    /// Parses and validates the whole factorset; lookups cannot fail on data afterwards.
    pub fn new(fs: &Factorset, tonnes_per_teu: f64) -> Result<Self, OceanError> {
        if !(tonnes_per_teu.is_finite() && tonnes_per_teu > 0.0) {
            return Err(bad(format!("tonnes per TEU {tonnes_per_teu} must be > 0")));
        }
        for (k, want) in [("unit", "gCO2e/TEU-km"), ("scope", "wtw")] {
            let v = meta(fs, k)?;
            if v != want {
                return Err(bad(format!("metadata {k} must be {want:?}, got {v:?}")));
            }
        }
        let basis = meta(fs, "distance_basis")?;
        if !matches!(basis, "actual" | "sfd") {
            return Err(bad(format!(
                "distance_basis {basis:?} must be actual or sfd"
            )));
        }
        let daf = meta_f64(fs, "daf")?;
        if daf < 1.0 {
            return Err(bad(format!("daf {daf} must be >= 1")));
        }
        let util = meta(fs, "utilisation_basis")?;
        if !matches!(util, "actual" | "70pct") {
            return Err(bad(format!(
                "utilisation_basis {util:?} must be actual or 70pct"
            )));
        }
        meta(fs, "gwp_basis")?;

        const FILE: &str = "lanes.csv";
        let t = fs.table(FILE)?;
        let [id, cargo, wtw, ttw, wtt] = [
            "lane_id",
            "cargo",
            "wtw_g_per_teu_km",
            "ttw_g_per_teu_km",
            "wtt_g_per_teu_km",
        ]
        .map(|c| t.column(c));
        let (id, cargo, wtw, ttw, wtt) = (id?, cargo?, wtw?, ttw?, wtt?);
        let mut lanes = BTreeMap::new();
        for (r, row) in t.rows.iter().enumerate() {
            let key = format!("{}/{}", row[id], row[cargo]);
            if row[id].is_empty() || !matches!(row[cargo].as_str(), "dry" | "reefer") {
                return Err(bad(format!(
                    "lane {key}: lane_id must be set and cargo dry or reefer"
                )));
            }
            let w = parse_f64(t, r, wtw, FILE)?;
            let split = match (row[ttw].is_empty(), row[wtt].is_empty()) {
                (true, true) => {
                    let s = meta_f64(fs, "wtt_share_of_wtw")?;
                    if !(0.0..=1.0).contains(&s) {
                        return Err(bad(format!("wtt_share_of_wtw {s} must be in [0, 1]")));
                    }
                    (w - s * w, s * w, 1.0)
                }
                (false, false) => {
                    let (a, b) = (parse_f64(t, r, ttw, FILE)?, parse_f64(t, r, wtt, FILE)?);
                    if (a + b - w).abs() > 0.11 {
                        return Err(bad(format!(
                            "lane {key}: ttw {a} + wtt {b} does not match wtw {w}"
                        )));
                    }
                    if a + b == 0.0 {
                        if w != 0.0 {
                            return Err(bad(format!("lane {key}: ttw + wtt is 0 but wtw is {w}")));
                        }
                        (a, b, 1.0)
                    } else {
                        // The published WTW is authoritative: rescale the rounded split to it.
                        let scale = w / (a + b);
                        let a2 = a * scale;
                        (a2, w - a2, scale)
                    }
                }
                _ => {
                    return Err(bad(format!(
                        "lane {key}: ttw and wtt must both be set or empty"
                    )));
                }
            };
            if w < 0.0 || split.0 < 0.0 || split.1 < 0.0 {
                return Err(bad(format!("lane {key}: negative factor")));
            }
            if lanes
                .insert(key.clone(), (w, split.0, split.1, split.2))
                .is_some()
            {
                return Err(bad(format!("duplicate lane {key}")));
            }
        }
        Ok(Self {
            lanes,
            // The source already contains the DAF when its basis is SFD.
            daf_factor: if basis == "actual" { daf } else { 1.0 },
            tonnes_per_teu,
            factor_ref: fs.factor_ref(),
        })
    }
}

impl TocProvider for TradeLaneToc {
    fn intensity(&self, k: &TocKey, _c: &Ctx) -> Result<Traced<EmissionIntensity>, CoreError> {
        let &(wtw, ttw, wtt, rescale) = self
            .lanes
            .get(&k.id)
            .ok_or_else(|| CoreError::UnknownToc(k.clone()))?;
        let per_t = |x: f64| GasVector {
            co2e: x * self.daf_factor / self.tonnes_per_teu,
            ..GasVector::default()
        };
        let i = EmissionIntensity {
            ttw: per_t(ttw),
            wtt: per_t(wtt),
        };
        let lane = Traced::leaf(wtw, format!("lane factor {} (WTW g CO2e/TEU-km)", k.id))
            .with_factor(self.factor_ref.clone())
            .with_quality(secondary_default());
        let daf = Traced::leaf(self.daf_factor, "distance adjustment factor");
        let tpt_label = if self.tonnes_per_teu == DEFAULT_TONNES_PER_TEU {
            "tonnes per TEU (GLEC default)"
        } else {
            "tonnes per TEU"
        };
        let tpt = Traced::leaf(self.tonnes_per_teu, tpt_label).with_quality(secondary_default());
        let resc = Traced::leaf(rescale, "published split rescaled to WTW (rounding)");
        Ok(Traced::derived(
            i,
            "TOC intensity per t-km",
            &[&lane.node, &resc.node, &daf.node, &tpt.node],
        ))
    }
}

/// Method profile: trade-lane TOC, no HOC, SFD distance, mass share, AR6, WTW.
pub struct TradeLaneProfile {
    toc: TradeLaneToc,
    hoc: StubHocTable,
    distance: SfdDistance,
    allocation: MassShare,
    gwp: Gwp100,
    id: String,
}

impl TradeLaneProfile {
    /// Builds the profile with [`DEFAULT_TONNES_PER_TEU`].
    pub fn new(
        lanes: &Factorset,
        network: &Factorset,
        policy: PassagePolicy,
    ) -> Result<Self, OceanError> {
        Self::with_tonnes_per_teu(lanes, network, policy, DEFAULT_TONNES_PER_TEU)
    }

    /// Builds the profile with an explicit mass per TEU (tonnes).
    pub fn with_tonnes_per_teu(
        lanes: &Factorset,
        network: &Factorset,
        policy: PassagePolicy,
        tonnes_per_teu: f64,
    ) -> Result<Self, OceanError> {
        Ok(Self {
            toc: TradeLaneToc::new(lanes, tonnes_per_teu)?,
            // Lane sources publish no hub factors.
            hoc: StubHocTable(BTreeMap::new()),
            distance: SfdDistance {
                graph: SeaRouteGraph::from_factorset(network)?,
                policy,
            },
            allocation: MassShare,
            gwp: Gwp100::Ar6,
            id: lanes.manifest.id.clone(),
        })
    }
}

impl MethodProfile for TradeLaneProfile {
    fn toc_provider(&self) -> &dyn TocProvider {
        &self.toc
    }
    fn hoc_provider(&self) -> &dyn HocProvider {
        &self.hoc
    }
    fn distance_model(&self) -> &dyn DistanceModel {
        &self.distance
    }
    fn allocation(&self) -> &dyn AllocationRule {
        &self.allocation
    }
    fn gwp(&self) -> &dyn GwpSet {
        &self.gwp
    }
    fn scope(&self) -> Scope {
        Scope::Wtw
    }
    fn id(&self) -> MethodId {
        MethodId(self.id.clone())
    }
}
