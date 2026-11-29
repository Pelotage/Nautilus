//! SFD tests on the committed MARNET network. Distance oracles: published nautical-mile
//! figures (Shipping Australia 2024, "Crisis of Two Canals"; Rodrigue, Port Economics,
//! Management and Policy), 1 nm = 1.852 km exactly.

use nautilus_core::{CoreError, DistanceModel, OriginDestination};
use nautilus_factors::Factorset;
use nautilus_model::{Location, Mode};
use nautilus_ocean::route::{OceanRouteError, Passage, PassagePolicy, SeaRouteGraph, SfdDistance};
use std::path::Path;
use std::sync::OnceLock;

const NM: f64 = 1.852;

fn net() -> &'static SeaRouteGraph {
    static G: OnceLock<SeaRouteGraph> = OnceLock::new();
    G.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../factorsets/marnet/searoute-py-2026-11-29");
        SeaRouteGraph::from_factorset(&Factorset::load(&dir).unwrap()).unwrap()
    })
}

fn port(id: &str, lat: f64, lon: f64) -> Location {
    Location {
        id: id.into(),
        lat_deg: lat,
        lon_deg: lon,
    }
}
fn shanghai() -> Location {
    port("shanghai", 31.23, 121.50)
}
fn rotterdam() -> Location {
    port("rotterdam", 51.95, 4.05)
}

/// Returns (nm, path label) and prints them for the report.
fn run(a: &Location, b: &Location, p: &PassagePolicy) -> (f64, String) {
    let t = net().sfd(a, b, p).unwrap();
    let label = t.node.inputs[1].label.clone();
    let nm = t.value.0 / NM;
    println!("{} -> {}: {nm:.1} nm, {label}", a.id, b.id);
    (nm, label)
}

/// Validates: Shanghai-Rotterdam via Suez is within the published 10 525-10 600 nm band (+-3 %)
/// and uses Suez. Oracle: Shipping Australia 2024 (10 525) and Rodrigue (10 600).
#[test]
fn shanghai_rotterdam_via_suez() {
    let (nm, l) = run(&shanghai(), &rotterdam(), &PassagePolicy::default());
    assert!(
        (10525.0 * 0.97..=10600.0 * 1.03).contains(&nm),
        "{nm} nm via {l}"
    );
    assert!(l.contains("suez"), "{l}");
}

/// Cape policy: Suez and Panama closed. Panama must be closed too because the model is
/// distance-only and Panama (about 13 505 nm) is shorter than the Cape; carriers take the Cape
/// for Panama's size and slot limits, not distance.
fn cape_policy() -> PassagePolicy {
    PassagePolicy::default()
        .closing(Passage::Suez)
        .closing(Passage::Panama)
}

/// Validates: with Suez and Panama closed the route goes round Africa, 13 800-13 843 nm (+-3 %).
/// Oracle: Shipping Australia 2024 and Rodrigue (13 800 / 13 843 nm).
#[test]
fn shanghai_rotterdam_via_cape() {
    let (nm, l) = run(&shanghai(), &rotterdam(), &cape_policy());
    assert!(
        (13800.0 * 0.97..=13843.0 * 1.03).contains(&nm),
        "{nm} nm via {l}"
    );
    assert!(l.contains("south_africa"), "{l}");
}

/// Validates: Cape/Suez ratio is 1.31 +- 0.05 (Suez+Panama closed vs default).
/// Oracle: 13 800 / 10 550 from the same sources.
#[test]
fn cape_over_suez_ratio() {
    let suez = run(&shanghai(), &rotterdam(), &PassagePolicy::default()).0;
    let cape = run(&shanghai(), &rotterdam(), &cape_policy()).0;
    let r = cape / suez;
    println!("ratio {r:.4}");
    assert!((r - 1.31).abs() <= 0.05, "{r}");
}

