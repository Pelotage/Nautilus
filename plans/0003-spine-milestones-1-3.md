# Spine (Milestones 1–3) Implementation Plan

> Plan 0003 · 2026-11-29 · Status: done (b787951..HEAD)
> **For agentic workers:** executed via director → implementer → tester (see `.claude/agents/`). Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** The shared ISO 14083 spine every mode pipeline builds on: architecture checks and CI, complete unit types, validated domain model, `Traced<T>` provenance with deterministic JSON, and the core engine (trait seams, `ModePipeline`, stub providers, `compute_chain`).

**Architecture:** Strict layer order `units -> model -> trace -> {factors, geo} -> core -> modes -> chain -> {uncertainty, io} -> cli`, enforced by a script in CI. Every computed number is a `Traced<T>`; the trace is a by-product of computing. Core computes per-element emissions as activity × intensity, converts gases with a pinned GWP set, and splits TTW/WTT/WTW.

**Tech Stack:** Rust 1.99 (edition 2024). New deps: `serde` (derive) and `serde_json` only. Tests stay hand-rolled: golden files with `UPDATE_GOLDEN=1` (pattern: `crates/nautilus-ocean/tests/fouling_world_routes.rs`) and seeded-RNG property loops (pattern: `crates/nautilus-ocean/tests/common/mod.rs`). No insta, no proptest.

**Spec:** `plans/0001-engine-architecture.md` — "Core design" §1, §2, §4, §6 and "Implementation milestones" 1–3.

## Global Constraints

- `f64` only; no `f32`; no `HashMap`/`HashSet` in anything serialized or summed (use `Vec`/`BTreeMap`).
- Sums over elements use a fixed-order sequential fold (element order in the chain). No parallelism.
- Rounding never happens in library code.
- Every public item has a doc comment (`missing_docs = "warn"`); `unsafe_code = "forbid"`.
- Every test carries a comment saying what it validates and its oracle (project rule).
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, `python3 scripts/check_architecture.py` all pass after each task.
- Existing `nautilus-units` tuple types keep their `pub f64` field — `nautilus-ocean` uses `.0`/`.value()`.
- No Claude co-author lines in commits.

## Review Focus

1. A chain whose legs do not connect (leg 1 ends at B, leg 2 starts at C) — must be rejected by validation, not silently summed. → Task 3 test `rejects_disconnected_chain`.
2. NaN/inf/negative mass, distance or intensity — must error, never produce a NaN total. → Task 3 `rejects_non_finite_mass`, Task 7 `nan_intensity_errors`.
3. Unknown TOC/HOC key — must name the key in the error. → Task 6 `stub_unknown_key_names_it`.
4. Re-running the same input must give byte-identical JSON (determinism). → Task 7 `chain_result_matches_golden` run twice.
5. Leg with caller-supplied distance must use it exactly and record the caller's data quality, not the distance model's. → Task 7 `supplied_distance_is_used_verbatim`.

---

### Task 1: Architecture check, cargo-deny fix, CI (Milestone 1a)

**Files:**
- Create: `scripts/check_architecture.py`, `scripts/testdata/bad-metadata.json`, `.github/workflows/ci.yml`
- Modify: `Cargo.toml` (workspace.package `publish = false`), each `crates/*/Cargo.toml` (`publish.workspace = true`), `deny.toml` (`[bans] allow-wildcard-paths = true`)

**Interfaces:** Produces `python3 scripts/check_architecture.py [metadata.json]` — exit 0 when clean, exit 1 printing each offending edge as `nautilus-a -> nautilus-b: <reason>`.

