# Nautilus — Freight Emissions Estimation Engine

> Plan 0001 · Architecture and language choice · 2026-11-04 · Status: proposed · Revision 1 (2026-11-05): added road, parcel, point-to-point chains, per-mode pipelines

## Context

Companies shipping goods internationally need defensible per-shipment greenhouse gas
estimates, and the regulatory ground just shifted under them:

- **Regulation (EU) 2026/1030 ("CountEmissionsEU")** entered force 1 June 2026, with
  obligations applying from ~Dec 2030. It establishes **EN ISO 14083:2023** as the common
  methodology for transport-service emissions, and requires that external calculation
  tools be **certified by an independent conformity assessment body**. Any company
  publishing transport emissions for marketing, procurement, reporting or contractual
  purposes must follow it.
- **Clean Cargo's 2025 release** changed method — from vessel nominal capacity with an
  assumed 70% utilization factor to actual carrier-reported TEU-km — and states its
  values are **not comparable with prior years**.
- **GHG Protocol Scope 3 Phase 1 (Mar 2026)** proposes a 95% coverage rule and
  **disaggregation of results by data type** (primary / secondary / spend-based).

Three consequences drive the whole design:

1. **ISO 14083 is the spine, not one option among many.** Its TCE / TOC / HOC
   decomposition becomes the single canonical internal model. GLEC v3.2, Clean Cargo,
   IATA RP 1678, IMO CII/EEOI and spend-based methods are *pluggable profiles* that feed
   that spine. Treating methodologies as peers instead produces N×N conversion chaos.
2. **A number without provenance is worthless.** Factor data must be versioned, pinned
   per calculation and content-addressed — never compiled in. Every intermediate value
   carries its source and data-quality tier.
3. **Determinism is a feature.** An assessor must replay an old calculation and get the
   identical result years later, against the factor vintage in force at the time.

**Outcome:** a Rust library + CLI that takes a shipment description and returns a
traceable, reproducible point-to-point emissions estimate across air, ocean, road and
parcel legs, with every number attributable to a pinned factor source and a named
methodology.

## Decisions (confirmed)

| Decision | Choice |
| --- | --- |
| Language | Rust core, thin Python sidecar for calibration/validation |
| Delivery | Library / engine + CLI only — no network service in v1 |
| Modes | Air, ocean, **road, parcel** (Revision 1); rail/inland waterway deferred |
| Scope | **Point-to-point**: multi-leg chains from first mile to final delivery |
| Chain input | Caller-supplied legs, with missing legs inferred from origin/destination at a lower data-quality tier (options B + C; B built first) |
| Structure | One isolated pipeline crate per mode; only `nautilus-chain` composes them |
| Rigor | Audit-grade deterministic core; conformance suites & certification artifacts deferred |

### Why Rust (and the honest C++ comparison)

Compile-time unit safety is **not** a Rust-only property — C++ `mp-units` matches or
exceeds Rust's `uom`, and C++ wins outright on numerics (Eigen, Boost.Math, mature
autodiff). The decisive Rust advantages here are specifically the ones that serve
conformity assessment:

- **Reproducible builds**: pinned `rust-toolchain.toml` + committed `Cargo.lock` +
  registry checksums, nearly free. Hard to sustain in C++ without constant discipline.
- **Integrated audit tooling**: `cargo test`/`proptest`/`cargo fuzz`/`cargo audit`/
  `cargo deny` (the last gates factor-data licensing) as one toolchain.
- **Conservative float defaults**: no fast-math, no FMA contraction by default; in C++
  these must be actively suppressed and a dependency's flags can leak.

Rust also keeps WASM and PyO3 surfaces cheap for later without a second engine. If the
team has deep C++ expertise, C++ + `mp-units` + locked Conan deps is a legitimate
alternative — the margin is real but modest.

## File structure

