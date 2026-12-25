# Biofouling Dynamics Core Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A deterministic hull-and-propeller biofouling model in `nautilus-ocean` that advances a fouling state along a sequence of ship-activity segments, applies cleaning/docking resets, and converts the state into a power penalty, in two interchangeable stages behind one interface.

**Architecture:** A hybrid (impulsive) dynamical system: continuous growth on *exposure clocks* between events, jumps at maintenance events. Inputs are piecewise-constant per segment, so every update is closed-form (no ODE solver). Stage 1 = one hull exposure clock + coating roughness + propeller efficiency drift. Stage 2 = Uzun et al. (2019) three fouling classes rewritten as temperature-scaled age clocks, with an Uzun → k_s → Granville → ΔC_F observation chain. Both implement `FoulingModel`; a `simulate` driver adds state-triggered cleaning policies.

**Tech Stack:** Rust 1.99 (edition 2024), std only. No new dependencies.

**Spec:** `research/reports/Biofouling growth dynamical model.md` (the research report). Background: `research/reports/Ocean freight emission drivers.md`. Architecture rules: `plans/0001-engine-architecture.md`.

**Out of scope (later plans):** loading real environmental fields (OISST/GLORYS/GlobColour/distance-to-coast) into `Segment`s; AIS → segments and dry-dock detection; Python-sidecar calibration against panels/MRV; `Traced<T>` provenance and integration into the ocean pipeline's modelled tier; Stage 3 (coating chemistry, succession, barnacle size); SFOC/fuel conversion.

## Global Constraints

- `f64` everywhere; no `f32`; no new crate dependencies; no `unsafe` (workspace forbids it).
- Every `pub` item has a doc comment (workspace lint `missing_docs = "warn"`; treat warnings as failures: `cargo clippy -p <crate> -- -D warnings`).
- Physical quantities are newtypes defined **only** in `nautilus-units` (plan 0001 rule). Ratios, fractions, ratings, coverage %, Q10 are plain `f64`.
- Deterministic: iterative solvers use a **fixed iteration count** (64 bisection steps), never a tolerance loop; no `HashMap` iteration in outputs.
- Days per year: `365.25`. Seawater kinematic viscosity ν = `1.19e-6` m²/s. Knot = `1852/3600` m/s.
- Reference temperature for all Q10 laws: `25.0` °C (Uzun equatorial site, per GloFouling).
- Penalties are always **relative to the clean as-applied reference** (k_s = 30 µm for fouling; out-docking AHR for coating): a freshly docked ship has zero penalty. Never add a penalty on top of measured fuel (not exercised here, but no API may suggest it).
- Every default parameter value that the spec marks as an assumption is documented as such in its doc comment ("assumption — calibrate").
- Work on branch `fouling-core`. No AI co-author or attribution trailers in commit messages.

## Review Focus

1. **Out-of-range sea temperature** (−2 °C polar, 35 °C Gulf) — rates stay finite and non-negative; T is clamped at 32 °C and floored below 12 °C. Test in Task 2.
2. **Very long runs with no cleaning** (30 years) — ratings ≤ class maxima, coverage ≤ 100%, penalties finite and capped, no NaN. Tests in Tasks 5 and 7.
3. **Repeated or redundant events** (dry-dock twice in a row; polishing a clean propeller; cleaning a hull cleaner than the residual) — idempotent, never *increases* fouling. Tests in Tasks 5 and 7.
4. **Roughness or Reynolds number outside the lookup grid** (k_s < 30 µm, > 20 mm; tiny feeder or 400 m ship) — clamped to grid edges, never extrapolated, fouling fraction never negative. Test in Task 3.
5. **Zero-duration and malformed segments** — zero duration is a no-op; NaN/infinite/negative duration, speed, salinity or distance is rejected with `FoulingError::InvalidSegment`. Test in Task 2.

---

## File Structure

| File | Responsibility |
|---|---|
| `crates/nautilus-units/src/lib.rs` | Newtypes `Days`, `Celsius`, `Psu`, `Knots`, `Metres`, `Kilometres`, `Micrometres` |
| `crates/nautilus-ocean/src/lib.rs` | Declares `pub mod fouling;` |
| `crates/nautilus-ocean/src/fouling/mod.rs` | Module docs, `FoulingModel` trait, `FoulingError`, `OperatingPoint`, re-exports |
| `.../fouling/environment.rs` | `Segment`, `PortStatus`, temperature/salinity/settlement/propagule responses, `GateParams` |
| `.../fouling/granville.rs` | Schoenherr line, Nikuradse-type roughness function, Granville solver, `GranvilleTable`, ITTC allowance |
| `.../fouling/power.rs` | `ShipParticulars`, `PowerPenalty`, coating & fouling resistance fractions, propeller η₀ loss table |
| `.../fouling/events.rs` | `MaintenanceEvent` |
| `.../fouling/stage1.rs` | `Stage1Params`, `Stage1Model` |
| `.../fouling/uzun.rs` | Uzun rating/coverage curves, inverses, k_s mappings, constants |
| `.../fouling/stage2.rs` | `Stage2Params`, `Stage2Model`, `CoatingType` |
| `.../fouling/simulate.rs` | `TimelineItem`, `CleaningPolicy`, `TrajectoryPoint`, `simulate`, `mean_power_factor` |
| `crates/nautilus-ocean/tests/fouling_conformance.rs` | Scenario-level conformance tests (GloFouling profile, policies) |
| `crates/nautilus-ocean/examples/fouling_scenario.rs` | CSV trajectory printer for experimentation |
| `docs/methodology/ocean-fouling.md` | Model description + parameter table with sources/assumption flags |

Unit tests live in `#[cfg(test)] mod tests` at the bottom of each source file. Tests use a local helper `fn close(a: f64, b: f64, tol: f64) -> bool { (a - b).abs() <= tol }`.

---

### Task 0: Pre-flight

- [ ] **Step 1:** The workspace skeleton (`Cargo.toml`, `crates/`, etc.) is currently untracked. Confirm with the user how to commit it (recommended: one "chore: workspace skeleton" commit on `main` before branching). Do not proceed until decided.
- [ ] **Step 2:** `git checkout -b fouling-core`
- [ ] **Step 3:** Run `cargo build --workspace` — Expected: success (all crates are stubs).

---

### Task 1: Unit newtypes

**Files:**
- Modify: `crates/nautilus-units/src/lib.rs`

**Interfaces:**
- Produces: `Days(pub f64)`, `Celsius(pub f64)`, `Psu(pub f64)`, `Knots(pub f64)`, `Metres(pub f64)`, `Kilometres(pub f64)`, `Micrometres(pub f64)`; all `#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]`, each with `pub fn value(self) -> f64`. Plus `pub const DAYS_PER_YEAR: f64 = 365.25;`, `Days::from_hours(h: f64) -> Days`, `Days::years(self) -> f64`, `Knots::to_metres_per_second(self) -> f64`, `Micrometres::to_metres(self) -> f64`.

Plain newtypes now; plan 0001's `uom` backing can replace their internals later without changing call sites.