- [x] Step 1: Write `scripts/testdata/bad-metadata.json`: minimal `cargo metadata` shape with `packages` containing `nautilus-road` depending (kind `null`) on `nautilus-ocean`, and `nautilus-model` depending on `nautilus-core`.
- [x] Step 2: Implement the checker (stdlib only). Ranks: units 0; model 1; trace 2; factors 3, geo 3; core 4; ocean, air, road, parcel, spend 5; chain 6; uncertainty 7, io 7; cli 8. Rules, applied to normal and build deps (kind `null`/`"build"`) between `nautilus-*` packages: (a) dep rank must be strictly lower; (b) rank-5 crates must not depend on each other (reason `mode isolation`). Unknown `nautilus-*` crate → error. Without an argument it runs `cargo metadata --format-version 1 --no-deps`.
- [x] Step 3: Verify: `python3 scripts/check_architecture.py` exits 0; `python3 scripts/check_architecture.py scripts/testdata/bad-metadata.json` exits 1 and prints both edges.
- [x] Step 4: cargo-deny fix (publish = false + allow-wildcard-paths). Verify `cargo deny check` ends `advisories ok, bans ok, licenses ok, sources ok`.
- [x] Step 5: `.github/workflows/ci.yml` on push/PR to main, ubuntu-latest: checkout; `rustup show` (installs the pinned toolchain); `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `python3 scripts/check_architecture.py`; `EmbarkStudios/cargo-deny-action@v2`.
- [x] Step 6: Commit `ci: architecture layering check, cargo-deny fix, GitHub Actions`.

### Task 2: Units for emissions accounting (Milestone 1b)

**Files:** Modify `crates/nautilus-units/src/lib.rs`, `crates/nautilus-units/Cargo.toml`, root `Cargo.toml` (`[workspace.dependencies] serde = { version = "1.0.228", features = ["derive"] }`, `serde_json = "1.0.149"`).

**Interfaces — Produces** (all `#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)] #[serde(transparent)]`, `pub f64` field, `value()`):
- `Tonnes`, `TonneKilometres`, `GramsCO2e`, `GramsCO2ePerTonneKm`, `GramsCO2ePerTonne`, `Ratio` (dimensionless).
- Serde derives also added to the existing types.
- Ops (one `macro_rules!` for the same-type set): `Add`, `Sub`, `Mul<f64>`, `Sum` for `Kilometres`, `Tonnes`, `TonneKilometres`, `GramsCO2e`.
- Cross-unit: `Tonnes * Kilometres -> TonneKilometres`; `TonneKilometres * GramsCO2ePerTonneKm -> GramsCO2e`; `Tonnes * GramsCO2ePerTonne -> GramsCO2e`; `GramsCO2e * Ratio -> GramsCO2e`.

- [x] Step 1: Tests: `tonne_km_chain` (10 t × 1000 km = 10 000 t·km; × 5 g/t·km = 50 000 g — oracle: hand arithmetic, exact equality); `sum_is_sequential` (`[1e16, 1.0, -1e16].into_iter().sum::<GramsCO2e>()` equals the left-to-right f64 fold `0.0`, proving fixed order); serde round-trip `GramsCO2e(1.5)` ↔ `"1.5"`.
- [x] Step 2: Compile-fail doctests (`compile_fail`) on the crate docs: `Kilometres(1.0) + Tonnes(1.0)`; `let _: GramsCO2e = Tonnes(1.0) * Kilometres(1.0);`; `Tonnes(1.0) * Tonnes(1.0)`. Each with a one-line comment saying which mistake it proves impossible. Plus one passing doctest of the valid chain so a typo can't make all three "fail" for the wrong reason.
- [x] Step 3: Implement; run `cargo test -p nautilus-units` (includes doctests) and full workspace.
- [x] Step 4: Commit `feat(units): emissions quantities, typed arithmetic, compile-fail proofs`.

### Task 3: Domain model with validation (Milestone 2a)

**Files:** `crates/nautilus-model/src/lib.rs` (split into `quality.rs`, `location.rs`, `chain.rs`, `error.rs` if it passes ~300 lines); test `crates/nautilus-model/tests/validation.rs`. Add serde dep.

