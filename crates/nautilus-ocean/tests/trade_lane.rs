//! Trade-lane TOC, profile and pipeline tests. Factorsets are written at test time under the
//! target tmp dir; oracles are hand arithmetic on the synthetic rows (not real lane values).

use nautilus_core::{CoreError, Ctx, ElementResult, ModePipeline, TocProvider};
use nautilus_factors::{Factorset, sha256_hex};
use nautilus_model::{
    Consignment, DataQuality, Leg, LegSource, Location, Mode, SourceKind, Tier, TocKey,
};
use nautilus_ocean::route::PassagePolicy;
use nautilus_ocean::{OceanError, OceanPipeline, TradeLaneProfile, TradeLaneToc};
use nautilus_trace::Provenance;
use nautilus_units::{Kilometres, Tonnes};
use std::path::{Path, PathBuf};

const HEADER: &str = "lane_id,lane_name,cargo,wtw_g_per_teu_km,ttw_g_per_teu_km,wtt_g_per_teu_km\n";
const DEMO: &str = "demo,Demo,dry,60,51,9\n";

fn write_lanes(dir_name: &str, metadata_toml: &str, csv: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(dir_name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lanes.csv"), csv).unwrap();
    let manifest = format!(
        "id = \"lanes-{dir_name}\"\npublisher = \"test\"\nvintage = 2024\nlicense = \"test\"\n\
         redistributable = \"yes\"\nsource_url = \"https://example.invalid\"\nnotes = \"synthetic\"\n\
         [metadata]\n{metadata_toml}\n[files]\n\"lanes.csv\" = \"{}\"\n",
        sha256_hex(csv.as_bytes())
    );
    std::fs::write(dir.join("manifest.toml"), manifest).unwrap();
    dir
}

fn base(basis: &str) -> String {
    format!(
        "unit = \"gCO2e/TEU-km\"\nscope = \"wtw\"\ndistance_basis = \"{basis}\"\ndaf = \"1.15\"\n\
         utilisation_basis = \"70pct\"\ngwp_basis = \"AR6\"\n"
    )
}

fn load(name: &str, meta: &str, rows: &str) -> Factorset {
    Factorset::load(&write_lanes(name, meta, &format!("{HEADER}{rows}"))).unwrap()
}

fn network() -> Factorset {
    Factorset::load(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../factorsets/marnet/searoute-py-2026-11-29"),
    )
    .unwrap()
}

fn key(id: &str) -> TocKey {
    TocKey {
        mode: Mode::Ocean,
        id: id.into(),
    }
}

fn leg(distance: Option<f64>, toc: &str, mode: Mode) -> Leg {
    Leg {
        id: "l1".into(),
        mode,
        origin: Location {
            id: "shanghai".into(),
            lat_deg: 31.23,
            lon_deg: 121.50,
        },
        destination: Location {
            id: "rotterdam".into(),
            lat_deg: 51.95,
            lon_deg: 4.05,
        },
        distance: distance.map(Kilometres),
        toc: key(toc),
        source: LegSource::Supplied {
            quality: DataQuality {
                tier: Tier::Primary,
                source_kind: SourceKind::Primary,
            },
        },
    }
}

fn cons(t: f64) -> Consignment {
    Consignment {
        id: "c".into(),
        mass: Tonnes(t),
    }
}

fn run(fs: &Factorset, l: &Leg, t: f64) -> ElementResult {
    let net = network();
    let p = TradeLaneProfile::new(fs, &net, PassagePolicy::default()).unwrap();
    let pipe = OceanPipeline { profiles: vec![&p] };
    pipe.compute_leg(l, &cons(t), &p, &Ctx::default()).unwrap()
}

fn err(name: &str, meta: &str, rows: &str) -> String {
    let fs = load(name, meta, rows);
    match TradeLaneToc::new(&fs, 10.0) {
        Err(OceanError::BadFactorset(m)) => m,
        other => panic!("expected BadFactorset, got {other:?}"),
    }
}

/// Validates the g/TEU-km to g/t-km conversion. Oracle: hand arithmetic, 60 x 1.15 / 10 = 6.9,
/// TTW 51 x 1.15 / 10 = 5.865, WTT 9 x 1.15 / 10 = 1.035.
#[test]
fn lane_intensity_conversion() {
    let toc = TradeLaneToc::new(&load("conv", &base("actual"), DEMO), 10.0).unwrap();
    let i = toc
        .intensity(&key("demo/dry"), &Ctx::default())
        .unwrap()
        .value;
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 1e-12 * b, "{a} vs {b}");
    close(i.ttw.co2e + i.wtt.co2e, 6.9);
    close(i.ttw.co2e, 5.865);
    close(i.wtt.co2e, 1.035);
}

