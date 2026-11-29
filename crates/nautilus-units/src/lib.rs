//! Type-safe physical quantities. Nothing else may define a physical quantity.
//!
//! The valid emissions chain (tonnes x km x intensity -> grams CO2e):
//!
//! ```
//! use nautilus_units::*;
//! let g: GramsCO2e = Tonnes(10.0) * Kilometres(1000.0) * GramsCO2ePerTonneKm(5.0);
//! assert_eq!(g, GramsCO2e(50_000.0));
//! ```
//!
//! Adding different units is a compile error:
//!
//! ```compile_fail
//! use nautilus_units::*;
//! // Mistake: adding a length to a mass.
//! let _ = Kilometres(1.0) + Tonnes(1.0);
//! ```
//!
//! Tonnes x kilometres is tonne-kilometres, not grams CO2e:
//!
//! ```compile_fail
//! use nautilus_units::*;
//! // Mistake: skipping the intensity factor.
//! let _: GramsCO2e = Tonnes(1.0) * Kilometres(1.0);
//! ```
//!
//! Multiplying two masses has no meaning here:
//!
//! ```compile_fail
//! use nautilus_units::*;
//! // Mistake: mass times mass is not a defined quantity.
//! let _ = Tonnes(1.0) * Tonnes(1.0);
//! ```

use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul, Sub};

/// Days per year (Julian convention, 365.25 days).
pub const DAYS_PER_YEAR: f64 = 365.25;

/// Metres per nautical mile (exact by definition).
const METRES_PER_NAUTICAL_MILE: f64 = 1852.0;

/// Seconds per hour.
const SECONDS_PER_HOUR: f64 = 3600.0;

/// Time in days.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Days(pub f64);

impl Days {
    /// Returns the underlying value in days.
    pub fn value(self) -> f64 {
        self.0
    }

    /// Converts a duration in hours into days.
    pub fn from_hours(h: f64) -> Days {
        Days(h / 24.0)
    }

    /// Converts this duration into years, using [`DAYS_PER_YEAR`].
    pub fn years(self) -> f64 {
        self.0 / DAYS_PER_YEAR
    }
}

/// Temperature in degrees Celsius.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Celsius(pub f64);

impl Celsius {
    /// Returns the underlying value in degrees Celsius.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Salinity in practical salinity units (PSU, dimensionless).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Psu(pub f64);

impl Psu {
    /// Returns the underlying value in practical salinity units.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Speed in knots (nautical miles per hour).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Knots(pub f64);

impl Knots {
    /// Returns the underlying value in knots.
    pub fn value(self) -> f64 {
        self.0
    }

    /// Converts this speed into metres per second (1 knot = 1852/3600 m/s).
    pub fn to_metres_per_second(self) -> f64 {
        self.0 * METRES_PER_NAUTICAL_MILE / SECONDS_PER_HOUR
    }
}

/// Length in metres.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Metres(pub f64);

impl Metres {
    /// Returns the underlying value in metres.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Length in kilometres.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Kilometres(pub f64);

impl Kilometres {
    /// Returns the underlying value in kilometres.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Mass concentration in milligrams per cubic metre (used for chlorophyll-a).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MilligramsPerCubicMetre(pub f64);

impl MilligramsPerCubicMetre {
    /// Returns the underlying value in mg/m³.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Length in micrometres (1e-6 m).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Micrometres(pub f64);

impl Micrometres {
    /// Returns the underlying value in micrometres.
    pub fn value(self) -> f64 {
        self.0
    }