**Interfaces — Produces** (all `Debug, Clone, PartialEq, Serialize, Deserialize`):
- `enum Mode { Air, Ocean, Road, Parcel }`
- `struct DataQuality { tier: Tier, source_kind: SourceKind }`; `enum Tier { Primary, Modelled, Default }` (ISO 14083 data categories); `enum SourceKind { Primary, Secondary, SpendBased }` (GHG Protocol).
- `struct Location { id: String, lat_deg: f64, lon_deg: f64 }`
- `struct Consignment { id: String, mass: Tonnes }`; `struct ParcelConsignment { consignment: Consignment, parcel_count: u32 }`
- `struct TocKey { mode: Mode, id: String }`; `struct HocKey { id: String }`
- `enum LegSource { Supplied { quality: DataQuality }, Inferred { rule_id: String } }`
- `struct Leg { id: String, mode: Mode, origin: Location, destination: Location, distance: Option<Kilometres>, toc: TocKey, source: LegSource }`
- `enum HubKind { Port, Airport, Warehouse, ParcelSortingHub, Terminal }`; `struct Hub { id: String, kind: HubKind, location: Location }`; `struct HubStay { id: String, hub: Hub, hoc: HocKey }`
- `struct Stop { location: Location, parcels: u32 }`
- `enum ChainElement { Leg(Leg), Hub(HubStay) }` with `fn id(&self) -> &str`
- `struct TransportChain { consignment: Consignment, elements: Vec<ChainElement> }`; `struct Shipment { id: String, chain: TransportChain }`
- `enum ModelError { EmptyId(&'static str), InvalidNumber { field: &'static str, value: f64 }, LatitudeOutOfRange(f64), LongitudeOutOfRange(f64), EmptyChain, Disconnected { after: String, before: String }, DuplicateId(String) }` implementing `Display` + `std::error::Error`.
- `fn validate(&self) -> Result<(), ModelError>` on `Location`, `Consignment`, `Leg`, `HubStay`, `TransportChain`, `Shipment`.

Rules: ids non-empty; mass finite and > 0; distance finite and ≥ 0 when present; lat ∈ [-90, 90], lon ∈ [-180, 180]; chain non-empty; element ids unique; consecutive elements connect — the location id where one element ends (leg destination / hub location) equals the location id where the next starts (leg origin / hub location).

- [x] Step 1: Tests: `valid_two_leg_chain_with_hub` passes; `rejects_disconnected_chain` (A→B leg, then C→D leg → `Disconnected { after: "leg1", before: "leg2" }`); `rejects_non_finite_mass` (NaN, inf, 0, −1 each); `rejects_bad_latitude` (90.0001); `rejects_duplicate_ids`; `rejects_empty_chain`; `json_round_trip` (serialize a valid shipment, deserialize, assert equal).
- [x] Step 2: Implement; `cargo test -p nautilus-model`.
- [x] Step 3: Commit `feat(model): domain types and validation`.

### Task 4: Traced<T> and provenance JSON (Milestone 2b)

**Files:** `crates/nautilus-trace/src/lib.rs`; test `crates/nautilus-trace/tests/trace_golden.rs`, golden `crates/nautilus-trace/tests/golden/trace_example.json`. Add serde, serde_json deps.

**Interfaces — Produces:**
- `struct MethodId(pub String)`; `struct FactorRef { source: String, digest: String }`
- `struct Provenance { label: String, value: serde_json::Value /* the number, so the audit shows it */, method: Option<MethodId>, factor: Option<FactorRef>, quality: Option<DataQuality>, inputs: Vec<Provenance> }` (Serialize, Deserialize, Clone, PartialEq, Debug)
- `struct Traced<T> { value: T, node: Provenance }` with:
  - `fn leaf(value: T, label: impl Into<String>) -> Traced<T>`
  - `fn with_quality(self, q: DataQuality) -> Self`, `fn with_factor(self, f: FactorRef) -> Self`, `fn with_method(self, m: MethodId) -> Self`
  - `fn derived(value: T, label: impl Into<String>, inputs: &[&Provenance]) -> Traced<T>` (clones each input node into `inputs`, in the given order)
- `fn to_json(node: &Provenance) -> String` — `serde_json::to_string_pretty`; plus `impl Serialize for Traced<T: Serialize>` (derive).

- [x] Step 1: Tests: `derived_keeps_input_order` (inputs [a, b] → node.inputs labels ["a","b"]); `trace_matches_golden` — build distance (with quality Primary/Primary) × mass → t·km, × intensity (with `FactorRef{source:"stub", digest:"sha256:00"}`) → emissions, with method `"test-method"`; compare `to_json` to the golden file line-by-line, `UPDATE_GOLDEN=1` rewrites; and the same build run twice gives identical strings.
- [x] Step 2: Implement; generate golden with `UPDATE_GOLDEN=1`, inspect it by eye (structure nested, field order stable), then rerun without.
- [x] Step 3: Commit `feat(trace): Traced<T>, provenance tree, deterministic JSON`.

### Task 5: Great-circle distance (geo)

**Files:** `crates/nautilus-geo/src/lib.rs`.

