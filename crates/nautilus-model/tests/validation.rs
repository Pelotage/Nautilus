//! Validation tests. Oracle for all: the rules stated in the task spec (hand-built inputs).

use nautilus_model::*;
use nautilus_units::{Kilometres, Tonnes};

fn loc(id: &str) -> Location {
    Location {
        id: id.into(),
        lat_deg: 10.0,
        lon_deg: 20.0,
    }
}

fn leg(id: &str, from: &str, to: &str) -> ChainElement {
    ChainElement::Leg(Leg {
        id: id.into(),
        mode: Mode::Road,
        origin: loc(from),
        destination: loc(to),
        distance: Some(Kilometres(100.0)),
        toc: TocKey {
            mode: Mode::Road,
            id: "toc".into(),
        },
        source: LegSource::Supplied {
            quality: DataQuality {
                tier: Tier::Primary,
                source_kind: SourceKind::Primary,
            },
        },
    })
}

fn hub(id: &str, at: &str) -> ChainElement {
    ChainElement::Hub(HubStay {
        id: id.into(),
        hub: Hub {
            id: "h".into(),
            kind: HubKind::Warehouse,
            location: loc(at),
        },
        hoc: HocKey { id: "hoc".into() },
    })
}

fn chain(elements: Vec<ChainElement>) -> TransportChain {
    TransportChain {
        consignment: Consignment {
            id: "c".into(),
            mass: Tonnes(1.0),
        },
        elements,
    }
}

fn shipment() -> Shipment {
    Shipment {
        id: "s".into(),
        chain: chain(vec![
            leg("leg1", "A", "B"),
            hub("hub1", "B"),
            leg("leg2", "B", "C"),
        ]),
    }
}

/// Validates: leg A->B, hub at B, leg B->C is accepted. Oracle: connectivity rule by construction.
#[test]
fn valid_two_leg_chain_with_hub() {
    assert_eq!(shipment().validate(), Ok(()));
}

/// Validates: a gap between legs is reported with both element ids. Oracle: spec'd error value.
#[test]
fn rejects_disconnected_chain() {
    let c = chain(vec![leg("leg1", "A", "B"), leg("leg2", "C", "D")]);
    assert_eq!(
        c.validate(),
        Err(ModelError::Disconnected {
            after: "leg1".into(),
            before: "leg2".into()
        })
    );
}

/// Validates: NaN, inf, zero and negative masses are rejected with the mass field named.
/// Oracle: mass must be finite and > 0.
#[test]
fn rejects_non_finite_mass() {
    for m in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        let c = Consignment {
            id: "c".into(),
            mass: Tonnes(m),
        };
        match c.validate() {
            Err(ModelError::InvalidNumber { field, .. }) => assert!(field.contains("mass")),
            other => panic!("mass {m}: {other:?}"),
        }
    }
}

/// Validates: latitude just past 90 and NaN are rejected. Oracle: valid range is [-90, 90].
#[test]
fn rejects_bad_latitude() {
    let mut l = loc("A");
    l.lat_deg = 90.0001;
    assert_eq!(l.validate(), Err(ModelError::LatitudeOutOfRange(90.0001)));
    l.lat_deg = f64::NAN;
    assert!(matches!(
        l.validate(),
        Err(ModelError::LatitudeOutOfRange(_))
    ));
}

/// Validates: a negative leg distance is rejected. Oracle: distance must be >= 0.
#[test]
fn rejects_negative_distance() {
    let ChainElement::Leg(mut l) = leg("l", "A", "B") else {
        unreachable!()
    };
    l.distance = Some(Kilometres(-1.0));
    assert!(matches!(
        l.validate(),
        Err(ModelError::InvalidNumber { .. })
    ));
}

/// Validates: repeated element ids in a chain are rejected. Oracle: ids unique per chain.
#[test]
fn rejects_duplicate_ids() {
    let c = chain(vec![leg("x", "A", "B"), leg("x", "B", "C")]);
    assert_eq!(c.validate(), Err(ModelError::DuplicateId("x".into())));
}

/// Validates: a chain with no elements is rejected. Oracle: chain must be non-empty.
#[test]
fn rejects_empty_chain() {
    assert_eq!(chain(vec![]).validate(), Err(ModelError::EmptyChain));
}

/// Validates: an empty TOC id is rejected. Oracle: TocKey ids must be non-empty.
#[test]
fn rejects_empty_toc_id() {
    let ChainElement::Leg(mut l) = leg("l", "A", "B") else {
        unreachable!()
    };
    l.toc.id.clear();
    assert!(matches!(l.validate(), Err(ModelError::EmptyId(_))));
}

/// Validates: serde JSON round trip preserves a shipment. Oracle: equality with the original.
#[test]
fn json_round_trip() {
    let s = shipment();
    let back: Shipment = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(s, back);
}
