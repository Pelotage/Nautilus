//! Golden and round-trip tests for provenance JSON.

use nautilus_model::{DataQuality, SourceKind, Tier};
use nautilus_trace::{FactorRef, MethodId, Provenance, Traced, to_json};
use nautilus_units::{GramsCO2e, GramsCO2ePerTonneKm, Kilometres, Tonnes};

const GOLDEN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/golden/trace_example.json"
);

fn build() -> Traced<GramsCO2e> {
    let q = |tier, source_kind| DataQuality { tier, source_kind };
    let distance = Traced::leaf(Kilometres(1000.0), "distance")
        .with_quality(q(Tier::Primary, SourceKind::Primary));
    let mass =
        Traced::leaf(Tonnes(10.0), "mass").with_quality(q(Tier::Primary, SourceKind::Primary));
    let activity = Traced::derived(
        mass.value * distance.value,
        "activity",
        &[&mass.node, &distance.node],
    );
    let intensity = Traced::leaf(GramsCO2ePerTonneKm(5.0), "intensity")
        .with_factor(FactorRef {
            source: "stub".into(),
            digest: "sha256:00".into(),
        })
        .with_quality(q(Tier::Default, SourceKind::Secondary));
    Traced::derived(
        activity.value * intensity.value,
        "emissions",
        &[&activity.node, &intensity.node],
    )
    .with_method(MethodId("test-method".into()))
}

/// Input order given to `derived` is the order kept in `node.inputs`.
/// Oracle: the labels passed in, by construction.
#[test]
fn derived_keeps_input_order() {
    let a = Traced::leaf(1.0, "a");
    let b = Traced::leaf(2.0, "b");
    let labels = |t: &Traced<f64>| {
        t.node
            .inputs
            .iter()
            .map(|p| p.label.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels(&Traced::derived(0.0, "x", &[&a.node, &b.node])),
        ["a", "b"]
    );
    assert_eq!(
        labels(&Traced::derived(0.0, "x", &[&b.node, &a.node])),
        ["b", "a"]
    );
}

/// The emissions value is exactly 10 t * 1000 km * 5 g/tkm = 50 000 g (hand arithmetic), and
/// the provenance JSON equals the frozen golden file line by line and is deterministic across
/// two builds. Regenerate after an intended change with `UPDATE_GOLDEN=1`.
#[test]
fn trace_matches_golden() {
    let e = build();
    assert_eq!(e.value, GramsCO2e(50_000.0));
    let out = to_json(&e.node);
    assert_eq!(
        out,
        to_json(&build().node),
        "serialization not deterministic"
    );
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

/// JSON -> Provenance reproduces the original tree. Oracle: equality with the source value.
#[test]
fn provenance_round_trips() {
    let node = build().node;
    let back: Provenance = serde_json::from_str(&to_json(&node)).unwrap();
    assert_eq!(back, node);
}

/// A leaf node records its value as a JSON number. Oracle: the literal 1000.0 given.
#[test]
fn node_records_value() {
    assert_eq!(
        Traced::leaf(Kilometres(1000.0), "d").node.value,
        serde_json::json!(1000.0)
    );
}