**Interfaces — Produces:** `fn great_circle(a: &Location, b: &Location) -> Kilometres` (haversine, mean Earth radius `6371.0088` km, IUGG). `pub const EARTH_MEAN_RADIUS_KM: f64`.

- [x] Step 1: Tests: same point → 0; quarter meridian (0,0)→(90,0) = π/2 × R exactly (1e-9 rel); antipodes (0,0)→(0,180) = π × R; symmetry a→b == b→a; independent oracle: (51.4700, −0.4543) LHR → (40.6413, −73.7781) JFK ≈ 5555 km within 0.5 % (published great-circle value, spherical model).
- [x] Step 2: Implement; `cargo test -p nautilus-geo`.
- [x] Step 3: Commit `feat(geo): haversine great-circle distance`.

### Task 6: Core types, trait seams, GWP sets, stubs (Milestone 3a)

**Files:** `crates/nautilus-core/src/{lib.rs, gas.rs, seams.rs, pipeline.rs, stub.rs, error.rs}`; tests inline. Add serde dep.

**Interfaces — Produces:**
- `struct GasVector { co2: f64, ch4: f64, n2o: f64, co2e: f64 }` — grams per unit of the activity it applies to (t·km for TOC, t for HOC); `co2e` is an amount already in CO2e, passed through every GWP set unchanged. `Default`, Serialize.
- `struct EmissionIntensity { ttw: GasVector, wtt: GasVector }`
- `enum Scope { Ttw, Wtt, Wtw }`
- `struct OriginDestination { origin: Location, destination: Location }`; `struct VehicleActivity { payload: Tonnes }`; `#[derive(Default)] struct Ctx {}` (doc: per-calculation inputs arrive here in later milestones).
- Traits exactly as plan 0001 §1, plus HOC (needed for "TCE/TOC/HOC computation"):
  - `TocProvider::intensity(&self, k: &TocKey, c: &Ctx) -> Result<Traced<EmissionIntensity>, CoreError>`
  - `HocProvider::intensity(&self, k: &HocKey, c: &Ctx) -> Result<Traced<EmissionIntensity>, CoreError>`
  - `DistanceModel::distance(&self, od: &OriginDestination, m: Mode) -> Result<Traced<Kilometres>, CoreError>`
  - `AllocationRule::share(&self, c: &Consignment, v: &VehicleActivity) -> Result<Traced<Ratio>, CoreError>`
  - `GwpSet { fn co2e(&self, g: &GasVector) -> f64; fn id(&self) -> &'static str; }`
  - `MethodProfile { toc_provider, hoc_provider, distance_model, allocation, gwp, scope, id -> MethodId }`
- `enum Gwp100 { Ar4, Ar5, Ar6 }` implements `GwpSet`, `Default = Ar6`. CH4/N2O: AR4 25/298, AR5 28/265, AR6 29.8 (fossil CH4)/273. `co2e = co2 + ch4·GWP_CH4 + n2o·GWP_N2O + co2e`.
- `trait ModePipeline { fn mode(&self) -> Mode; fn supports(&self, leg: &Leg) -> bool; fn profiles(&self) -> &[&dyn MethodProfile]; fn compute_leg(&self, leg: &Leg, consignment: &Consignment, p: &dyn MethodProfile, ctx: &Ctx) -> Result<ElementResult, CoreError>; }` — note `consignment` added vs plan 0001 (the leg needs the mass).
- `enum CoreError { Model(ModelError), UnknownToc(TocKey), UnknownHoc(HocKey), NonFinite(&'static str), InvalidShare(f64) }` + `Display`, `Error`, `From<ModelError>`.
- `mod stub`: `StubTocTable(BTreeMap<String, EmissionIntensity>)` (keyed by `TocKey.id`), `StubHocTable(..)`, `GreatCircleDistance` (calls `nautilus_geo::great_circle`, quality Modelled/Secondary), `MassShare` (share = consignment mass / payload; error `InvalidShare` if outside [0,1] or non-finite), `StubProfile` bundling them with `Gwp100::Ar6`, `Scope::Wtw`, id `"stub"`. Stub factors carry `FactorRef { source: "stub", digest: "none" }`.