- [ ] **Step 1: Write the failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions() {
        assert!((Knots(1.0).to_metres_per_second() - 0.514_444_444_444).abs() < 1e-9);
        assert_eq!(Days::from_hours(12.0).value(), 0.5);
        assert!((Days(365.25).years() - 1.0).abs() < 1e-12);
        assert!((Micrometres(150.0).to_metres() - 1.5e-4).abs() < 1e-15);
        assert_eq!(Celsius(25.0).value(), 25.0);
    }
}
```

- [ ] **Step 2:** `cargo test -p nautilus-units` — Expected: FAIL (types not defined).
- [ ] **Step 3:** Implement the newtypes with doc comments (state the unit in each).
- [ ] **Step 4:** `cargo test -p nautilus-units && cargo clippy -p nautilus-units -- -D warnings` — Expected: PASS, no warnings.
- [ ] **Step 5:** Commit: `feat(units): add Days, Celsius, Psu, Knots, Metres, Kilometres, Micrometres`

---

### Task 2: Environment forcing and response functions

**Files:**
- Modify: `crates/nautilus-ocean/src/lib.rs` (add `pub mod fouling;`)
- Create: `crates/nautilus-ocean/src/fouling/mod.rs`, `crates/nautilus-ocean/src/fouling/environment.rs`

**Interfaces:**
- Produces (in `mod.rs`): `pub enum FoulingError { InvalidSegment(&'static str), InvalidParameter(&'static str), UnsupportedCoating }` implementing `std::fmt::Display` and `std::error::Error`.
- Produces (in `environment.rs`):
  - `pub enum PortStatus { AtSea, Anchorage, Berth }`
  - `pub struct Segment { duration: Days, speed_through_water: Knots, sst: Celsius, salinity: Psu, port: PortStatus, distance_to_coast: Kilometres }` with private fields, getters of the same names, and `pub fn new(duration: Days, speed_through_water: Knots, sst: Celsius, salinity: Psu, port: PortStatus, distance_to_coast: Kilometres) -> Result<Segment, FoulingError>`.
  - `pub struct TemperatureResponse { pub q10: f64, pub t_ref: Celsius, pub t_min: Celsius, pub floor: f64, pub t_max: Celsius }`, `fn factor(&self, t: Celsius) -> f64`; `Default` = `{ q10: 2.0, t_ref: 25, t_min: 12, floor: 0.1, t_max: 32 }`.
  - `pub struct SalinityResponse { pub zero_below: Psu, pub half_at: Psu, pub full_at: Psu }`, `fn factor(&self, s: Psu) -> f64`; `SalinityResponse::EURYHALINE = { 2, 5, 20 }`; `SalinityResponse::STENOHALINE = { 10, 17.5, 25 }`.
  - `pub struct GateParams { pub settle_v50: Knots, pub settle_width: Knots, pub near_coast: Kilometres, pub far_coast: Kilometres, pub offshore_floor: f64, pub sailing_fraction: f64 }`; `Default` = `{ 1.25, 0.2547, 15, 100, 0.02, 0.0 }`; methods `settlement(&self, v: Knots) -> f64`, `propagule(&self, port: PortStatus, d: Kilometres) -> f64`, `gate(&self, seg: &Segment) -> f64`.

Pinned formulas (spec §"Exposure, not time" and §Stage 1):
- Temperature: clamp `t` to ≤ `t_max`; if `t < t_min` return `floor`; else `max(floor, q10.powf((t − t_ref)/10))`.
- Salinity: 0 below `zero_below`; linear 0→0.5 from `zero_below` to `half_at`; linear 0.5→1 from `half_at` to `full_at`; 1 above. (Assumption — calibrate. Stenohaline curve is for soft fouling: drop-out below 10–25 PSU.)
- Settlement (speed through water): `L(v) = 1/(1+exp((v − v50)/width))`, normalised `A(v) = L(v)/L(0)` so A(0)=1. (Gives A(0.5 kn)=0.957, A(2 kn)=0.0504.)
- Propagule: `Berth | Anchorage` → 1; `AtSea` → 1 if d ≤ near; linear to `offshore_floor` at d = far; `offshore_floor` beyond. (Assumption — calibrate.)
- Gate: `x = A(v)·P(port, d)`; `gate = x + sailing_fraction·(1 − x)` (δ = 0 default ⇒ Uzun-compatible).

- [ ] **Step 1: Write the failing tests** (in `environment.rs`)

```rust
#[test] fn temperature_q10_and_clamps() {
    let t = TemperatureResponse::default();
    assert!(close(t.factor(Celsius(25.0)), 1.0, 1e-12));
    assert!(close(t.factor(Celsius(15.0)), 0.5, 1e-12));
    assert!(close(t.factor(Celsius(35.0)), t.factor(Celsius(32.0)), 1e-12)); // warm clamp
    assert_eq!(t.factor(Celsius(-2.0)), 0.1);                                 // cold floor
    assert!(t.factor(Celsius(12.0)) >= 0.1);
}
#[test] fn salinity_ramps() {
    let s = SalinityResponse::EURYHALINE;
    assert_eq!(s.factor(Psu(35.0)), 1.0);
    assert!(close(s.factor(Psu(10.0)), 0.5 + 0.5 * 5.0 / 15.0, 1e-12));
    assert!(close(s.factor(Psu(5.0)), 0.5, 1e-12));
    assert_eq!(s.factor(Psu(0.3)), 0.0);
    assert_eq!(SalinityResponse::STENOHALINE.factor(Psu(10.0)), 0.0);
}
#[test] fn settlement_gate_values() {
    let g = GateParams::default();
    assert!(close(g.settlement(Knots(0.0)), 1.0, 1e-12));
    assert!(close(g.settlement(Knots(0.5)), 0.95703, 1e-4));
    assert!(close(g.settlement(Knots(2.0)), 0.05036, 1e-4));
    assert!(g.settlement(Knots(14.0)) < 1e-20);
}
#[test] fn propagule_and_gate() {
    let g = GateParams::default();
    assert_eq!(g.propagule(PortStatus::Berth, Kilometres(500.0)), 1.0);
    assert_eq!(g.propagule(PortStatus::AtSea, Kilometres(10.0)), 1.0);
    assert!(close(g.propagule(PortStatus::AtSea, Kilometres(57.5)), 0.51, 1e-12));
    assert_eq!(g.propagule(PortStatus::AtSea, Kilometres(300.0)), 0.02);
    let berth = Segment::new(Days(1.0), Knots(0.0), Celsius(25.0), Psu(35.0), PortStatus::Berth, Kilometres(0.0)).unwrap();
    assert!(close(g.gate(&berth), 1.0, 1e-12));
}
#[test] fn segment_validation() {
    let ok = |d: f64| Segment::new(Days(d), Knots(0.0), Celsius(20.0), Psu(35.0), PortStatus::Berth, Kilometres(0.0));
    assert!(ok(0.0).is_ok());
    assert!(matches!(ok(-1.0), Err(FoulingError::InvalidSegment(_))));
    assert!(matches!(ok(f64::NAN), Err(FoulingError::InvalidSegment(_))));
    assert!(Segment::new(Days(1.0), Knots(-1.0), Celsius(20.0), Psu(35.0), PortStatus::AtSea, Kilometres(0.0)).is_err());
    assert!(Segment::new(Days(1.0), Knots(0.0), Celsius(f64::INFINITY), Psu(35.0), PortStatus::AtSea, Kilometres(0.0)).is_err());
    assert!(Segment::new(Days(1.0), Knots(0.0), Celsius(20.0), Psu(-0.1), PortStatus::AtSea, Kilometres(0.0)).is_err());
}
```

- [ ] **Step 2:** `cargo test -p nautilus-ocean fouling::environment` — Expected: FAIL (module missing).
- [ ] **Step 3:** Implement `mod.rs` (module doc summarising the hybrid-system design and linking the spec; `FoulingError`) and `environment.rs` per the pinned formulas. `Segment::new` rejects non-finite values and negative duration/speed/salinity/distance.
- [ ] **Step 4:** `cargo test -p nautilus-ocean fouling::environment && cargo clippy -p nautilus-ocean -- -D warnings` — Expected: PASS.
- [ ] **Step 5:** Commit: `feat(ocean/fouling): segment forcing and environmental response functions`

---

### Task 3: Granville roughness-to-friction solver and lookup table

**Files:**
- Create: `crates/nautilus-ocean/src/fouling/granville.rs`
- Modify: `crates/nautilus-ocean/src/fouling/mod.rs` (`pub mod granville;`)

**Interfaces:**
- Produces:
  - `pub const KAPPA: f64 = 0.42;`
  - `pub fn schoenherr_cf(re: f64) -> f64` — solve `0.242/√C_F = log10(Re·C_F)` by 64-step bisection on [1e-4, 0.02].
  - `pub fn nikuradse_roughness_function(k_plus: f64) -> f64` — 0 for k⁺ < 3; `(1/κ)·ln(0.26·k⁺)` for k⁺ ≥ 15; for 3 ≤ k⁺ < 15 the same multiplied by `sin((π/2)·log10(k⁺/3)/log10(5))`; result floored at 0.
  - `pub fn rough_cf(re: f64, ks_over_l: f64) -> f64` — Granville similarity law, port of the prototype (see algorithm below).
  - `pub fn delta_cf_ratio_direct(re: f64, ks_over_l: f64) -> f64` = `rough_cf/schoenherr_cf − 1`.
  - `pub fn ittc_roughness_allowance(ks_over_l: f64, re: f64) -> f64` = `0.044·((ks/L)^(1/3) − 10·Re^(−1/3)) + 0.000125`.
  - `pub struct GranvilleTable` with `pub fn new() -> GranvilleTable` and `pub fn delta_cf_ratio(&self, re: f64, ks_over_l: f64) -> f64`.

Algorithm for `rough_cf` (prototype `granville.py`, saved at `research/research_notes/Biofouling growth dynamical model/granville_prototype.py` in Step 0):
```text
inner(L⁺): k⁺ = ks_over_l·L⁺; d = ΔU⁺(k⁺)
           bisection 64 steps on C_F ∈ [5e-4, 0.03]:
             u = √(C_F/2); Re(C_F) = L⁺ / (u·(1 − u/κ))
             g = C_F − schoenherr_cf(Re(C_F)·exp(−κ·d));  g > 0 ⇒ hi = C_F else lo = C_F
           return (C_F, Re(C_F))
