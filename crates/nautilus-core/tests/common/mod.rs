//! Helpers shared by the integration tests (deterministic RNG, builders).
#![allow(dead_code)]

use nautilus_core::{EmissionIntensity, GasVector, StubHocTable, StubProfile, StubTocTable};
use nautilus_model::{
    DataQuality, HocKey, Hub, HubKind, HubStay, Leg, LegSource, Location, Mode, SourceKind, Tier,
    TocKey,
};
use nautilus_trace::Provenance;
use nautilus_units::Kilometres;
use std::collections::BTreeMap;

/// SplitMix64: deterministic, seedable random numbers (no external crates).
pub struct Rng(pub u64);
impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn index(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

pub fn q_primary() -> DataQuality {
    DataQuality {
        tier: Tier::Primary,
        source_kind: SourceKind::Primary,
    }
}

pub fn loc(id: &str, lat: f64, lon: f64) -> Location {
    Location {
        id: id.into(),
        lat_deg: lat,
        lon_deg: lon,
    }
}

pub fn lhr() -> Location {
    loc("LHR", 51.4700, -0.4543)
}
pub fn jfk() -> Location {
    loc("JFK", 40.6413, -73.7781)
}

pub fn leg(id: &str, o: Location, d: Location, km: Option<f64>, toc: &str) -> Leg {
    Leg {
        id: id.into(),
        mode: Mode::Air,
        origin: o,
        destination: d,
        distance: km.map(Kilometres),
        toc: TocKey {
            mode: Mode::Air,
            id: toc.into(),
        },
        source: LegSource::Supplied {
            quality: q_primary(),
        },
    }
}

pub fn hub(id: &str, at: Location, hoc: &str) -> HubStay {
    HubStay {
        id: id.into(),
        hub: Hub {
            id: format!("hub-{id}"),
            kind: HubKind::Airport,
            location: at,
        },
        hoc: HocKey { id: hoc.into() },
    }
}

pub fn gas(co2: f64, ch4: f64, n2o: f64, co2e: f64) -> GasVector {
    GasVector {
        co2,
        ch4,
        n2o,
        co2e,
    }
}

pub fn profile(
    toc: &[(&str, EmissionIntensity)],
    hoc: &[(&str, EmissionIntensity)],
) -> StubProfile {
    let t = |s: &[(&str, EmissionIntensity)]| {
        s.iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect::<BTreeMap<_, _>>()
    };
    StubProfile {
        toc: StubTocTable(t(toc)),
        hoc: StubHocTable(t(hoc)),
    }
}

/// Depth-first search for the first node with this label.
pub fn find<'a>(p: &'a Provenance, label: &str) -> Option<&'a Provenance> {
    if p.label == label {
        return Some(p);
    }
    p.inputs.iter().find_map(|i| find(i, label))
}