    /// Converts this length into metres.
    pub fn to_metres(self) -> f64 {
        self.0 * 1e-6
    }
}

/// Mass in tonnes.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tonnes(pub f64);

impl Tonnes {
    /// Returns the underlying value.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Transport work in tonne-kilometres.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TonneKilometres(pub f64);

impl TonneKilometres {
    /// Returns the underlying value.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Greenhouse-gas mass in grams of CO2 equivalent.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GramsCO2e(pub f64);

impl GramsCO2e {
    /// Returns the underlying value.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Emissions intensity in grams CO2e per tonne-kilometre.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GramsCO2ePerTonneKm(pub f64);

impl GramsCO2ePerTonneKm {
    /// Returns the underlying value.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Emissions intensity in grams CO2e per tonne.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GramsCO2ePerTonne(pub f64);

impl GramsCO2ePerTonne {
    /// Returns the underlying value.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Dimensionless ratio.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ratio(pub f64);

impl Ratio {
    /// Returns the underlying value.
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Same-unit `Add`, `Sub`, scalar `Mul<f64>` and a sequential `Sum` for additive units.
macro_rules! additive_unit {
    ($($t:ident),*) => {$(
        impl Add for $t {
            type Output = $t;
            fn add(self, o: $t) -> $t {
                $t(self.0 + o.0)
            }
        }
        impl Sub for $t {
            type Output = $t;
            fn sub(self, o: $t) -> $t {
                $t(self.0 - o.0)
            }
        }
        impl Mul<f64> for $t {
            type Output = $t;
            fn mul(self, k: f64) -> $t {
                $t(self.0 * k)
            }
        }
        impl std::iter::Sum for $t {
            /// Left-to-right fold from 0.0: fixed order, so results are reproducible.
            fn sum<I: Iterator<Item = $t>>(iter: I) -> $t {
                $t(iter.fold(0.0, |a, x| a + x.0))
            }
        }
    )*};
}

additive_unit!(Kilometres, Tonnes, TonneKilometres, GramsCO2e);

impl Mul<Kilometres> for Tonnes {
    type Output = TonneKilometres;
    fn mul(self, d: Kilometres) -> TonneKilometres {
        TonneKilometres(self.0 * d.0)
    }
}

impl Mul<GramsCO2ePerTonneKm> for TonneKilometres {
    type Output = GramsCO2e;
    fn mul(self, i: GramsCO2ePerTonneKm) -> GramsCO2e {
        GramsCO2e(self.0 * i.0)
    }
}

impl Mul<GramsCO2ePerTonne> for Tonnes {
    type Output = GramsCO2e;
    fn mul(self, i: GramsCO2ePerTonne) -> GramsCO2e {
        GramsCO2e(self.0 * i.0)
    }
}

impl Mul<Ratio> for GramsCO2e {
    type Output = GramsCO2e;
    fn mul(self, r: Ratio) -> GramsCO2e {
        GramsCO2e(self.0 * r.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Unit conversions: knots → m/s, hours → days, days → years, µm → m.
    #[test]
    fn conversions() {
        assert!((Knots(1.0).to_metres_per_second() - 0.514_444_444_444).abs() < 1e-9);
        assert_eq!(Days::from_hours(12.0).value(), 0.5);
        assert!((Days(365.25).years() - 1.0).abs() < 1e-12);
        assert!((Micrometres(150.0).to_metres() - 1.5e-4).abs() < 1e-15);
        assert_eq!(Celsius(25.0).value(), 25.0);
    }
    /// Chlorophyll-a concentration unit holds its value (mg/m³).
    #[test]
    fn chlorophyll_unit() {
        assert_eq!(MilligramsPerCubicMetre(2.5).value(), 2.5);
    }
    /// Validates the tonne-km chain by exact equality; oracle: hand arithmetic
    /// (10*1000 = 10_000; 10_000*5 = 50_000), all exactly representable in f64.
    #[test]
    fn tonne_km_chain() {
        let tkm = Tonnes(10.0) * Kilometres(1000.0);
        assert_eq!(tkm, TonneKilometres(10_000.0));
        assert_eq!(tkm * GramsCO2ePerTonneKm(5.0), GramsCO2e(50_000.0));
    }
    /// Validates Sum is a sequential left-to-right fold; oracle: in f64,
    /// (1e16 + 1) rounds to 1e16, so ((1e16+1)-1e16) = 0 (pairwise or compensated
    /// summation would give 1).
    #[test]
    fn sum_is_sequential() {
        let s = [1e16, 1.0, -1e16]
            .map(GramsCO2e)
            .into_iter()
            .sum::<GramsCO2e>();
        assert_eq!(s, GramsCO2e(0.0));
    }
    /// Validates `#[serde(transparent)]`: a unit serialises as a bare JSON number;
    /// oracle: the literal JSON text "1.5".
    #[test]
    fn serde_transparent() {
        assert_eq!(serde_json::to_string(&GramsCO2e(1.5)).unwrap(), "1.5");
        assert_eq!(
            serde_json::from_str::<GramsCO2e>("1.5").unwrap(),
            GramsCO2e(1.5)
        );
    }
}