/// Validates the DAF is applied once, and only for an actual-distance basis. Oracle: hand
/// arithmetic 20 t x 1000 km x 60 / 10 = 120 000 g (sfd); x 1.15 = 138 000 g (actual).
#[test]
fn daf_applied_once() {
    let l = leg(Some(1000.0), "demo/dry", Mode::Ocean);
    for (basis, want) in [("sfd", 120_000.0), ("actual", 138_000.0)] {
        let r = run(&load(&format!("daf-{basis}"), &base(basis), DEMO), &l, 20.0);
        assert!(
            (r.wtw.value.0 - want).abs() <= 1e-12 * want,
            "{basis}: {}",
            r.wtw.value.0
        );
    }
}

/// Validates the WTW-only split. Oracle: wtt = 0.15 x 120 = 18, ttw = 102 per TEU-km (hand
/// arithmetic), scaled by daf 1.15 / 10 t per TEU; ttw + wtt equals wtw.
#[test]
fn wtw_split_when_only_wtw() {
    let meta = format!("{}wtt_share_of_wtw = \"0.15\"\n", base("actual"));
    let fs = load("split", &meta, "demo,Demo,reefer,120,,\n");
    let toc = TradeLaneToc::new(&fs, 10.0).unwrap();
    let i = toc
        .intensity(&key("demo/reefer"), &Ctx::default())
        .unwrap()
        .value;
    let f = 1.15 / 10.0;
    assert!((i.wtt.co2e - 18.0 * f).abs() < 1e-12);
    assert!((i.ttw.co2e - 102.0 * f).abs() < 1e-12);
    let r = run(&fs, &leg(Some(1000.0), "demo/reefer", Mode::Ocean), 20.0);
    assert!((r.ttw.value.0 + r.wtt.value.0 - r.wtw.value.0).abs() < 1e-9);
    assert!((r.wtt.value.0 - 0.15 * r.wtw.value.0).abs() < 1e-9);
}

/// Validates the rounded published split is rescaled to the published WTW. Oracle: hand
/// arithmetic, 37.5 + 6.7 = 44.2 != 44.1, so ttw' + wtt' must equal 44.1 exactly (per TEU-km)
/// with the ttw/wtt ratio preserved at 37.5/6.7. sfd basis, 10 t per TEU: x 1/10.
#[test]
fn split_is_rescaled_to_published_wtw() {
    let fs = load("rescale", &base("sfd"), "demo,Demo,dry,44.1,37.5,6.7\n");
    let toc = TradeLaneToc::new(&fs, 10.0).unwrap();
    let i = toc
        .intensity(&key("demo/dry"), &Ctx::default())
        .unwrap()
        .value;
    assert_eq!((i.ttw.co2e + i.wtt.co2e) * 10.0, 44.1);
    assert!((i.ttw.co2e / i.wtt.co2e - 37.5 / 6.7).abs() <= 1e-12);
}

/// Validates construction-time rejection. Oracle: each case is built to break exactly one rule
/// (51 + 9 != 61; daf line removed; unit "g/t-km"; repeated lane/cargo; cargo "tanker").
#[test]
fn rejects_inconsistent_split() {
    assert!(err("bad-split", &base("sfd"), "demo,Demo,dry,61,51,9\n").contains("demo/dry"));
}

/// See `rejects_inconsistent_split`: the daf metadata line is removed.
#[test]
fn rejects_missing_daf() {
    let meta = base("sfd").replace("daf = \"1.15\"\n", "");
    assert!(err("no-daf", &meta, DEMO).contains("daf"));
}