outer: geometric bisection 64 steps on L⁺ ∈ [1e3, 1e9]: L⁺ = √(lo·hi); if Re(L⁺) < re ⇒ lo = L⁺ else hi = L⁺
return C_F at final L⁺
```
Table grid: 32 points in log10(Re) from 7.0 to 10.0; 48 points in log10(ks/L) from −8.0 to −3.0. Bilinear interpolation in (log Re, log ks/L); inputs clamped to grid edges. The Schultz/Uzun k_s scale is tied to this Nikuradse-type function — document that pairing on the module (spec: Colebrook-type gives +27% at 30 µm).

- [ ] **Step 0:** Copy `/tmp/claude-1000/-home-jbesi-Nautilus/58658886-06bc-4776-bd37-73626795dcac/scratchpad/scripts/granville.py` to `research/research_notes/Biofouling growth dynamical model/granville_prototype.py` (provenance for the test vectors).
- [ ] **Step 1: Write the failing tests** (vectors from the prototype; Re = V·L/1.19e-6)

```rust
fn re(l: f64, kn: f64) -> f64 { kn * 1852.0 / 3600.0 * l / 1.19e-6 }
#[test] fn schoenherr_matches_prototype() {
    assert!(close(schoenherr_cf(re(176.0, 14.0)) * 1e3, 1.519, 0.001));
    assert!(close(schoenherr_cf(re(230.0, 24.0)) * 1e3, 1.379, 0.001));
}
#[test] fn granville_direct_vectors_176m_14kn() {
    let r = re(176.0, 14.0);
    for (ks_um, pct) in [(30.0, 1.0), (100.0, 21.0), (300.0, 42.2), (1000.0, 72.4), (3000.0, 108.7), (10000.0, 162.7)] {
        let got = 100.0 * delta_cf_ratio_direct(r, ks_um * 1e-6 / 176.0);
        assert!(close(got, pct, 0.15), "ks={ks_um}: {got}");
    }
}
#[test] fn granville_direct_vectors_other_ships() {
    assert!(close(100.0 * delta_cf_ratio_direct(re(124.0, 15.0), 10000e-6 / 124.0), 172.6, 0.15));
    assert!(close(100.0 * delta_cf_ratio_direct(re(320.0, 15.0), 1000e-6 / 320.0), 69.4, 0.15));
    assert!(close(100.0 * delta_cf_ratio_direct(re(100.0, 12.0), 300e-6 / 100.0), 42.0, 0.15));
}
#[test] fn table_matches_direct_off_grid() {
    let t = GranvilleTable::new();
    let r = re(230.0, 16.0);
    assert!(close(100.0 * t.delta_cf_ratio(r, 150e-6 / 230.0), 29.5, 0.4));
    assert!(close(100.0 * t.delta_cf_ratio(r, 3000e-6 / 230.0), 108.8, 0.6));
}
#[test] fn table_clamps_outside_grid() {
    let t = GranvilleTable::new();
    let a = t.delta_cf_ratio(1e12, 1e-12);
    let b = t.delta_cf_ratio(1e10, 1e-8);
    assert!(a.is_finite() && close(a, b, 1e-12));
    assert!(t.delta_cf_ratio(1e9, 1.0).is_finite());
}
#[test] fn ittc_allowance_vectors() {
    let r = re(176.0, 14.0);
    assert!(close(ittc_roughness_allowance(150e-6 / 176.0, r) * 1e3, 0.111, 0.002));
    assert!(close(ittc_roughness_allowance(30e-6 / 176.0, r) * 1e3, -0.062, 0.002));
}
```

- [ ] **Step 2:** `cargo test -p nautilus-ocean fouling::granville` — Expected: FAIL.
- [ ] **Step 3:** Implement per the algorithm and grid above.
- [ ] **Step 4:** `cargo test -p nautilus-ocean fouling::granville` — Expected: PASS. If `table_matches_direct_off_grid` exceeds tolerance, densify the ks axis (not the tolerance).
- [ ] **Step 5:** Commit: `feat(ocean/fouling): Granville similarity-law solver and lookup table`

---

### Task 4: Power chain

**Files:**
- Create: `crates/nautilus-ocean/src/fouling/power.rs`
- Modify: `crates/nautilus-ocean/src/fouling/mod.rs` (`pub mod power;`, plus `OperatingPoint`)

**Interfaces:**
- Consumes: `GranvilleTable::delta_cf_ratio`, `schoenherr_cf` (Task 3).
- Produces:
  - `pub struct ShipParticulars { length: Metres, frictional_share: f64 }` with `pub fn new(length: Metres, frictional_share: f64) -> Result<Self, FoulingError>` (length > 0, 0 < share ≤ 1) and getters.
  - In `mod.rs`: `pub struct OperatingPoint<'a> { pub ship: &'a ShipParticulars, pub speed: Knots, pub table: &'a GranvilleTable }`.
  - `pub fn reynolds(length: Metres, speed: Knots) -> f64` (ν = 1.19e-6).
  - `pub const REFERENCE_KS: Micrometres = Micrometres(30.0);`
  - `pub fn fouling_resistance_fraction(op: &OperatingPoint, ks: Micrometres) -> f64` = `share · max(0, G(ks) − G(30 µm))` where `G = table.delta_cf_ratio(Re, ks/L)`; ks below 30 µm treated as 30 µm.
  - `pub fn coating_resistance_fraction(op: &OperatingPoint, ahr_out: Micrometres, ahr_now: Micrometres) -> f64` = `share · 0.044·((now/L)^(1/3) − (out/L)^(1/3)) / schoenherr_cf(Re)`, floored at 0 (the Re and constant terms of the ITTC allowance cancel in the difference).
  - `pub fn propeller_eta_loss(k_p: Micrometres) -> f64` — linear interpolation in log10(k) through `(30, 0.0), (100, 0.024), (300, 0.052), (1000, 0.094), (3000, 0.145), (10000, 0.222)`; clamped to 0 below 30 µm and 0.222 above 10 mm. (Spec ITTC-strip table for an illustrative 7.9 m 5-blade propeller — open item 6.)
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct PowerPenalty { pub hull_fouling_fraction: f64, pub coating_fraction: f64, pub propeller_eta_loss: f64 }` with `pub fn hull_resistance_fraction(&self) -> f64` (sum of first two) and `pub fn power_factor(&self) -> f64` = `(1 + r)·(1 + 0.1·r) / (1 − propeller_eta_loss)`.

- [ ] **Step 1: Write the failing tests**

```rust
fn tanker() -> ShipParticulars { ShipParticulars::new(Metres(176.0), 0.5).unwrap() }
#[test] fn power_factor_arithmetic() {
    let p = PowerPenalty { hull_fouling_fraction: 0.2, coating_fraction: 0.0, propeller_eta_loss: 0.1 };
    assert!(close(p.power_factor(), 1.2 * 1.02 / 0.9, 1e-12));
    let zero = PowerPenalty { hull_fouling_fraction: 0.0, coating_fraction: 0.0, propeller_eta_loss: 0.0 };
    assert_eq!(zero.power_factor(), 1.0);
}
#[test] fn fouling_fraction_relative_to_reference() {
    let (ship, table) = (tanker(), GranvilleTable::new());
    let op = OperatingPoint { ship: &ship, speed: Knots(14.0), table: &table };
    assert!(close(fouling_resistance_fraction(&op, Micrometres(30.0)), 0.0, 1e-12));
    assert_eq!(fouling_resistance_fraction(&op, Micrometres(5.0)), 0.0);
    // (21.0% − 1.0%) × 0.5 share at 100 µm; (162.7 − 1.0) × 0.5 at 10 mm
    assert!(close(fouling_resistance_fraction(&op, Micrometres(100.0)), 0.100, 0.004));
    assert!(close(fouling_resistance_fraction(&op, Micrometres(10000.0)), 0.8085, 0.006));
}
#[test] fn coating_fraction_120_to_150() {
    let (ship, table) = (ShipParticulars::new(Metres(176.0), 1.0).unwrap(), GranvilleTable::new());
    let op = OperatingPoint { ship: &ship, speed: Knots(14.0), table: &table };
    assert!(close(coating_resistance_fraction(&op, Micrometres(120.0), Micrometres(150.0)), 0.0197, 0.0005));
    assert_eq!(coating_resistance_fraction(&op, Micrometres(120.0), Micrometres(100.0)), 0.0);
}
#[test] fn propeller_table() {
    assert_eq!(propeller_eta_loss(Micrometres(30.0)), 0.0);
    assert!(close(propeller_eta_loss(Micrometres(1000.0)), 0.094, 1e-12));
    assert_eq!(propeller_eta_loss(Micrometres(50000.0)), 0.222);
    let mid = propeller_eta_loss(Micrometres(173.205)); // log-midpoint of 100 and 300
    assert!(close(mid, 0.038, 1e-3));
}
#[test] fn ship_validation() {
    assert!(ShipParticulars::new(Metres(0.0), 0.5).is_err());
    assert!(ShipParticulars::new(Metres(100.0), 1.5).is_err());
}
```

- [ ] **Step 2:** `cargo test -p nautilus-ocean fouling::power` — Expected: FAIL.
- [ ] **Step 3:** Implement. Doc-comment the `(1 + 0.1·r)` loading term as "back-calculated from Schultz (86% vs 80%), not a published coefficient".
- [ ] **Step 4:** `cargo test -p nautilus-ocean fouling::power` — Expected: PASS.
- [ ] **Step 5:** Commit: `feat(ocean/fouling): hull, coating and propeller power-penalty chain`

---

### Task 5: Maintenance events, `FoulingModel` trait, Stage 1 model

**Files:**
- Create: `crates/nautilus-ocean/src/fouling/events.rs`, `crates/nautilus-ocean/src/fouling/stage1.rs`
- Modify: `crates/nautilus-ocean/src/fouling/mod.rs`

**Interfaces:**
- Consumes: `Segment`, `TemperatureResponse`, `SalinityResponse`, `GateParams` (Task 2); `OperatingPoint`, `PowerPenalty`, `coating_resistance_fraction` (Task 4).
- Produces:
  - `events.rs`: `#[derive(Debug, Clone, Copy, PartialEq)] pub enum MaintenanceEvent { DryDockFullBlast, DryDockSpotRepair, InWaterHullClean { calcareous_remnant: f64 }, HullGrooming, PropellerPolish }`.
  - `mod.rs`:
    ```rust
    pub trait FoulingModel {
        fn advance(&mut self, seg: &Segment);
        fn apply(&mut self, event: MaintenanceEvent);
        fn power_penalty(&self, op: &OperatingPoint) -> PowerPenalty;
    }
    ```
  - `stage1.rs`: `pub struct Stage1Params { pub temperature: TemperatureResponse, pub salinity: SalinityResponse, pub gate: GateParams, pub slope_per_day: f64, pub hull_cap: f64, pub ahr_out_docking: Micrometres, pub ahr_drift_per_year: Micrometres, pub prop_drift_per_year: f64, pub prop_cap: f64, pub residual_exposure: Days, pub spot_repair_recovery: f64 }`, `Default` with values below; `pub struct Stage1Model` with `pub fn new(params: Stage1Params) -> Result<Self, FoulingError>` (starts freshly docked) and getters `hull_exposure() -> Days`, `ahr() -> Micrometres`, `prop_eta_loss() -> f64`, `hull_fouling_fraction() -> f64`; implements `FoulingModel`.

