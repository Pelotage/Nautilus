//! Gas vectors and GWP sets.

use serde::{Deserialize, Serialize};

/// Grams per unit of the activity it applies to (t·km for a TOC, t for a HOC).
/// `co2e` is an amount already expressed as CO2e (e.g. published lane factors)
/// and passes through every GWP set unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GasVector {
    /// Carbon dioxide.
    pub co2: f64,
    /// Methane.
    pub ch4: f64,
    /// Nitrous oxide.
    pub n2o: f64,
    /// Already-aggregated CO2e.
    pub co2e: f64,
}

/// Tank-to-wheel and well-to-tank gas vectors.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct EmissionIntensity {
    /// Tank-to-wheel (direct).
    pub ttw: GasVector,
    /// Well-to-tank (upstream).
    pub wtt: GasVector,
}

/// A set of global warming potentials.
pub trait GwpSet {
    /// Aggregates a gas vector into CO2e.
    fn co2e(&self, g: &GasVector) -> f64;
    /// Stable identifier of the set.
    fn id(&self) -> &'static str;
}

/// IPCC 100-year GWP vintages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Gwp100 {
    /// AR4: CH4 25, N2O 298 (IPCC AR4 WG1 Table 2.14).
    Ar4,
    /// AR5: CH4 28, N2O 265 (IPCC AR5 WG1 Table 8.A.1).
    Ar5,
    /// AR6: CH4 29.8 (fossil), N2O 273 (IPCC AR6 WG1 Table 7.15).
    #[default]
    Ar6,
}

impl Gwp100 {
    fn factors(self) -> (f64, f64) {
        match self {
            Self::Ar4 => (25.0, 298.0),
            Self::Ar5 => (28.0, 265.0),
            Self::Ar6 => (29.8, 273.0),
        }
    }
}

impl GwpSet for Gwp100 {
    fn co2e(&self, g: &GasVector) -> f64 {
        let (ch4, n2o) = self.factors();
        g.co2 + g.ch4 * ch4 + g.n2o * n2o + g.co2e
    }
    fn id(&self) -> &'static str {
        match self {
            Self::Ar4 => "IPCC-AR4-GWP100",
            Self::Ar5 => "IPCC-AR5-GWP100",
            Self::Ar6 => "IPCC-AR6-GWP100",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Gwp100; 3] = [Gwp100::Ar4, Gwp100::Ar5, Gwp100::Ar6];

    /// Validates AR6 aggregation. Oracle: 1 + 29.8 + 273 (IPCC AR6 WG1 Table 7.15).
    #[test]
    fn gwp_ar6_values() {
        let g = GasVector {
            co2: 1.0,
            ch4: 1.0,
            n2o: 1.0,
            co2e: 0.0,
        };
        assert!((Gwp100::Ar6.co2e(&g) - 303.8).abs() < 1e-12);
    }

    /// Validates each vintage's CH4/N2O values. Oracle: IPCC AR4 T2.14, AR5 T8.A.1, AR6 T7.15.
    #[test]
    fn gwp_vintages_differ() {
        let ch4 = GasVector {
            ch4: 1.0,
            ..Default::default()
        };
        let n2o = GasVector {
            n2o: 1.0,
            ..Default::default()
        };
        let want_ch4 = [25.0, 28.0, 29.8];
        let want_n2o = [298.0, 265.0, 273.0];
        for (i, s) in ALL.iter().enumerate() {
            assert!((s.co2e(&ch4) - want_ch4[i]).abs() < 1e-12);
            assert!((s.co2e(&n2o) - want_n2o[i]).abs() < 1e-12);
        }
    }

    /// Validates that the pre-aggregated co2e field is untouched by every set. Oracle: identity (7 in, 7 out).
    #[test]
    fn co2e_passthrough() {
        let g = GasVector {
            co2e: 7.0,
            ..Default::default()
        };
        for s in ALL {
            assert_eq!(s.co2e(&g), 7.0);
        }
    }
}
