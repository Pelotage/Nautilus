//! Engine tests: hand-computed values, error paths, golden JSON.

mod common;
use common::*;
use nautilus_core::{
    ChainResult, CoreError, Ctx, EmissionIntensity, compute_chain, compute_hub, compute_leg,
};
use nautilus_model::{ChainElement, Consignment, TransportChain};
use nautilus_units::{GramsCO2e, Tonnes};

const GOLDEN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/golden/chain_result.json"
);

fn cons(t: f64) -> Consignment {
    Consignment {
        id: "c".into(),
        mass: Tonnes(t),
    }
}

fn ei(ttw: nautilus_core::GasVector, wtt: nautilus_core::GasVector) -> EmissionIntensity {
    EmissionIntensity { ttw, wtt }
}

/// Validates leg arithmetic. Oracle: hand arithmetic, 10 t x 1000 km x 10 g/t.km = 100 000 g;
/// wtt 10 x 1000 x 2 = 20 000 g; sum 120 000 g; exact equality.
#[test]
fn hand_computed_leg() {
    let p = profile(
        &[("t", ei(gas(10.0, 0.0, 0.0, 0.0), gas(0.0, 0.0, 0.0, 2.0)))],
        &[],
    );
    let r = compute_leg(
        &leg("l", lhr(), jfk(), Some(1000.0), "t"),
        &cons(10.0),
        &p,
        &Ctx::default(),
    )
    .unwrap();
    assert_eq!(r.ttw.value, GramsCO2e(100_000.0));
    assert_eq!(r.wtt.value, GramsCO2e(20_000.0));
    assert_eq!(r.wtw.value, GramsCO2e(120_000.0));
}

/// Validates hubs use mass only. Oracle: hand arithmetic, 10 t x 500 g/t = 5 000 g; wtt 0.
#[test]
fn hub_uses_mass_only() {
    let p = profile(
        &[],
        &[("h", ei(gas(500.0, 0.0, 0.0, 0.0), gas(0.0, 0.0, 0.0, 0.0)))],
    );
    let r = compute_hub(&hub("h1", jfk(), "h"), &cons(10.0), &p, &Ctx::default()).unwrap();
    assert_eq!(r.ttw.value, GramsCO2e(5_000.0));
    assert_eq!(r.wtt.value, GramsCO2e(0.0));
    assert_eq!(r.mode, None);
}

/// Validates the GWP is applied. Oracle: IPCC AR6 WG1 Table 7.15 fossil CH4 GWP100 = 29.8;
/// 1 t x 1 km x 1 g CH4 = 29.8 g CO2e.
#[test]
fn gwp_is_applied() {
    let p = profile(
        &[("t", ei(gas(0.0, 1.0, 0.0, 0.0), gas(0.0, 0.0, 0.0, 0.0)))],
        &[],
    );
    let r = compute_leg(
        &leg("l", lhr(), jfk(), Some(1.0), "t"),
        &cons(1.0),
        &p,
        &Ctx::default(),
    )
    .unwrap();
    assert!((r.ttw.value.0 - 29.8).abs() < 1e-12);
}

/// Validates a supplied distance is used verbatim with the leg's quality, not the model's.
/// Oracle: 2 t x 1234.5 km = 2469.0 t.km by hand; quality equals the quality given to the leg.
#[test]
fn supplied_distance_is_used_verbatim() {
    let p = profile(
        &[("t", ei(gas(1.0, 0.0, 0.0, 0.0), gas(0.0, 0.0, 0.0, 0.0)))],
        &[],
    );
    let l = leg("l", lhr(), jfk(), Some(1234.5), "t");
    let r = compute_leg(&l, &cons(2.0), &p, &Ctx::default()).unwrap();
    let act = find(&r.ttw.node, "transport activity").unwrap();
    assert_eq!(act.value, serde_json::json!(2469.0));
    let d = find(&r.ttw.node, "supplied distance").unwrap();
    assert_eq!(d.value, serde_json::json!(1234.5));
    assert_eq!(d.quality, Some(q_primary()));
}