/// Validates: closing only Suez routes via Panama, which is shorter than the Cape. Oracle: the
/// finding of this run (13 505 nm via Panama vs Cape route); documents the distance-only model.
#[test]
fn suez_closed_alone_routes_via_panama() {
    let (nm, l) = run(
        &shanghai(),
        &rotterdam(),
        &PassagePolicy::default().closing(Passage::Suez),
    );
    let (cape, _) = run(&shanghai(), &rotterdam(), &cape_policy());
    assert!(l.contains("panama") && nm < cape, "{nm} {cape} {l}");
}

/// Validates: Yokohama-Los Angeles crosses the antimeridian the short way. Oracle: a route
/// wrapping the other way would exceed 2x the great circle; bound is 1.15x.
#[test]
fn pacific_crosses_antimeridian() {
    let (y, la) = (port("yokohama", 35.44, 139.64), port("la", 33.74, -118.26));
    let (nm, _) = run(&y, &la, &PassagePolicy::default());
    let gc = nautilus_geo::great_circle(&y, &la).0;
    assert!(nm * NM < 1.15 * gc, "{} vs gc {gc}", nm * NM);
}

/// Validates: Panama shortens Shanghai-New York. Oracle: closed > open, open label has "panama".
#[test]
fn panama_shortens_asia_us_east() {
    let ny = port("new_york", 40.67, -74.04);
    let (open, l) = run(&shanghai(), &ny, &PassagePolicy::default());
    let (closed, _) = run(
        &shanghai(),
        &ny,
        &PassagePolicy::default().closing(Passage::Panama),
    );
    assert!(closed > open && l.contains("panama"), "{closed} {open} {l}");
}

/// Validates: the Black Sea is reachable only via the Bosporus (Don-Volga closed by default), so
/// closing it gives NoRoute, while the default policy routes via "bosporus". Oracle: geography.
#[test]
fn no_route_errors() {
    let (c, p) = (
        port("constanta", 44.17, 28.65),
        port("piraeus", 37.94, 23.64),
    );
    let (_, l) = run(&c, &p, &PassagePolicy::default());
    assert!(l.contains("bosporus"), "{l}");
    let r = net().sfd(&c, &p, &PassagePolicy::default().closing(Passage::Bosporus));
    assert!(matches!(r, Err(OceanRouteError::NoRoute { .. })), "{r:?}");
}

/// Validates: an inland city beyond the 100 km snap cap errors. Oracle: Denver is >1000 km
/// from any coast.
#[test]
fn far_port_errors() {
    let r = net().sfd(
        &port("denver", 39.74, -104.99),
        &rotterdam(),
        &PassagePolicy::default(),
    );
    assert!(
        matches!(r, Err(OceanRouteError::SnapTooFar { ref location_id, .. }) if location_id == "denver")
    );
}

/// Validates: identical inputs give byte-identical trace JSON. Oracle: self-comparison.
#[test]
fn sfd_is_deterministic() {
    let p = PassagePolicy::default();
    let a = serde_json::to_string(&net().sfd(&shanghai(), &rotterdam(), &p).unwrap()).unwrap();
    let b = serde_json::to_string(&net().sfd(&shanghai(), &rotterdam(), &p).unwrap()).unwrap();
    assert_eq!(a, b);
}

/// Validates: SFD is symmetric (undirected graph, symmetric snaps). Oracle: relative diff < 1e-9.
#[test]
fn symmetric_within_snap() {
    let p = PassagePolicy::default();
    let a = net().sfd(&shanghai(), &rotterdam(), &p).unwrap().value.0;
    let b = net().sfd(&rotterdam(), &shanghai(), &p).unwrap().value.0;
    assert!((a - b).abs() / a < 1e-9, "{a} {b}");
}

/// Validates: the DistanceModel adapter maps route errors to CoreError::Distance naming the
/// location. Oracle: Denver is unsnappable (see far_port_errors).
#[test]
fn distance_model_maps_errors() {
    let m = SfdDistance {
        graph: net().clone(),
        policy: PassagePolicy::default(),
    };
    let od = OriginDestination {
        origin: port("denver", 39.74, -104.99),
        destination: rotterdam(),
    };
    match m.distance(&od, Mode::Ocean) {
        Err(CoreError::Distance(s)) => assert!(s.contains("denver"), "{s}"),
        r => panic!("{r:?}"),
    }
}