```
Nautilus/
├─ Cargo.toml                 # workspace: shared lints, [profile.release] codegen settings
├─ rust-toolchain.toml        # exact pinned toolchain — reproducibility requirement
├─ Cargo.lock                 # committed (library repo, but determinism outranks convention)
├─ deny.toml                  # cargo-deny: license allowlist + advisory gates
├─ .cargo/config.toml         # fp flags: no fast-math, no fp-contract
│
├─ crates/
│  │  # ---- shared kernel (mode-agnostic) ----
│  ├─ nautilus-units/         # uom newtypes: TonneKm, TeuKm, ChargeableKg, GramsCO2e,
│  │                          #   GramsCO2ePerTonneKm, GwpSet{Ar4,Ar5,Ar6}. Zero deps
│  │                          #   beyond uom. Nothing else may define a physical quantity.
│  ├─ nautilus-model/         # domain types: Shipment, Consignment, TransportChain, Leg,
│  │                          #   Tce, Toc, Hoc, Hub, Stop, Mode, Vessel, FlightSegment,
│  │                          #   Port, Airport. Pure data + validation. No math, no I/O.
│  ├─ nautilus-trace/         # Traced<T>: value + provenance node (source, factorset
│  │                          #   digest, method id, DataQuality). Provenance tree,
│  │                          #   serialization, replay. Used by everything below.
│  ├─ nautilus-factors/       # Factorset loading, pinning, digest verification, license
│  │                          #   metadata. Trait FactorSource. Data lives OUTSIDE the crate.
│  ├─ nautilus-geo/           # Mode-agnostic geometry ONLY: great-circle, coordinate
│  │                          #   types, graph helpers (petgraph). No mode-specific
│  │                          #   routing; each pipeline owns its distance model.
│  ├─ nautilus-core/          # THE ISO 14083 ENGINE + ModePipeline trait. TOC/HOC
│  │                          #   intensity -> TCE emissions -> totals, with distance-
│  │                          #   adjustment factor. Pure, no I/O, network or clock.
│  │
│  │  # ---- one self-contained pipeline per mode (no cross-dependencies) ----
│  ├─ nautilus-ocean/         # sea-route graph w/ canal/strait constraints, TEU-km
│  │                          #   allocation, profiles: clean_cargo/, glec_ocean/, imo_cii/
│  ├─ nautilus-air/           # great-circle + detour, IATA chargeable weight, belly-cargo
│  │                          #   allocation, profile iata_rp1678/, separate non-CO2 line
│  ├─ nautilus-road/          # pinned road-network routing, vehicle class + load factor +
│  │                          #   empty running, energy carriers, profile glec_road/
│  ├─ nautilus-parcel/        # multi-stop last-mile routes, parcel/stop allocation, failed
│  │                          #   delivery, sorting-hub HOC, profile glec_parcel/
│  │
│  │  # ---- composition and edges ----
│  ├─ nautilus-chain/         # multi-leg orchestration: registry of ModePipelines,
│  │                          #   caller-supplied legs (B) + origin/destination inference
│  │                          #   (C), per-leg + chain totals. ONLY crate aware of >1 mode.
│  ├─ nautilus-spend/         # spend-based fallback method (cross-mode, lowest tier)
│  ├─ nautilus-uncertainty/   # Monte Carlo (rayon, seeded + DETERMINISTIC reduction),
│  │                          #   analytic/interval propagation, pedigree-matrix scoring.
│  ├─ nautilus-io/            # CSV/JSON/Parquet ingest. THE untrusted-input boundary —
│  │                          #   all fuzzing targets live here.
│  └─ nautilus-cli/           # `nautilus` binary: calc, batch, restate, trace, factorset.
│
├─ factorsets/                # Versioned factor data releases, content-addressed.
│  ├─ README.md               #   licensing + redistribution constraints per source
│  └─ <source>/<vintage>/     #   manifest.toml (publisher, vintage, license, method
│                             #   notes, checksum) + factors.parquet
│
├─ conformance/               # Golden vectors: ISO 14083 worked examples, GLEC cases,
│                             #   known-answer tests. Light in v1, expandable.
├─ research/                  # Python sidecar (uv): calls the SAME Rust engine via PyO3.
│                             #   Distribution fitting, carrier-factor calibration,
│                             #   Monte Carlo cross-validation. Never reimplements math.
├─ docs/
│  ├─ methodology/            #   per-method notes — a regulatory deliverable, not README fluff
│  └─ adr/                    #   architecture decision records (incl. the Rust/C++ call)
├─ plans/                     # these planning documents
└─ schemas/                   # JSON Schema for shipment input + result output: the
                              #   stable external contract, independent of Rust types.
```

