//! Mode-agnostic geometry only (great-circle, coordinates, graph helpers).

mod graph;
pub use graph::{Graph, NO_TAG, Path};

use nautilus_model::Location;
use nautilus_units::Kilometres;

/// IUGG mean Earth radius R1 in kilometres.
pub const EARTH_MEAN_RADIUS_KM: f64 = 6371.0088;

/// Great-circle distance between two locations (haversine, spherical Earth of
/// radius [`EARTH_MEAN_RADIUS_KM`]).
///
/// Does not validate inputs; call `Location::validate` in nautilus-model first.
pub fn great_circle(a: &Location, b: &Location) -> Kilometres {
    let (p1, p2) = (a.lat_deg.to_radians(), b.lat_deg.to_radians());
    let dp = p2 - p1;
    let dl = (b.lon_deg - a.lon_deg).to_radians();
    let h = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    // min(1, ..) guards rounding just above 1 near antipodes.
    Kilometres(2.0 * EARTH_MEAN_RADIUS_KM * h.sqrt().min(1.0).asin())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc(lat: f64, lon: f64) -> Location {
        Location {
            id: String::new(),
            lat_deg: lat,
            lon_deg: lon,
        }
    }

    // Validates: identical points give exactly zero. Oracle: h = 0 analytically.
    #[test]
    fn same_point_is_zero() {
        assert_eq!(great_circle(&loc(12.3, 45.6), &loc(12.3, 45.6)).0, 0.0);
    }

    // Validates: equator-to-pole arc. Oracle: closed form (pi/2)*R.
    #[test]
    fn quarter_meridian() {
        let want = std::f64::consts::FRAC_PI_2 * EARTH_MEAN_RADIUS_KM;
        let got = great_circle(&loc(0.0, 0.0), &loc(90.0, 0.0)).0;
        assert!(((got - want) / want).abs() < 1e-12);
    }

    // Validates: antipodal points (asin clamp region). Oracle: closed form pi*R.
    #[test]
    fn antipodes() {
        let want = std::f64::consts::PI * EARTH_MEAN_RADIUS_KM;
        let got = great_circle(&loc(0.0, 0.0), &loc(0.0, 180.0)).0;
        assert!(((got - want) / want).abs() < 1e-12);
    }

    // Validates: d(a,b) == d(b,a) bit-for-bit. Oracle: metric symmetry.
    #[test]
    fn symmetric() {
        for (a, b) in [
            (loc(51.47, -0.4543), loc(40.6413, -73.7781)),
            (loc(-33.9, 151.2), loc(35.5, 139.8)),
            (loc(0.0, 0.0), loc(10.0, 170.0)),
        ] {
            assert_eq!(great_circle(&a, &b).0, great_circle(&b, &a).0);
        }
    }

    // Validates: real-world distance LHR-JFK within 0.5 %. Oracle: published
    // great-circle ~5,555 km (Great Circle Mapper, 3,451 mi); tolerance covers
    // spherical vs ellipsoidal difference.
    #[test]
    fn lhr_jfk() {
        let got = great_circle(&loc(51.4700, -0.4543), &loc(40.6413, -73.7781)).0;
        println!("LHR-JFK = {got}");
        assert!(((got - 5555.0) / 5555.0).abs() < 0.005);
    }
}