Stage 1 defaults (spec §Stage 1): temperature `TemperatureResponse::default()` (Q10 2), salinity `EURYHALINE`, gate default, `slope_per_day 0.0012` (±50%, derived from GloFouling), `hull_cap 0.86` (Schultz heavy calcareous shaft power), `ahr_out_docking 120 µm`, `ahr_drift_per_year 20 µm` (assumption — range 3–40), `prop_drift_per_year 0.026` (Ballegooijen via GloFouling), `prop_cap 0.32`, `residual_exposure 13.0 days` (≈ +1.6% at the 40 µm GloFouling floor, tanker), `spot_repair_recovery 0.5` (assumption).

Dynamics per segment (Δ = duration in days): `E += T(sst)·S(sal)·gate(seg)·Δ`; `AHR += drift·Δ/365.25`; `prop = min(prop_cap, prop + prop_drift·Δ/365.25)`. Observation: `hull_fouling_fraction = min(hull_cap, slope·E)` (used directly as the hull fouling resistance fraction); `power_penalty` = `{ hull_fouling_fraction, coating_resistance_fraction(op, ahr_out_docking, ahr), prop }`.

Reset maps (spec §"Every event leaves a residual"):
| Event | E | AHR | prop |
|---|---|---|---|
| DryDockFullBlast | 0 | ahr_out_docking | 0 |
| DryDockSpotRepair | 0 | AHR − recovery·(AHR − out) | 0 |
| InWaterHullClean{ρ} | min(E, E_res + ρ·(E − E_res)) | unchanged | unchanged |
| HullGrooming | min(E, E_res) | unchanged | unchanged |
| PropellerPolish | unchanged | unchanged | 0 |

`ρ` outside [0, 1] is clamped. Stage 1 has no freshwater cull (single clock); freshwater only pauses the clock via S = 0 — document this.

- [ ] **Step 1: Write the failing tests** (in `stage1.rs`)