Dependency graph is strictly acyclic, kernel at the bottom:

```
units -> model -> trace -> {factors, geo} -> core -> {ocean | air | road | parcel} -> chain -> {uncertainty, io} -> cli
                                                       (parallel, mutually independent)
```

CI-enforced rules:
- `nautilus-core` must never depend on `nautilus-io`.
- **Mode isolation:** `ocean`, `air`, `road` and `parcel` must not depend on each other.
  Only `nautilus-chain` may depend on more than one mode crate.
- Mode crates must not depend on `chain`, `uncertainty`, `io` or `cli`.

## Core design

### 1. The ISO 14083 spine with trait seams

A methodology is **not** a code path — it's a bundle of four strategies plus scope:

```rust
pub trait TocProvider   { fn intensity(&self, k: &TocKey, c: &Ctx) -> Result<Traced<EmissionIntensity>>; }
pub trait DistanceModel { fn distance(&self, od: &OriginDestination, m: Mode) -> Result<Traced<Distance>>; }
pub trait AllocationRule{ fn share(&self, c: &Consignment, v: &VehicleActivity) -> Result<Traced<Ratio>>; }
pub trait GwpSet        { fn co2e(&self, gases: &GasVector) -> GramsCO2e; }

pub trait MethodProfile {
    fn toc_provider(&self) -> &dyn TocProvider;
    fn distance_model(&self) -> &dyn DistanceModel;
    fn allocation(&self) -> &dyn AllocationRule;
    fn gwp(&self) -> &dyn GwpSet;
    fn scope(&self) -> Scope;          // Ttw | Wtt | Wtw
    fn id(&self) -> MethodId;          // recorded in the trace
}

pub fn compute_chain(chain: &TransportChain, p: &dyn MethodProfile) -> Result<ChainResult>;
```

Adding GLEC v3.2 or SmartWay later means a new `MethodProfile` impl — zero engine change.

### 2. `Traced<T>` makes the audit trail structural, not bolted on

Every intermediate is `Traced<T>` = value + provenance node. The audit trace is a
by-product of computing, so it cannot drift from the result. Each node records factor
source, factorset digest, method id, and `DataQuality { tier, source_kind }` — satisfying
both ISO 14083's data tiers and GHG Protocol Phase 1's primary/secondary/spend
disaggregation. **This is the single most important decision in the design.**

### 3. Report non-CO2 aviation effects separately — never folded in

`ChainResult` exposes `co2e_ttw`, `co2e_wtt`, `co2e_wtw` as distinct fields, plus
`non_co2_aviation: Option<Traced<GramsCO2e>>` recording the multiplier basis. Radiative
forcing multipliers for contrails/AIC are scientifically contested; silently folding them
into a CO2e headline makes results non-comparable and unauditable.

### 4. Determinism is engineered, not assumed

- `f64` throughout; no `f32`. No fast-math, no fp-contraction.
- **Rayon reductions over floats are non-associative and therefore non-deterministic.**
  Monte Carlo and batch aggregation must use a fixed-order fold (sort by TCE id) or
  compensated summation — not a naive `par_iter().sum()`. This is the easiest way to
  silently lose reproducibility.
