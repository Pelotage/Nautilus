//! Seeded property tests (500 cases each, fixed seed).

mod common;
use common::*;
use nautilus_core::{
    AllocationRule, Ctx, EmissionIntensity, MassShare, VehicleActivity, compute_chain, compute_leg,
};
use nautilus_model::{ChainElement, Consignment, TransportChain};
use nautilus_units::{GramsCO2e, Tonnes};

const CASES: usize = 500;

fn cons(t: f64) -> Consignment {
    Consignment {
        id: "c".into(),
        mass: Tonnes(t),
    }
}

fn rand_ei(rng: &mut Rng) -> EmissionIntensity {
    EmissionIntensity {
        ttw: gas(
            rng.uniform(0.0, 100.0),
            rng.uniform(0.0, 1.0),
            rng.uniform(0.0, 1.0),
            rng.uniform(0.0, 50.0),
        ),
        wtt: gas(rng.uniform(0.0, 20.0), 0.0, 0.0, rng.uniform(0.0, 20.0)),
    }
}

/// Random connected chain of 1-6 legs/hub stays over locations L0, L1, ...
fn rand_chain(rng: &mut Rng) -> TransportChain {
    let n = 1 + rng.index(6);
    let (mut cur, mut elements) = (0usize, Vec::new());
    let at = |k: usize| loc(&format!("L{k}"), 0.0, k as f64);
    for i in 0..n {
        if rng.index(2) == 0 {
            elements.push(ChainElement::Hub(hub(&format!("e{i}"), at(cur), "h")));
        } else {
            let km = Some(rng.uniform(1.0, 5000.0));
            elements.push(ChainElement::Leg(leg(
                &format!("e{i}"),
                at(cur),
                at(cur + 1),
                km,
                "t",
            )));
            cur += 1;
        }
    }
    TransportChain {
        consignment: cons(rng.uniform(0.1, 100.0)),
        elements,
    }
}

fn rand_profile(rng: &mut Rng) -> nautilus_core::StubProfile {
    profile(&[("t", rand_ei(rng))], &[("h", rand_ei(rng))])
}

/// Validates wtw == ttw + wtt per element and in total. Oracle: the identity itself, exact
/// f64 equality (the engine adds the same two values).
#[test]
fn scope_additivity() {
    let mut rng = Rng(0xC0FFEE);
    for _ in 0..CASES {
        let (chain, p) = (rand_chain(&mut rng), rand_profile(&mut rng));
        let r = compute_chain(&chain, &p, &Ctx::default()).unwrap();
        for e in &r.elements {
            assert_eq!(e.wtw.value, e.ttw.value + e.wtt.value);
        }
        assert_eq!(r.co2e_wtw.value, r.co2e_ttw.value + r.co2e_wtt.value);
    }
}

/// Validates totals are the left-to-right sum of element values. Oracle: an independent
/// sequential f64 fold in the test; exact equality.
#[test]
fn total_is_sum_of_elements() {
    let mut rng = Rng(0xBEEF);
    for _ in 0..CASES {
        let (chain, p) = (rand_chain(&mut rng), rand_profile(&mut rng));
        let r = compute_chain(&chain, &p, &Ctx::default()).unwrap();
        let (mut t, mut w) = (0.0, 0.0);
        for e in &r.elements {
            t += e.ttw.value.0;
            w += e.wtt.value.0;
        }
        assert_eq!(r.co2e_ttw.value, GramsCO2e(t));
        assert_eq!(r.co2e_wtt.value, GramsCO2e(w));
    }
}

/// Validates mass shares of a split payload sum to 1. Oracle: the mathematical identity
/// sum(m_i)/payload = 1, within 1e-12.
#[test]
fn allocation_shares_sum_to_one() {
    let mut rng = Rng(0xA110C);
    for _ in 0..CASES {
        let payload = rng.uniform(10.0, 1000.0);
        let w: Vec<f64> = (0..1 + rng.index(20))
            .map(|_| rng.uniform(0.01, 1.0))
            .collect();
        let s: f64 = w.iter().sum();
        let v = VehicleActivity {
            payload: Tonnes(payload),
        };
        // min: a single consignment can round to payload*(1+eps), which MassShare rejects.
        let total: f64 = w
            .iter()
            .map(|x| {
                MassShare
                    .share(&cons((payload * x / s).min(payload)), &v)
                    .unwrap()
                    .value
                    .0
            })
            .sum();
        assert!((total - 1.0).abs() < 1e-12, "sum {total}");
    }
}

/// Random single-leg setup: intensity is positive in half the cases and all-zero in the rest.
fn mono_case(rng: &mut Rng) -> (nautilus_core::StubProfile, bool) {
    let positive = rng.index(2) == 0;
    let ei = if positive {
        EmissionIntensity {
            ttw: gas(rng.uniform(0.1, 50.0), 0.0, 0.0, 0.0),
            wtt: gas(0.0, 0.0, 0.0, rng.uniform(0.0, 5.0)),
        }
    } else {
        EmissionIntensity::default()
    };
    (profile(&[("t", ei)], &[]), positive)
}

fn check_mono(base: f64, scaled: f64, positive: bool) {
    if positive {
        assert!(scaled > base, "{scaled} <= {base}");
    } else {
        assert_eq!(scaled, base);
    }
}

/// Validates emissions grow strictly with distance when intensity > 0 and stay equal when it
/// is 0. Oracle: emissions are linear in distance; scale k in (1, 10].
#[test]
fn monotone_in_distance() {
    let mut rng = Rng(0xD157);
    for _ in 0..CASES {
        let (p, pos) = mono_case(&mut rng);
        let (km, k, m) = (
            rng.uniform(1.0, 5000.0),
            rng.uniform(1.0 + 1e-3, 10.0),
            rng.uniform(0.1, 100.0),
        );
        let run = |d: f64| {
            compute_leg(
                &leg("l", lhr(), jfk(), Some(d), "t"),
                &cons(m),
                &p,
                &Ctx::default(),
            )
            .unwrap()
            .wtw
            .value
            .0
        };
        check_mono(run(km), run(km * k), pos);
    }
}

/// Validates emissions grow strictly with mass when intensity > 0 and stay equal when it is
/// 0. Oracle: emissions are linear in mass; scale k in (1, 10].
#[test]
fn monotone_in_mass() {
    let mut rng = Rng(0x4455);
    for _ in 0..CASES {
        let (p, pos) = mono_case(&mut rng);
        let (km, k, m) = (
            rng.uniform(1.0, 5000.0),
            rng.uniform(1.0 + 1e-3, 10.0),
            rng.uniform(0.1, 100.0),
        );
        let run = |m: f64| {
            compute_leg(
                &leg("l", lhr(), jfk(), Some(km), "t"),
                &cons(m),
                &p,
                &Ctx::default(),
            )
            .unwrap()
            .wtw
            .value
            .0
        };
        check_mono(run(m), run(m * k), pos);
    }
}