```rust
fn berth(days: f64, t: f64) -> Segment { Segment::new(Days(days), Knots(0.0), Celsius(t), Psu(35.0), PortStatus::Berth, Kilometres(0.0)).unwrap() }
fn sail(days: f64) -> Segment { Segment::new(Days(days), Knots(14.0), Celsius(25.0), Psu(35.0), PortStatus::AtSea, Kilometres(300.0)).unwrap() }
fn m() -> Stage1Model { Stage1Model::new(Stage1Params::default()).unwrap() }

#[test] fn idle_accumulates_sailing_does_not() {
    let mut s = m();
    s.advance(&berth(10.0, 25.0));
    assert!(close(s.hull_exposure().value(), 10.0, 1e-9));
    s.advance(&sail(100.0));
    assert!(close(s.hull_exposure().value(), 10.0, 1e-6));
    s.advance(&berth(10.0, 15.0));
    assert!(close(s.hull_exposure().value(), 15.0, 1e-9)); // Q10 = 2 ⇒ half rate at 15 °C
}
#[test] fn observation_linear_then_capped() {
    let mut s = m();
    s.advance(&berth(166.5, 25.0));
    assert!(close(s.hull_fouling_fraction(), 0.1998, 1e-6));
    s.advance(&berth(1.0e4, 25.0));
    assert_eq!(s.hull_fouling_fraction(), 0.86);
}
#[test] fn calendar_drifts() {
    let mut s = m();
    s.advance(&sail(365.25));
    assert!(close(s.ahr().value(), 140.0, 1e-9));
    assert!(close(s.prop_eta_loss(), 0.026, 1e-12));
    s.advance(&sail(20.0 * 365.25));
    assert_eq!(s.prop_eta_loss(), 0.32);
}
#[test] fn reset_maps() {
    let mut s = m();
    s.advance(&berth(500.0, 25.0));
    s.apply(MaintenanceEvent::InWaterHullClean { calcareous_remnant: 0.2 });
    assert!(close(s.hull_exposure().value(), 13.0 + 0.2 * 487.0, 1e-9));
    s.apply(MaintenanceEvent::HullGrooming);
    assert!(close(s.hull_exposure().value(), 13.0, 1e-9));
    s.apply(MaintenanceEvent::DryDockFullBlast);
    assert_eq!((s.hull_exposure().value(), s.ahr().value(), s.prop_eta_loss()), (0.0, 120.0, 0.0));
}
#[test] fn events_never_increase_fouling_and_are_idempotent() {
    let mut s = m();
    s.advance(&berth(5.0, 25.0));
    s.apply(MaintenanceEvent::InWaterHullClean { calcareous_remnant: 0.0 });
    assert!(close(s.hull_exposure().value(), 5.0, 1e-9)); // already below residual
    s.apply(MaintenanceEvent::DryDockFullBlast);
    let once = (s.hull_exposure(), s.ahr(), s.prop_eta_loss());
    s.apply(MaintenanceEvent::DryDockFullBlast);
    assert_eq!(once, (s.hull_exposure(), s.ahr(), s.prop_eta_loss()));
    s.apply(MaintenanceEvent::PropellerPolish);
    assert_eq!(s.prop_eta_loss(), 0.0);
}
#[test] fn spot_repair_partial_coating_reset() {
    let mut s = m();
    s.advance(&sail(2.0 * 365.25)); // AHR 160
    s.apply(MaintenanceEvent::DryDockSpotRepair);
    assert!(close(s.ahr().value(), 140.0, 1e-9));
}
#[test] fn thirty_years_finite() {
    let mut s = m();
    for _ in 0..(30 * 365) { s.advance(&berth(1.0, 30.0)); }
    let (ship, table) = (ShipParticulars::new(Metres(176.0), 0.5).unwrap(), GranvilleTable::new());
    let p = s.power_penalty(&OperatingPoint { ship: &ship, speed: Knots(14.0), table: &table });
    assert!(p.power_factor().is_finite() && p.hull_fouling_fraction <= 0.86 && p.propeller_eta_loss <= 0.32);
}
#[test] fn freshly_docked_has_no_penalty() {
    let (ship, table) = (ShipParticulars::new(Metres(176.0), 0.5).unwrap(), GranvilleTable::new());
    let p = m().power_penalty(&OperatingPoint { ship: &ship, speed: Knots(14.0), table: &table });
    assert_eq!(p.power_factor(), 1.0);
}
```

- [ ] **Step 2:** `cargo test -p nautilus-ocean fouling::stage1` — Expected: FAIL.
- [ ] **Step 3:** Implement `events.rs`, the trait in `mod.rs`, and `stage1.rs`. `Stage1Model::new` rejects non-finite or negative params (`InvalidParameter`).
- [ ] **Step 4:** `cargo test -p nautilus-ocean fouling` — Expected: PASS.
- [ ] **Step 5:** Commit: `feat(ocean/fouling): maintenance events, FoulingModel trait, Stage 1 exposure-clock model`

---

### Task 6: Uzun curves

**Files:**
- Create: `crates/nautilus-ocean/src/fouling/uzun.rs`
- Modify: `crates/nautilus-ocean/src/fouling/mod.rs`

**Interfaces:**
- Produces:
  - `#[derive(Debug, Clone, Copy)] pub struct GaussianRating { pub max: f64, pub t0: f64, pub tau: f64 }` — `pub fn rating(&self, age_days: f64) -> f64` (= `max·exp(−((A − t0)/τ)²)` for A < t0, else `max`), `pub fn seed(&self) -> f64` (= rating(0)), `pub fn age_for_rating(&self, fr: f64) -> f64` (closed form `t0 − τ·√ln(max/fr)`; returns 0 if fr ≤ seed, t0 if fr ≥ max).
  - `pub const EQ_SLIME: GaussianRating = { max: 20.0, t0: 87.0, tau: 37.08 }`; `pub const EQ_SOFT: GaussianRating = { max: 50.0, t0: 271.4, tau: 73.11 }`.
  - `#[derive(Debug, Clone, Copy)] pub struct CoverageLogistic { pub main_offset: f64, pub main_rate: f64, pub fast_offset: f64, pub fast_rate: f64 }` — `pub fn coverage(&self, age_days: f64, main_asym: f64, fast_asym: f64) -> f64` = `main_asym/(1+exp(main_offset − main_rate·A)) + fast_asym/(1+exp(fast_offset − fast_rate·A))`, clamped to [0, 100]; `pub fn age_for_coverage(&self, sc: f64, main_asym: f64, fast_asym: f64, max_age: f64) -> f64` (64-step bisection on [0, max_age]; coverage is monotone in age).
  - `pub const EQ_CALCAREOUS: CoverageLogistic = { main_offset: 16.0, main_rate: 0.0407, fast_offset: 10.32, fast_rate: 0.7759 }`; `pub const EQ_MAIN_ASYM: f64 = 96.899; pub const EQ_FAST_ASYM: f64 = 3.5;`
  - `pub fn ks_from_rating(fr: f64) -> Micrometres` = `0.007143·FR² + 13.36·FR + 30` with FR clamped to [0, 70] (Uzun Eq. 17).
  - `pub fn ks_from_coverage(sc: f64) -> Option<Micrometres>` — `None` for SC ≤ 5; `2.4669·SC² − 24.84·SC + 1065.7` for 5 < SC ≤ 50; `80·SC + 2000` above (Uzun Eq. 18).
  - `pub fn hull_ks(fr_total: f64, sc: f64) -> Micrometres` = max of the two (coverage overrides when present).

The calcareous **rating** (Uzun class A) is deliberately not implemented — the spec excludes it from FR_tot.

- [ ] **Step 1: Write the failing tests** (values computed from Uzun Tables 2–3)