- Seeded RNG, seed recorded in the trace.
- Rounding happens only at the presentation boundary, never mid-calculation.
- GWP vintage (AR6 GWP100 default; AR4/AR5 selectable) is a pinned input, not a constant.

### 5. Factorsets are versioned external data

Clean Cargo's 2025 break is the motivating case: the same trade lane has
method-incompatible values across vintages. Every result records the factorset digest it
used. Note some sources (Clean Cargo, ecoinvent) carry redistribution restrictions, so
`factorsets/` holds open data plus loaders for customer-licensed data — `deny.toml` and
the manifest `license` field keep this honest.

### 6. One pipeline per mode, sharing only the spine

Each mode is a self-contained pipeline crate that owns everything mode-specific: its
distance model, allocation rules, method profiles, factor loaders and validation. Nothing
mode-specific lives in a shared crate, and **mode crates may not depend on each other**
(enforced in CI). What they share is the ISO 14083 spine in `nautilus-core`.

```rust
pub trait ModePipeline {
    fn mode(&self) -> Mode;                              // Air | Ocean | Road | Parcel
    fn supports(&self, leg: &Leg) -> bool;
    fn profiles(&self) -> &[&dyn MethodProfile];         // the 4-strategy bundle (section 1)
    fn compute_leg(&self, leg: &Leg, p: &dyn MethodProfile, ctx: &Ctx)
        -> Result<LegResult>;                            // Traced, scope-split, per-leg
}
```

Why separate pipelines rather than one engine with mode switches: the modes differ in
kind, not just factors. Ocean is route-graph + trade-lane TEU-km; air is chargeable weight
+ a separate non-CO2 line; road is vehicle class + load factor + routing; parcel adds
shared multi-stop vehicles and hubs. A single engine with `match mode` branches couples
them, so a change to parcel allocation could silently perturb ocean results. Separate
crates give isolated tests, independent factor vintages and per-mode methodology docs.

### 7. Chain assembly: point-to-point across modes

`nautilus-chain` is the only crate that knows about more than one mode. It holds a
registry of `ModePipeline`s and turns a shipment into a `TransportChain` of `Leg`s.

- **Caller-supplied legs (option B)** are used exactly as given and tagged with the
  data-quality tier the caller declares.
- **Inferred legs (option C)** are filled in from origin/destination when the caller omits
  them: mode selection, hub/port assignment and first/last-mile legs. Inferred legs are
  always tagged with a lower data-quality tier and an `Inferred { rule_id }` provenance
  node, so an assessor can tell a measurement from an assumption.
- The result carries a **per-leg breakdown and a chain total**, disaggregated by mode and
  by data type (primary / secondary / spend-based) per GHG Protocol Phase 1.
- Hub (HOC) emissions are attributed to the hub's own node in the chain, not smeared
  into adjacent legs.

### 8. Road and parcel specifics

- **Road distance must be deterministic.** No live routing API. Routing runs offline over
  a pinned road-network snapshot stored as a factorset, with a fixed tie-break rule, so
  replaying an old calculation yields the same distance. Road is also where the
  great-circle shortcut is not defensible.
- **Parcel is shared-vehicle, multi-stop.** Emissions are allocated per parcel from route
  emissions using stops, parcels per stop and load factor, plus an explicit failed-delivery
  and return term. Hub handling comes from HOC factors.
- **Energy carriers.** Road and parcel include BEV and other non-diesel carriers, so the
  TOC factor key includes energy carrier and WTT/TTW scope handling follows the grid or
  fuel pathway in the pinned factorset.


## Implementation milestones

Each mode is built as an independent pipeline against the shared spine, so milestones
4-7 can proceed in parallel once milestone 3 lands.

1. **Workspace skeleton + determinism harness.** Workspace, pinned toolchain, `deny.toml`,
   fp config, CI with the acyclic-dependency check **and the mode-isolation check** (no
   mode crate may depend on another). `nautilus-units` complete with compile-fail tests
   proving unit mismatches don't build.