- [x] Step 1: Tests: `gwp_ar6_values` (1 g CH4 + 1 g N2O + 1 g CO2 → 303.8; oracle IPCC AR6 WG1 Table 7.15); `gwp_vintages_differ` (same CH4 vector: AR4 25, AR5 28, AR6 29.8); `co2e_passthrough` (co2e = 7 → 7 under all three); `stub_unknown_key_names_it` (error Display contains the key id); `mass_share_rejects_over_one` (5 t of 4 t payload → InvalidShare).
- [x] Step 2: Implement; `cargo test -p nautilus-core`.
- [x] Step 3: Commit `feat(core): ISO 14083 trait seams, GWP100 sets, pipeline contract, stubs`.

### Task 7: compute_chain, properties, determinism (Milestone 3b)

**Files:** `crates/nautilus-core/src/compute.rs`; tests `crates/nautilus-core/tests/{compute.rs, properties.rs, golden/chain_result.json}`, small seeded RNG in `crates/nautilus-core/tests/common/mod.rs` (copy the ocean one).

**Interfaces — Consumes:** Tasks 2–6. **Produces:**
- `struct ElementResult { element_id: String, mode: Option<Mode>, ttw: Traced<GramsCO2e>, wtt: Traced<GramsCO2e>, wtw: Traced<GramsCO2e> }`
- `struct ChainResult { method: MethodId, gwp: String, scope: Scope, elements: Vec<ElementResult>, co2e_ttw, co2e_wtt, co2e_wtw: Traced<GramsCO2e>, non_co2_aviation: Option<Traced<GramsCO2e>> }` with `fn headline(&self) -> &Traced<GramsCO2e>` (by `scope`). All Serialize.
- `fn compute_leg(leg: &Leg, c: &Consignment, p: &dyn MethodProfile, ctx: &Ctx) -> Result<ElementResult, CoreError>` — distance: `leg.distance` if `Some` (traced leaf labelled `"supplied distance"` with the leg's `Supplied` quality; for `Inferred` legs the quality is Default/Secondary and the node label carries the rule id), else `p.distance_model()`; activity = mass × distance; ttw = activity × `GramsCO2ePerTonneKm(gwp.co2e(&i.ttw))`, wtt likewise; wtw = ttw + wtt. Error `NonFinite` if any result is not finite.
- `fn compute_hub(h: &HubStay, c: &Consignment, p, ctx) -> Result<ElementResult, CoreError>` — mass × HOC intensity.
- `fn compute_chain(chain: &TransportChain, p: &dyn MethodProfile, ctx: &Ctx) -> Result<ChainResult, CoreError>` — validates the chain first, then elements in order; totals are sequential folds; `non_co2_aviation: None`; every node tagged with `p.id()`.

- [x] Step 1: `tests/compute.rs`: `hand_computed_leg` (10 t, supplied 1000 km, TOC ttw co2 10 g/t·km, wtt co2e 2 → ttw 100 000 g, wtt 20 000, wtw 120 000; exact); `hub_uses_mass_only` (10 t, HOC ttw co2 500 g/t → 5 000 g); `supplied_distance_is_used_verbatim` (supplied 1234.5 km between points ~5555 km apart → activity 1234.5 × mass; trace distance node quality equals the leg's); `invalid_chain_is_rejected_before_compute` (disconnected chain → `CoreError::Model`); `nan_intensity_errors` (stub intensity NaN → `NonFinite`); `chain_result_matches_golden` (LHR→JFK leg without distance + hub stay, AR6, JSON vs golden; computed twice, strings identical).
- [x] Step 2: `tests/properties.rs` (500 seeded cases each): `scope_additivity` (per element and total: wtw == ttw + wtt, exact); `total_is_sum_of_elements` (sequential fold equality, exact); `allocation_shares_sum_to_one` (split a random payload into 1–20 random consignments; Σ MassShare within 1e-12); `monotone_in_distance` and `monotone_in_mass` (larger input → ≥ wtw, strictly > when intensity > 0).
- [x] Step 3: Implement `compute.rs`; generate golden with `UPDATE_GOLDEN=1`, eyeball it, rerun without; full workspace check list from Global Constraints.
- [x] Step 4: Commit `feat(core): compute_chain with scope split, properties and golden trace`.

---

**Out of scope (later milestones):** factorset loading/digests (M4), real profiles, chain inference, Monte Carlo, CLI. `AllocationRule` is defined and tested here but `compute_chain` does not call it yet: with TOC intensities already per t·km, allocation happens when building intensities from vehicle data (ocean/road milestones).