```rust
#[test] fn gaussian_ratings() {
    assert!(close(EQ_SLIME.seed(), 0.081326, 1e-5));
    assert!(close(EQ_SLIME.rating(50.0), 7.38937, 1e-4));
    assert_eq!(EQ_SLIME.rating(400.0), 20.0);
    assert!(close(EQ_SOFT.rating(200.0), 19.2643, 1e-3));
    assert!(close(EQ_SOFT.seed(), 5.178e-5, 1e-7));
}
#[test] fn gaussian_inverse() {
    assert!(close(EQ_SLIME.age_for_rating(0.75), 19.8103, 1e-3));
    assert_eq!(EQ_SLIME.age_for_rating(1e-9), 0.0);
    assert_eq!(EQ_SLIME.age_for_rating(25.0), 87.0);
    let a = EQ_SOFT.age_for_rating(10.0);
    assert!(close(EQ_SOFT.rating(a), 10.0, 1e-9));
}
#[test] fn coverage_curve_and_inverse() {
    let c = |a| EQ_CALCAREOUS.coverage(a, EQ_MAIN_ASYM, EQ_FAST_ASYM);
    assert!(close(c(100.0), 3.50064, 1e-4));
    assert!(close(c(393.1204), 51.9495, 1e-3));
    assert_eq!(c(5000.0), 100.0); // 96.899 + 3.5 > 100 ⇒ clamped
    let a = EQ_CALCAREOUS.age_for_coverage(30.0, EQ_MAIN_ASYM, EQ_FAST_ASYM, 5000.0);
    assert!(close(c(a), 30.0, 1e-6));
}
#[test] fn ks_mappings() {
    assert!(close(ks_from_rating(0.75).value(), 40.024, 1e-3));
    assert!(close(ks_from_rating(20.0).value(), 300.057, 1e-3));
    assert!(close(ks_from_rating(500.0).value(), 1000.2007, 1e-3)); // clamped at 70
    assert_eq!(ks_from_coverage(4.9), None);
    assert!(close(ks_from_coverage(25.0).unwrap().value(), 1986.5125, 1e-3));
    assert!(close(ks_from_coverage(60.0).unwrap().value(), 6800.0, 1e-9));
    assert!(close(hull_ks(10.0, 25.0).value(), 1986.5125, 1e-3));
    assert!(close(hull_ks(10.0, 2.0).value(), ks_from_rating(10.0).value(), 1e-12));
}
```

- [ ] **Step 2:** `cargo test -p nautilus-ocean fouling::uzun` — Expected: FAIL.
- [ ] **Step 3:** Implement. Doc-comment the derivation note (Gaussian ⇔ square-root-Gompertz ODE; age-clock rewrite) and open item 1 (Uzun Eq. 4/6/8 ambiguities).
- [ ] **Step 4:** `cargo test -p nautilus-ocean fouling::uzun` — Expected: PASS.
- [ ] **Step 5:** Commit: `feat(ocean/fouling): Uzun 2019 rating, coverage and roughness curves`

---

### Task 7: Stage 2 model (temperature-scaled age clocks)

**Files:**
- Create: `crates/nautilus-ocean/src/fouling/stage2.rs`
- Modify: `crates/nautilus-ocean/src/fouling/mod.rs`

**Interfaces:**
- Consumes: Tasks 2, 4, 5 (`FoulingModel`, `MaintenanceEvent`), 6.
- Produces:
  - `pub enum CoatingType { SelfPolishing, FoulRelease }`
  - `pub struct Stage2Params { pub coating: CoatingType, pub gate: GateParams, pub slime_temp: TemperatureResponse, pub soft_temp: TemperatureResponse, pub calc_temp: TemperatureResponse, pub soft_salinity: SalinityResponse, pub hard_salinity: SalinityResponse, pub cold_asym_temp: Celsius, pub warm_asym_temp: Celsius, pub cold_main_asym: f64, pub cold_fast_asym: f64, pub fresh_threshold: Psu, pub cull_min_duration: Days, pub cull_factor: f64, pub ahr_out_docking: Micrometres, pub ahr_drift_per_year: Micrometres, pub spot_repair_recovery: f64, pub prop_clean: Micrometres, pub prop_polished: Micrometres, pub prop_drift_per_year: Micrometres, pub prop_rough_cap: Micrometres }`.
  - `pub struct Stage2Model` with `pub fn new(params: Stage2Params) -> Result<Self, FoulingError>` (`Err(UnsupportedCoating)` for `FoulRelease` — Uzun parameters are SPC-only), getters `slime_rating()`, `soft_rating()`, `calcareous_coverage()`, `hull_ks() -> Micrometres`, `prop_ks() -> Micrometres`, `ahr() -> Micrometres`; implements `FoulingModel`.

Defaults (spec Stage 2 + parameter table): coating `SelfPolishing`; slime Q10 `4.1554`, soft `1.5406`, calcareous `2.0417` (all other `TemperatureResponse` fields default). The calcareous Q10 is fitted to the **logistic midpoints** (393.12 d Eq → 695.86 d Med), not the report's 2.3 from the unused rating t0 — document this deviation. Soft salinity `STENOHALINE`, hard `EURYHALINE`; asymptotes: `cold_asym_temp 17 °C`, `warm_asym_temp 25 °C`, `cold_main_asym 50.0`, `cold_fast_asym 0.0` (placeholder from two sites — assumption); `fresh_threshold 2 PSU`, `cull_min_duration 3 h` (= 0.125 d), `cull_factor 0.5` (assumption, range 0–0.5); coating defaults as Stage 1; propeller `prop_clean 30 µm`, `prop_polished 40 µm`, `prop_drift_per_year 100 µm`, `prop_rough_cap 300 µm` (Rubert scale — assumption).

State: age clocks `a_slime, a_soft, a_calc, a_prop_calc` (days at 25 °C reference); `calc_w_sum, calc_wt_sum` (exposure-weighted SST accumulators); `ahr`; `prop_rough`.

Per segment (Δ days, g = `gate(seg)`, T clamped by each response):
- `a_slime += slime_temp(T)·soft_salinity(S)·g·Δ`; `a_soft += soft_temp(T)·soft_salinity(S)·g·Δ`
- `w_c = calc_temp(T)·hard_salinity(S)·g`; `a_calc += w_c·Δ`; `a_prop_calc += w_c·Δ`; `calc_w_sum += w_c·Δ`; `calc_wt_sum += w_c·Δ·min(T, 32)`
- `ahr += drift·Δ/365.25`; `prop_rough = min(cap, prop_rough + prop_drift·Δ/365.25)`
- Freshwater cull: if `S < fresh_threshold` and `Δ ≥ cull_min_duration`, multiply slime and soft ratings by `cull_factor` by resetting their clocks to `age_for_rating(cull_factor·rating)`. Calcareous untouched (dead shells stay).

Observation:
- `mean_T = calc_wt_sum/calc_w_sum` (25 °C if `calc_w_sum == 0`); asymptotes linear in `mean_T` between (cold, warm), clamped: main `cold_main_asym → EQ_MAIN_ASYM`, fast `cold_fast_asym → EQ_FAST_ASYM`.
- `SC = EQ_CALCAREOUS.coverage(a_calc, main, fast)`; `FR_tot = EQ_SLIME.rating(a_slime) + EQ_SOFT.rating(a_soft)`; `hull_ks = uzun::hull_ks(FR_tot, SC)`.
- `prop_ks = max(prop_rough, ks_from_coverage(SC_prop).unwrap_or(0))` with `SC_prop` from `a_prop_calc` and the same asymptotes.
- `power_penalty = { fouling_resistance_fraction(op, hull_ks), coating_resistance_fraction(op, ahr_out, ahr), propeller_eta_loss(prop_ks) }`.

Reset maps:
| Event | slime / soft clocks | a_calc | coating | propeller |
|---|---|---|---|---|
| DryDockFullBlast | 0 / 0 | 0, accumulators 0 | AHR ← out | rough ← prop_clean, a_prop_calc ← 0 |
| DryDockSpotRepair | 0 / 0 | 0, accumulators 0 | AHR − recovery·(AHR − out) | as full blast |
| InWaterHullClean{ρ} | slime ← min(a, age_for_rating(0.75)); soft ← 0 | ← min(a, age_for_coverage(ρ·SC)) | unchanged | unchanged |
| HullGrooming | slime ← min(a, age_for_rating(0.75)); soft ← 0 | 0 | unchanged | unchanged |
| PropellerPolish | — | — | — | rough ← min(rough, prop_polished), a_prop_calc ← 0 |