2. **Model + trace.** `nautilus-model` domain types with validation (including `Leg`,
   `Hub`, `Stop`, `ParcelConsignment`); `Traced<T>` and provenance serialization. Snapshot
   tests (`insta`) on trace output.
3. **Core engine + pipeline contract.** `nautilus-core` ISO 14083 TCE/TOC/HOC computation
   against the trait seams, the `ModePipeline` trait, and stub providers. Property tests:
   scope additivity (WTT+TTW=WTW), allocation shares sum to 1, monotonicity in distance
   and mass.
4. **Ocean pipeline.** `nautilus-factors` loading/pinning/digests; `nautilus-ocean` with
   the Clean Cargo trade-lane profile, sea-route graph with canal/strait constraints, and
   the vintage-aware distance correction read from manifest metadata (not hardcoded).
5. **Air pipeline.** `nautilus-air`: IATA RP 1678 profile, chargeable weight (volumetric
   divisor), belly-cargo allocation per RP 1726, great-circle + detour factors, separate
   non-CO2 line.
6. **Road pipeline.** `nautilus-road`: GLEC road profile (vehicle class, fuel/energy
   carrier incl. BEV, load factor, empty running), pinned road-network distance model
   with a documented offline routing algorithm, mass- and volume-based allocation.
7. **Parcel pipeline.** `nautilus-parcel`: first real **HOC** implementation (sorting
   hubs), multi-stop last-mile routes, parcel/stop-based allocation, failed-delivery and
   return handling, vehicle types including electric vans and cargo bikes.
8. **Chain assembly.** `nautilus-chain`: multi-leg orchestration, caller-supplied legs
   (option B) first, then origin/destination inference for missing legs (option C) with
   inferred legs tagged at a lower data-quality tier. Per-leg and total results,
   disaggregated by mode and data type.
9. **Uncertainty.** Monte Carlo with deterministic reduction; pedigree-matrix data-quality
   scoring rolled up from `Traced` nodes.
10. **I/O + CLI.** CSV/JSON/Parquet ingest with fuzz targets; `nautilus calc|batch|trace`.
11. **Origin/destination inference hardening.** Default mode-selection and hub-assignment
    rules, sensitivity reporting on inferred legs (depends on the inferred-leg open item).
12. **Python sidecar.** PyO3 module + `uv` project; validate Rust Monte Carlo against
    scipy/statsmodels on the same inputs.

Deferred by the "light edges" choice: full ISO 14083 conformance suite, certification
artifacts, formal methodology documents, rail/inland-waterway profiles, network service,
WASM build. Road, parcel and HOC are **no longer deferred** (see Revision 1). The pipeline
contract and the `Hoc` type exist from milestone 3 so deferred modes need no
restructuring.

## Verification

```bash
cargo test --workspace                     # unit, property, snapshot, compile-fail
cargo test -p nautilus-units --test compile_fail   # wrong units MUST fail to build
cargo deny check                           # factor-data licenses + advisories
cargo fuzz run ingest_csv -- -runs=100000  # untrusted-input boundary

# Determinism: identical input + pinned factorset ⇒ byte-identical result & trace
cargo run -p nautilus-cli -- calc --shipment conformance/cases/ocean_basic.json \
  --factorset clean_cargo@2024 --trace out1.json
cargo run -p nautilus-cli -- calc --shipment conformance/cases/ocean_basic.json \
  --factorset clean_cargo@2024 --trace out2.json
diff out1.json out2.json                   # must be empty

# Vintage sensitivity: same lane across factorset vintages must differ AND
# each result must name the digest it used
cargo run -p nautilus-cli -- calc --shipment conformance/cases/ocean_basic.json \
  --factorset clean_cargo@2025 --trace out3.json

# Monte Carlo reproducibility under parallelism
cargo run -p nautilus-cli -- calc --shipment conformance/cases/air_basic.json \
  --monte-carlo 10000 --seed 42 > mc1.json
RAYON_NUM_THREADS=1 cargo run -p nautilus-cli -- calc \
  --shipment conformance/cases/air_basic.json --monte-carlo 10000 --seed 42 > mc2.json
diff mc1.json mc2.json                     # must be empty — catches non-assoc. reduction

# Mode isolation: no mode crate may depend on another (CI check, also runnable locally)
cargo tree -p nautilus-road --edges normal | grep -E "nautilus-(air|ocean|parcel)" && exit 1

# Point-to-point: supplied legs vs inferred legs must both trace, inferred ones tagged
cargo run -p nautilus-cli -- calc --shipment conformance/cases/p2p_factory_to_door.json \
  --trace p2p.json                          # legs[].provenance shows Supplied | Inferred

# Road determinism: pinned road-network snapshot => identical distance on replay
```