/// See `rejects_inconsistent_split`: the unit is wrong.
#[test]
fn rejects_wrong_unit() {
    let meta = base("sfd").replace("gCO2e/TEU-km", "g/t-km");
    assert!(err("bad-unit", &meta, DEMO).contains("unit"));
}

/// See `rejects_inconsistent_split`: the same lane/cargo twice.
#[test]
fn rejects_duplicate_lane() {
    assert!(err("dup", &base("sfd"), &format!("{DEMO}{DEMO}")).contains("duplicate"));
}

/// See `rejects_inconsistent_split`: cargo is not dry or reefer.
#[test]
fn rejects_bad_cargo() {
    assert!(err("cargo", &base("sfd"), "demo,Demo,tanker,60,51,9\n").contains("cargo"));
}

/// See `rejects_inconsistent_split`: a negative TTW (-1 + 61 = 60 so the split is consistent)
/// must still be rejected, naming the lane.
#[test]
fn rejects_negative_factor() {
    assert!(err("neg", &base("sfd"), "demo,Demo,dry,60,-1,61\n").contains("demo/dry"));
}

/// Validates an unknown key maps to UnknownToc. Oracle: "nope/dry" is not in the file.
#[test]
fn unknown_lane_errors() {
    let toc = TradeLaneToc::new(&load("unk", &base("sfd"), DEMO), 10.0).unwrap();
    assert!(matches!(
        toc.intensity(&key("nope/dry"), &Ctx::default()),
        Err(CoreError::UnknownToc(_))
    ));
}

fn digests(p: &Provenance, out: &mut Vec<String>) {
    out.extend(p.factor.iter().map(|f| f.digest.clone()));
    p.inputs.iter().for_each(|i| digests(i, out));
}

/// Validates the result trace names both source digests. Oracle: the loaded factorsets'
/// `digest` fields (lanes via the lane leaf, network via the SFD node).
#[test]
fn result_names_factorset_digest() {
    let fs = load("digest", &base("sfd"), DEMO);
    let r = run(&fs, &leg(None, "demo/dry", Mode::Ocean), 20.0);
    let mut d = Vec::new();
    digests(&r.ttw.node, &mut d);
    assert!(d.contains(&fs.digest));
    assert!(d.contains(&network().digest));
}

/// Validates pipeline routing. Oracle: Ocean leg supported, Road leg not; mode is Ocean.
#[test]
fn pipeline_supports_only_ocean() {
    let pipe = OceanPipeline { profiles: vec![] };
    assert_eq!(pipe.mode(), Mode::Ocean);
    assert!(pipe.supports(&leg(None, "x", Mode::Ocean)));
    assert!(!pipe.supports(&leg(None, "x", Mode::Road)));
}

/// Validates the full Shanghai to Rotterdam ocean leg against a frozen JSON golden (regenerate
/// with UPDATE_GOLDEN=1) and determinism (two runs identical). Oracle for the value: 20 t x SFD
/// km (from the trace) x 6.0 g/t-km, checked to 1e-9 relative.
#[test]
fn ocean_leg_golden() {
    let fs = load("golden", &base("sfd"), DEMO);
    let l = leg(None, "demo/dry", Mode::Ocean);
    let r = run(&fs, &l, 20.0);
    let out = serde_json::to_string_pretty(&r).unwrap();
    assert_eq!(
        out,
        serde_json::to_string_pretty(&run(&fs, &l, 20.0)).unwrap()
    );
    // ttw -> inputs[0] = activity -> inputs[1] = distance node (SFD).
    let km = r.ttw.node.inputs[0].inputs[1].value.as_f64().unwrap();
    let want = 20.0 * km * 6.0;
    assert!(
        (r.wtw.value.0 - want).abs() <= 1e-9 * want,
        "{} vs {want}",
        r.wtw.value.0
    );
    println!("WTW {} g, SFD {km} km", r.wtw.value.0);
    let golden = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/ocean_leg.json");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(golden, &out).unwrap();
        return;
    }
    let g = std::fs::read_to_string(golden).expect("golden missing: run with UPDATE_GOLDEN=1");
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        g.lines().collect::<Vec<_>>()
    );
}