(The 0.75 rating ≡ k_s 40 µm, GloFouling's post-cleaning floor.)

- [ ] **Step 1: Write the failing tests** (in `stage2.rs`)

```rust
fn idle(days: f64, t: f64, s: f64) -> Segment { Segment::new(Days(days), Knots(0.0), Celsius(t), Psu(s), PortStatus::Berth, Kilometres(0.0)).unwrap() }
fn m() -> Stage2Model { Stage2Model::new(Stage2Params::default()).unwrap() }

#[test] fn foul_release_refused() {
    let p = Stage2Params { coating: CoatingType::FoulRelease, ..Stage2Params::default() };
    assert!(matches!(Stage2Model::new(p), Err(FoulingError::UnsupportedCoating)));
}
#[test] fn reproduces_equatorial_curves_at_25c() {
    let mut s = m();
    s.advance(&idle(50.0, 25.0, 35.0));
    assert!(close(s.slime_rating(), 7.38937, 1e-4));
    s.advance(&idle(150.0, 25.0, 35.0));
    assert!(close(s.soft_rating(), 19.2643, 1e-3));
    s.advance(&idle(193.1204, 25.0, 35.0));
    assert!(close(s.calcareous_coverage(), 51.9495, 1e-2));
}
#[test] fn reproduces_mediterranean_delays_at_17c() {
    let mut s = m();
    s.advance(&idle(268.0, 17.0, 35.0));
    assert!(s.slime_rating() < 20.0);
    s.advance(&idle(8.0, 17.0, 35.0)); // 276 d > Med t0 271.9 (±1.5%)
    assert_eq!(s.slime_rating(), 20.0);
    let mut c = m();
    c.advance(&idle(695.864, 17.0, 35.0));
    assert!(close(c.calcareous_coverage(), 25.0, 0.1)); // half of the 50% Med plateau
}
#[test] fn freshwater_culls_soft_not_hard() {
    let mut s = m();
    s.advance(&idle(500.0, 25.0, 35.0));
    let (sl, so, sc) = (s.slime_rating(), s.soft_rating(), s.calcareous_coverage());
    s.advance(&idle(0.5, 25.0, 0.3)); // 12 h Gatun-like transit
    assert!(close(s.slime_rating(), 0.5 * sl, 1e-6));
    assert!(close(s.soft_rating(), 0.5 * so, 1e-6));
    assert!(close(s.calcareous_coverage(), sc, 1e-9));
    let mut short = m();
    short.advance(&idle(500.0, 25.0, 35.0));
    short.advance(&idle(0.1, 25.0, 0.3)); // 2.4 h < 3 h ⇒ pause only
    assert!(close(short.soft_rating(), so, 1e-9));
}
#[test] fn brackish_freezes_soft_slows_hard() {
    let mut s = m();
    s.advance(&idle(100.0, 25.0, 10.0));
    assert!(close(s.soft_rating(), EQ_SOFT.seed(), 1e-12));       // stenohaline: 0 at 10 PSU
    let mut r = m();
    r.advance(&idle(100.0 * (0.5 + 0.5 * 5.0 / 15.0), 25.0, 35.0)); // euryhaline factor at 10 PSU
    assert!(close(s.calcareous_coverage(), r.calcareous_coverage(), 1e-9));
}
#[test] fn in_water_clean_resets_to_40um_floor() {
    let mut s = m();
    s.advance(&idle(300.0, 25.0, 35.0)); // SC ≈ 5.6% at 300 d; ρ = 0 removes it
    s.apply(MaintenanceEvent::InWaterHullClean { calcareous_remnant: 0.0 });
    assert!(close(s.hull_ks().value(), ks_from_rating(0.75 + EQ_SOFT.seed()).value(), 1e-6));
    let before = s.hull_ks();
    s.apply(MaintenanceEvent::InWaterHullClean { calcareous_remnant: 0.0 });
    assert_eq!(before, s.hull_ks()); // idempotent
}
#[test] fn calcareous_remnant_scales_coverage() {
    let mut s = m();
    s.advance(&idle(600.0, 25.0, 35.0));
    let sc = s.calcareous_coverage();
    s.apply(MaintenanceEvent::InWaterHullClean { calcareous_remnant: 0.3 });
    assert!(close(s.calcareous_coverage(), 0.3 * sc, 1e-6));
}
#[test] fn propeller_drift_polish_dock() {
    let mut s = m();
    s.advance(&Segment::new(Days(365.25), Knots(14.0), Celsius(25.0), Psu(35.0), PortStatus::AtSea, Kilometres(300.0)).unwrap());
    assert!(close(s.prop_ks().value(), 130.0, 1e-6));
    s.apply(MaintenanceEvent::PropellerPolish);
    assert!(close(s.prop_ks().value(), 40.0, 1e-9));
    s.apply(MaintenanceEvent::DryDockFullBlast);
    assert!(close(s.prop_ks().value(), 30.0, 1e-9));
}
#[test] fn thirty_years_bounded() {
    let mut s = m();
    for _ in 0..(30 * 365) { s.advance(&idle(1.0, 31.0, 35.0)); }
    assert!(s.slime_rating() + s.soft_rating() <= 70.0);
    assert!(s.calcareous_coverage() <= 100.0);
    let (ship, table) = (ShipParticulars::new(Metres(176.0), 0.5).unwrap(), GranvilleTable::new());
    assert!(s.power_penalty(&OperatingPoint { ship: &ship, speed: Knots(14.0), table: &table }).power_factor().is_finite());
}
```

- [ ] **Step 2:** `cargo test -p nautilus-ocean fouling::stage2` — Expected: FAIL.
- [ ] **Step 3:** Implement per the state/update/observation/reset specification above.
- [ ] **Step 4:** `cargo test -p nautilus-ocean fouling && cargo clippy -p nautilus-ocean -- -D warnings` — Expected: PASS.
- [ ] **Step 5:** Commit: `feat(ocean/fouling): Stage 2 Uzun age-clock model with freshwater cull and reset maps`

---

### Task 8: Simulation driver, cleaning policies, conformance tests

**Files:**
- Create: `crates/nautilus-ocean/src/fouling/simulate.rs`, `crates/nautilus-ocean/tests/fouling_conformance.rs`
- Modify: `crates/nautilus-ocean/src/fouling/mod.rs`

**Interfaces:**
- Consumes: `FoulingModel`, `Segment`, `MaintenanceEvent`, `OperatingPoint`, `PowerPenalty`.
- Produces:
  - `pub enum TimelineItem { Segment(Segment), Event(MaintenanceEvent) }`
  - `#[derive(Debug, Clone, Copy)] pub enum CleaningPolicy { None, Triggered { first_trigger: f64, interval: Days } }` with `pub const PROACTIVE: CleaningPolicy = Triggered { 0.20, Days(182.5) }` and `pub const REACTIVE: CleaningPolicy = Triggered { 0.40, Days(365.0) }` (GloFouling) as associated consts.
  - `pub struct TrajectoryPoint { pub elapsed: Days, pub segment_duration: Days, pub penalty: PowerPenalty, pub event: Option<MaintenanceEvent> }`
  - `pub fn simulate<M: FoulingModel>(model: &mut M, timeline: &[TimelineItem], policy: CleaningPolicy, op: &OperatingPoint) -> Vec<TrajectoryPoint>`
  - `pub fn mean_power_factor(trajectory: &[TrajectoryPoint]) -> f64` — duration-weighted mean over segment points (event points have zero weight); 1.0 for an empty or zero-duration trajectory.

Policy semantics: after each segment, compute the penalty. With `Triggered`, if no policy cleaning has happened since the last dry-dock and `hull_fouling_fraction ≥ first_trigger`, or one has and `elapsed − last_clean ≥ interval`, apply `InWaterHullClean { calcareous_remnant: 0.0 }` then `PropellerPolish`, each recorded as its own zero-duration point. Any timeline `DryDock*` event clears the "has cleaned" state. One point per segment (after advancing) and one per event.

- [ ] **Step 1: Write the failing tests**

Unit tests in `simulate.rs`: `mean_power_factor` of an empty slice is 1.0; points are emitted in timeline order with `elapsed` equal to the cumulative segment duration; a timeline `DryDockFullBlast` resets the policy so the next clean waits for the first trigger again.

Conformance tests in `tests/fouling_conformance.rs`, with this shared profile (GloFouling equatorial virtual profile: 556 idle days in 5 years, spread evenly):

```rust
/// 10-day cycles: 3.0411 d idle at berth + 6.9589 d sailing at 14 kn, 300 km offshore, 25 °C, 35 PSU.
fn equatorial_profile(years: f64) -> Vec<TimelineItem> { /* build ceil(years*36.525) cycles */ }

#[test] fn stage1_hits_glofouling_trigger_points() {
    let traj = simulate(&mut Stage1Model::new(Stage1Params::default()).unwrap(), &equatorial_profile(3.0), CleaningPolicy::None, &op());
    let at = |d: f64| traj.iter().filter(|p| p.elapsed.value() <= d).last().unwrap().penalty.hull_fouling_fraction;
    assert!((at(547.5) - 0.20).abs() < 0.005);
    assert!((at(1095.0) - 0.40).abs() < 0.01);
}
#[test] fn policies_order_mean_penalty_both_stages() {
    // over 5 years: proactive < reactive < none, for Stage1Model and Stage2Model
}
#[test] fn deterministic_replay() {
    // two runs of Stage2Model on the same 5-year timeline produce identical Vec<TrajectoryPoint> (assert_eq! on Debug strings)
}
```
where `op()` is the 176 m / 0.5 share / 14 kn operating point. (`TrajectoryPoint` and `PowerPenalty` derive `Debug, Clone, PartialEq`.)

- [ ] **Step 2:** `cargo test -p nautilus-ocean simulate && cargo test -p nautilus-ocean --test fouling_conformance` — Expected: FAIL.
- [ ] **Step 3:** Implement `simulate.rs`; complete the test helpers.
- [ ] **Step 4:** Same commands — Expected: PASS. If `policies_order_mean_penalty_both_stages` fails for Stage 2 because no fouling reaches the 20% trigger within 5 years, report the Stage 2 5-year penalty and **ask before changing any parameter** (it is a calibration finding, not a bug).
- [ ] **Step 5:** Commit: `feat(ocean/fouling): simulation driver, GloFouling cleaning policies, conformance tests`

---

### Task 9: Synthetic-data accuracy tests

**Files:**
- Create: `crates/nautilus-ocean/tests/fouling_synthetic.rs`

**Interfaces:**
- Consumes: the public `fouling` API only (Tasks 2–8). No new production code unless a test exposes a bug; any such fix is reported as a finding in the task report.

Purpose: check accuracy against **independently computed** expected values on synthetic forcing, not just against paper anchor points. Randomness comes from a test-local deterministic generator (no new dependencies):

```rust
/// SplitMix64 — deterministic, seedable. Each test fixes its own seed.
struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) }
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64 }
}
```
A helper `random_segment(rng)` draws duration 0.05–20 d, speed 0–20 kn, SST −2–34 °C, salinity 0–38 PSU, port status uniformly, distance 0–400 km. Each property runs over 200 random segments/timelines.

Tests (names and assertions):

- [ ] **Step 1: Write the tests**
  - `stage1_exposure_equals_hand_sum` — for a random 200-segment timeline, Stage 1 `hull_exposure()` equals `Σ T(sst)·S(sal)·gate(seg)·Δ` computed in the test from the public response functions (tol 1e-9 relative).
  - `stage1_exposure_is_order_independent` — the same segments shuffled (deterministic Fisher–Yates with the same `Rng`) give identical `hull_exposure()` (tol 1e-9 relative).
  - `segment_splitting_invariance_both_stages` — for random marine segments (salinity ≥ 20 PSU, so no freshwater cull), advancing one segment of duration d equals advancing `k ∈ {2, 5, 17}` equal sub-segments: same Stage 1 exposure and same Stage 2 `slime_rating`, `soft_rating`, `calcareous_coverage`, `hull_ks`, `prop_ks` (tol 1e-9 relative). This proves the closed-form updates are exact.
  - `stage2_time_temperature_equivalence` — for random T ∈ [12, 32] °C and d ∈ [1, 800] days at berth, 35 PSU: Stage 2 slime rating at T for d days equals `EQ_SLIME.rating(d · 4.1554^((T−25)/10))`; soft likewise with 1.5406 and `EQ_SOFT` (tol 1e-9).
  - `penalties_monotone_without_events` — along a random marine timeline with no events and **one fixed SST per run** (a falling exposure-weighted mean SST legitimately lowers the Stage 2 calcareous asymptote, so SST must not vary within a run), Stage 1 and Stage 2 `power_factor()` is non-decreasing segment to segment (tol 1e-12).
  - `warmer_never_fouls_less` — same idle timeline at T and T + 2 °C (T ∈ [12, 30]) gives Stage 2 `hull_ks` at T + 2 ≥ `hull_ks` at T.
  - `events_never_increase_fouling_random` — after a random timeline, applying any `MaintenanceEvent` (ρ ∈ [0, 1]) never increases Stage 1 `hull_fouling_fraction` or Stage 2 `hull_ks`/`prop_ks`.
  - `granville_table_accuracy_random` — 200 random (L ∈ [80, 400] m, V ∈ [8, 25] kn, k_s ∈ [30, 10000] µm) points: `GranvilleTable::delta_cf_ratio` within 0.6 percentage points of `delta_cf_ratio_direct`, and the direct solver is non-decreasing in k_s at fixed Re.
  - `hand_computed_voyage_stage2` — a fixed synthetic voyage: 120 d berth at 28 °C, 35 PSU → 0.5 d at 0.3 PSU (Panama-like) → 30 d sailing at 16 kn, 300 km offshore → 60 d anchorage at 22 °C, 33 PSU. Expected slime/soft ratings and coverage computed **in the test** step by step from `uzun` functions, the Q10 values and the cull rule (clock arithmetic written out explicitly in the test, not by calling `Stage2Model`), then compared to the model (tol 1e-9).
  - `no_nan_under_extremes` — random segments with extreme but valid inputs (SST −2 or 34 °C, salinity 0 or 40, durations up to 3650 d): every `PowerPenalty` field is finite for both stages.
- [ ] **Step 2:** `cargo test -p nautilus-ocean --test fouling_synthetic` — Expected: PASS (production code already exists). Any failure is a real finding: fix the production code minimally, re-run the full `cargo test -p nautilus-ocean`, and describe the bug and fix in the report.
- [ ] **Step 3:** Commit: `test(ocean/fouling): synthetic-data accuracy and invariance tests`

---

### Task 10: Scenario example and methodology note

**Files:**
- Create: `crates/nautilus-ocean/examples/fouling_scenario.rs`, `docs/methodology/ocean-fouling.md`

**Interfaces:**
- Consumes: the public `fouling` API only.

- [ ] **Step 1:** Write the example: builds the equatorial profile (5 years), runs Stage 1 and Stage 2 under `None`, `REACTIVE`, `PROACTIVE`, and prints CSV to stdout with header `day,stage,policy,hull_fouling_fraction,coating_fraction,propeller_eta_loss,power_factor,event`, then one summary line per (stage, policy) with `mean_power_factor`.
- [ ] **Step 2:** Run `cargo run -p nautilus-ocean --example fouling_scenario | tail -n 6` — Expected: six summary lines, values finite, proactive < reactive < none per stage.
- [ ] **Step 3:** Write `docs/methodology/ocean-fouling.md`: the hybrid-system formulation (flow + reset maps), Stage 1 and Stage 2 equations as implemented, the observation chain, a parameter table (value, source, "assumption — calibrate" flag) mirroring the defaults in Tasks 2–7, the deviation note on the calcareous Q10 (2.04 vs 2.3), the double-counting rule (never on top of measured fuel; fleet mean must stay near the IMO 7–9% when used in the modelled tier), and the open items carried from spec §"Open items" numbers 1, 2, 3, 6, 8, 9, 10, 11.
- [ ] **Step 4:** `cargo test --workspace && cargo clippy --workspace -- -D warnings` — Expected: PASS.
- [ ] **Step 5:** Commit: `docs(ocean/fouling): scenario example and methodology note`
