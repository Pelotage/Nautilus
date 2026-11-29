//! GLEC Framework v3.1 container trade-lane factorset (Tables 14-15), loaded from the repo.

use nautilus_core::{Ctx, ModePipeline};
use nautilus_factors::Factorset;
use nautilus_model::{
    Consignment, DataQuality, Leg, LegSource, Location, Mode, SourceKind, Tier, TocKey,
};
use nautilus_ocean::route::PassagePolicy;
use nautilus_ocean::{OceanPipeline, TradeLaneProfile};
use nautilus_trace::Provenance;
use nautilus_units::Tonnes;
use std::path::{Path, PathBuf};

const GLEC_V31_DIGEST: &str =
    "sha256:3c667ad24b8c91ad18ed9cbc11e6d79818c6e1642a221a5aef9ee57676138617";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../factorsets")
}

fn glec() -> Factorset {
    Factorset::load_pinned(&root().join("glec/v3.1-container"), GLEC_V31_DIGEST).unwrap()
}

/// Returns (wtw, ttw, wtt, aggregate) strings of lane/cargo, as published.
fn row(fs: &Factorset, lane: &str, cargo: &str) -> [String; 4] {
    let t = fs.table("lanes.csv").unwrap();
    let c = |n: &str| t.column(n).unwrap();
    let r = t
        .rows
        .iter()
        .find(|r| r[c("lane_id")] == lane && r[c("cargo")] == cargo)
        .unwrap_or_else(|| panic!("{lane}/{cargo} missing"));
    [
        r[c("wtw_g_per_teu_km")].clone(),
        r[c("ttw_g_per_teu_km")].clone(),
        r[c("wtt_g_per_teu_km")].clone(),
        r[c("aggregate_g_per_teu_km")].clone(),
    ]
}

/// Validates the transcription against published values. Oracle: GLEC v3.1 Table 14 (72.7 and
/// 44.1 are also quoted in research/reports/Ocean freight emission drivers.md); exact string
/// equality with the table, no arithmetic.
#[test]
fn glec_v31_spot_values() {
    let fs = glec();
    let f = |s: &str| s.parse::<f64>().unwrap();
    let [wtw, ttw, wtt, _] = row(&fs, "industry-average", "dry");
    assert_eq!((f(&wtw), f(&ttw), f(&wtt)), (72.7, 61.7, 11.0));
    assert_eq!(f(&row(&fs, "industry-average", "reefer")[0]), 148.0);
    let [wtw, _, _, agg] = row(&fs, "asia-to-from-north-europe", "dry");
    assert_eq!((f(&wtw), f(&agg)), (44.1, 38.7));
}

/// Validates internal consistency of all rows. Oracle: published values are rounded to 0.1, so
/// |WTT + TTW - WTW| <= 0.1; GLEC applies +15 % DAF to the aggregate average, and the research
/// report notes the published end-user/aggregate ratio is about 1.14 after rounding.
#[test]
fn glec_v31_rows_consistent() {
    let fs = glec();
    let t = fs.table("lanes.csv").unwrap();
    assert_eq!(t.rows.len(), 74);
    let c = |n: &str| t.column(n).unwrap();
    for r in &t.rows {
        let v = |n: &str| r[c(n)].parse::<f64>().unwrap();
        let (w, tt, wt, a) = (
            v("wtw_g_per_teu_km"),
            v("ttw_g_per_teu_km"),
            v("wtt_g_per_teu_km"),
            v("aggregate_g_per_teu_km"),
        );
        assert!((wt + tt - w).abs() <= 0.1 + 1e-9, "{}: split", r[0]);
        assert!(
            (1.12..=1.16).contains(&(w / a)),
            "{}: ratio {}",
            r[0],
            w / a
        );
    }
}

fn find_node<'a>(p: &'a Provenance, label: &str) -> Option<&'a Provenance> {
    if p.label == label {
        return Some(p);
    }
    p.inputs.iter().find_map(|i| find_node(i, label))
}

/// Validates the real factorset builds a profile and that the sfd basis applies no further DAF.
/// Oracle: hand arithmetic, WTW = 10 t x SFD km x 44.1 g/TEU-km / 10 t per TEU (published WTW; the rounded split 37.5 + 6.7 = 44.2 is rescaled to it), with the SFD
/// read from the result's own trace.
#[test]
fn glec_v31_profile_builds() {
    let marnet = Factorset::load(&root().join("marnet/searoute-py-2026-11-29")).unwrap();
    let p = TradeLaneProfile::new(&glec(), &marnet, PassagePolicy::default()).unwrap();
    let leg = Leg {
        id: "l1".into(),
        mode: Mode::Ocean,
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
        distance: None,
        toc: TocKey {
            mode: Mode::Ocean,
            id: "asia-to-from-north-europe/dry".into(),
        },
        source: LegSource::Supplied {
            quality: DataQuality {
                tier: Tier::Primary,
                source_kind: SourceKind::Primary,
            },
        },
    };
    let c = Consignment {
        id: "c".into(),
        mass: Tonnes(10.0),
    };
    let pipe = OceanPipeline { profiles: vec![&p] };
    let r = pipe.compute_leg(&leg, &c, &p, &Ctx::default()).unwrap();
    let sfd = find_node(&r.wtw.node, "sea distance (SFD)")
        .unwrap()
        .value
        .as_f64()
        .unwrap();
    let want = 10.0 * sfd * 44.1 / 10.0;
    assert!(
        (r.wtw.value.0 - want).abs() <= 1e-9 * want,
        "{} vs {want}",
        r.wtw.value.0
    );
    assert_eq!(r.ttw.value.0 + r.wtt.value.0, r.wtw.value.0);
    println!("SFD {sfd} WTW {}", r.wtw.value.0);
}