/// Validates a missing distance falls back to the distance model. Oracle: independent call to
/// `nautilus_geo::great_circle` on the same points; exact equality.
#[test]
fn missing_distance_uses_great_circle() {
    let p = profile(
        &[("t", ei(gas(1.0, 0.0, 0.0, 0.0), gas(0.0, 0.0, 0.0, 0.0)))],
        &[],
    );
    let r = compute_leg(
        &leg("l", lhr(), jfk(), None, "t"),
        &cons(1.0),
        &p,
        &Ctx::default(),
    )
    .unwrap();
    let d = find(&r.ttw.node, "great-circle distance").unwrap();
    let want = nautilus_geo::great_circle(&lhr(), &jfk()).0;
    assert_eq!(d.value, serde_json::json!(want));
}

/// Validates the chain is validated before compute. Oracle: legs LHR->JFK and LHR->JFK are
/// disconnected (JFK != LHR), which the model rejects.
#[test]
fn invalid_chain_is_rejected_before_compute() {
    let p = profile(&[("t", EmissionIntensity::default())], &[]);
    let chain = TransportChain {
        consignment: cons(1.0),
        elements: vec![
            ChainElement::Leg(leg("a", lhr(), jfk(), Some(1.0), "t")),
            ChainElement::Leg(leg("b", lhr(), jfk(), Some(1.0), "t")),
        ],
    };
    assert!(matches!(
        compute_chain(&chain, &p, &Ctx::default()),
        Err(CoreError::Model(_))
    ));
}

/// Validates a NaN intensity errors instead of producing a NaN total. Oracle: NaN is not finite.
#[test]
fn nan_intensity_errors() {
    let p = profile(
        &[(
            "t",
            ei(gas(f64::NAN, 0.0, 0.0, 0.0), gas(0.0, 0.0, 0.0, 0.0)),
        )],
        &[],
    );
    let r = compute_leg(
        &leg("l", lhr(), jfk(), Some(1.0), "t"),
        &cons(1.0),
        &p,
        &Ctx::default(),
    );
    assert!(matches!(r, Err(CoreError::NonFinite(_))));
}

/// Validates an unknown TOC key errors. Oracle: the key is absent from an empty table.
#[test]
fn unknown_toc_errors() {
    let p = profile(&[], &[]);
    let r = compute_leg(
        &leg("l", lhr(), jfk(), Some(1.0), "nope"),
        &cons(1.0),
        &p,
        &Ctx::default(),
    );
    assert!(matches!(r, Err(CoreError::UnknownToc(_))));
}

fn golden_chain() -> ChainResult {
    let p = profile(
        &[(
            "air-longhaul",
            ei(gas(500.0, 0.01, 0.02, 0.0), gas(0.0, 0.0, 0.0, 100.0)),
        )],
        &[(
            "airport-hub",
            ei(gas(0.0, 0.0, 0.0, 1000.0), gas(0.0, 0.0, 0.0, 0.0)),
        )],
    );
    let chain = TransportChain {
        consignment: cons(2.0),
        elements: vec![
            ChainElement::Leg(leg("leg1", lhr(), jfk(), None, "air-longhaul")),
            ChainElement::Hub(hub("stay1", jfk(), "airport-hub")),
        ],
    };
    compute_chain(&chain, &p, &Ctx::default()).unwrap()
}

/// Validates the full result JSON against a frozen golden file, line by line, and that two
/// computations serialize identically (determinism). Oracle: the golden file, reviewed by hand
/// (ttw leg = 2 t x great-circle km x (500 + 0.01x29.8 + 0.02x273) g/t.km). Regenerate with
/// `UPDATE_GOLDEN=1` after an intended change.
#[test]
fn chain_result_matches_golden() {
    let out = serde_json::to_string_pretty(&golden_chain()).unwrap();
    assert_eq!(out, serde_json::to_string_pretty(&golden_chain()).unwrap());
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(GOLDEN, &out).unwrap();
        return;
    }
    let golden =
        std::fs::read_to_string(GOLDEN).expect("golden file missing: run with UPDATE_GOLDEN=1");
    let (a, b): (Vec<&str>, Vec<&str>) = (out.lines().collect(), golden.lines().collect());
    assert_eq!(a.len(), b.len(), "line count changed");
    for (i, (x, y)) in a.iter().zip(&b).enumerate() {
        assert_eq!(x, y, "line {}", i + 1);
    }
}