Hand-verify milestones 4-7 against a published worked example (GLEC Framework or the
Clean Cargo report) and record the expected values in `conformance/cases/` as golden
vectors.

## Open items

- **Factor data licensing** must be resolved before shipping: Clean Cargo trade-lane
  factors and IATA CO2 Connect data are not freely redistributable. Confirm which sources
  you can license or require customers to supply.
- The CountEmissionsEU **tool-certification** requirement applies to software used by
  transport operators. Worth confirming against the regulation text whether Nautilus as a
  library embedded in a customer's system is in scope, since it shapes how much of the
  deferred conformance work eventually becomes mandatory.
- GHG Protocol Scope 3 **Phase 2** may change Category 4 boundaries; no publication date
  confirmed. The `MethodProfile` seam is what absorbs that.
- GLEC version history is unconfirmed: secondary sources disagree between v3.1 (Oct 2024)
  and v3.2 (Oct 2025). Verify against Smart Freight Centre before pinning a version in
  `docs/methodology/`.

- **Road routing data and licensing.** Deterministic road distance needs a pinned
  road-network snapshot (e.g. an OpenStreetMap extract, ODbL) held as a content-addressed
  factorset. Confirm ODbL share-alike implications for results, and snapshot size/refresh
  cadence.
- **Parcel data availability.** Parcel carrier primary data (parcels per stop, stops per
  route, load factor, failed-delivery rate) is rarely public. Decide which default
  profiles ship (GLEC parcel defaults) versus which carriers must supply.
- **Inferred-leg policy (option C).** Mode selection and hub assignment when the caller
  gives only origin/destination are assumptions, not measurements. Agree the default
  rules and the data-quality tier they receive before milestone 11.

## Sources

- [Regulation (EU) 2026/1030 (EUR-Lex)](https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX%3A32026R1030)
  · [ETP Logistics analysis](https://www.etp-logistics.eu/countemissionseu-implications-of-regulation-eu-2026-1030-for-transport-and-logistics/)
- [ISO 14083:2023 summary (ECTA)](https://ecta.com/wp-content/uploads/2023/08/Summary-of-ISO14083.pdf)
  · [GLEC Framework 3.0](https://www.etp-logistics.eu/wp-content/uploads/2023/10/3rd-Part-GLEC-Framework-3.0.pdf)
- [Clean Cargo 2024 Global Ocean Container Emissions Report](https://smart-freight-centre-media.s3.amazonaws.com/documents/Clean_Cargo_-_2024_Global_Ocean_Container_Emissions_Report_120625.pdf)
- [IATA RP 1678 cargo CO2](https://www.iata.org/contentassets/34f5341668f14157ac55896f364e3451/cargo-co2-rp1678.pdf)
  · [IATA RP 1726 passenger CO2](https://www.iata.org/contentassets/9ddfef0009544c378236a2d2e1447aab/iata-rp-1726_passenger-co2.pdf)
- [GHG Protocol Scope 3 Phase 1 Progress Update (Mar 2026)](https://ghgprotocol.org/sites/default/files/2026-03/S3-Phase1ProgressUpdate-20260331.pdf)
