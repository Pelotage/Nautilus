

> Plan 0004 · 2026-11-29 · Status: done (fb18c81..HEAD) · Branch `milestone-4-ocean-pipeline`
> Executed via director → implementer → tester. Steps use checkbox (`- [x]`) syntax.

**Goal:** A container leg from port A to port B gets a traced, reproducible WTW/TTW/WTT result from a pinned Clean Cargo trade-lane factorset and a shortest-feasible sea distance (SFD) over the MARNET network, with canal/strait passages explicitly open or closed.

**Architecture:** `nautilus-factors` loads a factorset directory (TOML manifest + CSV), verifies SHA-256 file digests and an optional pinned factorset digest, and exposes the manifest metadata. `nautilus-geo` gains a generic weighted graph with deterministic Dijkstra. `nautilus-ocean` builds the sea-route graph from a converted MARNET factorset, computes SFD under a `PassagePolicy`, and provides a Clean Cargo `MethodProfile` plus `OceanPipeline: ModePipeline` that reuse `nautilus_core::compute_leg` unchanged. The TOC provider converts g CO2e/TEU-km to g CO2e/t-km with a traced tonnes-per-TEU assumption and applies the distance adjustment factor read from the manifest.

**Tech Stack:** Rust 1.99. New crates: `toml` (manifest), `sha2` (digests). CSV parsed by hand (tiny tables). Converter tool in Python 3 stdlib.

**Spec:** `plans/0001-engine-architecture.md` milestone 4 and §4–§6; `research/reports/Ocean freight emission drivers.md` sections on Clean Cargo vs GLEC reconciliation (lines ~55–75), distance basis/DAF (~154–166) and the double-counting guard table (~285–300).

## Decisions (user, 2026-11-29)

- Factors: ~~Clean Cargo 2025 public report~~ (PDF unreachable, 403 for user too) → **GLEC Framework v3.1 Tables 14–15** (Clean Cargo trade lanes, reporting year 2023; 38 lanes × dry/reefer; WTT/TTW/WTW split; 70 % load factor; end-user values include +15 % DAF; AR6 GWP100). Reuse: "may be reproduced in whole or in part … without special permission … provided acknowledgement of the source is made"; not for resale/commercial use. Decided by user 2026-11-29.
- Routes: Eurostat MARNET as bundled by searoute-py (`marnet_searoute.geojson`, EUPL-1.2), converted and committed.
- Format: `manifest.toml` + `*.csv`, SHA-256. Update `factorsets/README.md` (it still says Parquet).

## Facts established during research

- MARNET geojson: 4 110 features (4 109 LineString + 1 empty MultiLineString), 19 974 vertices, 3 004 distinct line endpoints. Property `passage` on 26 features with 14 values: `suez, panama, babalmandab, malacca, sunda, gibraltar, bosporus, dardanelles, ormuz, south_africa, chili, bering, northwest, don-volga`. Lines are split at ±180° (26 endpoints lie on ±180); some longitudes reach 190.85 and must be wrapped. No length property.
- Clean Cargo's intensities are per **actual** sailed km; converting to per-SFD-km multiplies by the DAF (1.15). The 2025 report uses actual TEU-km utilisation (older vintages: 70 % assumption; 1.20 restatement factor). Values are WTW CO2e. Report PDF not yet read (fetch blocked; see Task 6).
- GLEC default mass per TEU: 10 t (6 light / 14.5 heavy).
- Oracle SFDs: Shanghai–Rotterdam ≈ 10 525–10 600 nm via Suez, ≈ 13 800–13 843 nm via the Cape (Shipping Australia 2024 review; Port Economics, Management and Policy).

## Global Constraints

Everything in plan 0003's Global Constraints, plus:
- Factor and network data load only through `nautilus-factors`; no data path is hard-coded in library code (tests may use `CARGO_MANIFEST_DIR`).
- Every result trace names the factorset digest it used (`FactorRef.digest = "sha256:<hex>"`).
- No coefficient that lives in a manifest (DAF, utilisation basis, GWP basis) is hard-coded.

## Review Focus

1. Tampered or edited factor file → load fails with the file name and both digests. → Task 1 `tampered_file_is_rejected`.
2. Port far from the network (inland or snapped across land) → snap distance reported in the trace, error above a cap (100 km). → Task 4 `far_port_errors`.
3. All passages closed between two basins (e.g. close Suez and South Africa for Asia–Europe) → `NoRoute` error, not an infinite or zero distance. → Task 4 `no_route_errors`.
4. Route across the Pacific must cross the antimeridian, not go round the world. → Task 4 `pacific_crosses_antimeridian`.
5. DAF applied exactly once: lane factor × DAF on SFD activity, never on a caller-supplied distance flagged as actual. → Task 5 `daf_applied_once`.

---

### Task 1: nautilus-factors — manifest, CSV, digests, pinning

**Files:** `crates/nautilus-factors/src/{lib.rs, manifest.rs, table.rs, digest.rs, error.rs}`; fixture `crates/nautilus-factors/tests/fixtures/demo/1/{manifest.toml, factors.csv}`; test `crates/nautilus-factors/tests/load.rs`. Root `Cargo.toml` workspace deps `toml = "0.9"` (or `1`, whichever is cached and builds), `sha2 = "0.10"`. Update `factorsets/README.md` (layout, TOML + CSV, digest rule).

**Interfaces — Produces:**
- `struct Manifest { id: String, publisher: String, vintage: u16, license: String, redistributable: Redistributable, source_url: String, notes: String, metadata: BTreeMap<String, String> /* all values as strings */, files: BTreeMap<String, String> /* file name → "sha256:<hex>" */ }`; `enum Redistributable { Yes, No, Unconfirmed }` (serde lowercase).
- `struct Table { header: Vec<String>, rows: Vec<Vec<String>> }` with `fn column(&self, name: &str) -> Result<usize, FactorError>` and `fn parse_csv(text: &str, file: &str) -> Result<Table, FactorError>` (comma-separated; trims trailing `\r`; skips empty lines and lines starting `#`; rejects `"` with `UnsupportedCsv { file, line }`; every row must have header length → `RaggedRow { file, line }`).
- `fn sha256_hex(bytes: &[u8]) -> String` (`"sha256:"` + lowercase hex).
- `struct Factorset { manifest: Manifest, digest: String, tables: BTreeMap<String, Table> }` with `fn load(dir: &Path) -> Result<Factorset, FactorError>`, `fn load_pinned(dir: &Path, expected_digest: &str) -> Result<Factorset, FactorError>`, `fn table(&self, file: &str) -> Result<&Table, FactorError>`, `fn meta(&self, key: &str) -> Result<&str, FactorError>`, `fn factor_ref(&self) -> nautilus_trace::FactorRef` (`source = manifest.id`, `digest = self.digest`).
- Digest rule: each `files` entry is checked against the file's bytes; factorset `digest = sha256_hex(manifest.toml bytes)` — the manifest names every file digest, so this addresses the whole set.
- `enum FactorError { Io { path: String, msg: String }, Manifest(String), DigestMismatch { file: String, expected: String, actual: String }, PinMismatch { expected: String, actual: String }, MissingTable(String), MissingColumn { file: String, column: String }, MissingMeta(String), UnsupportedCsv { file: String, line: usize }, RaggedRow { file: String, line: usize }, BadNumber { file: String, line: usize, column: String } }` + Display + Error.
- `fn parse_f64(table: &Table, row: usize, col: usize, file: &str) -> Result<f64, FactorError>` (finite only).

- [x] Tests: `sha256_known_vector` (`"abc"` → `sha256:ba7816bf…15ad`, FIPS 180-2 example); `loads_fixture` (rows, columns, meta, digest equals sha256 of the manifest bytes); `tampered_file_is_rejected` (copy fixture to a temp dir under `target/`, append a byte to the CSV → `DigestMismatch` naming `factors.csv`); `pin_mismatch_is_rejected`; `quoted_csv_rejected`; `ragged_row_rejected`; `missing_column_named`.
- [x] README documents regenerating a file digest with `sha256sum <file>`.
- [x] Commit `feat(factors): TOML+CSV factorsets with SHA-256 digests and pinning`.

### Task 2: nautilus-geo — weighted graph and deterministic Dijkstra

**Files:** `crates/nautilus-geo/src/graph.rs` (re-export).

**Interfaces — Produces:**
- `struct Graph { /* adjacency: Vec<Vec<(usize /*to*/, f64 /*km*/, u32 /*edge tag*/)>> */ }` with `fn new(n_nodes: usize) -> Self`, `fn add_undirected(&mut self, a: usize, b: usize, km: f64, tag: u32)`, `fn len(&self) -> usize`.
- `fn shortest_path(&self, from: usize, to: usize, allowed: impl Fn(u32) -> bool) -> Option<Path>`; `struct Path { km: f64, nodes: Vec<usize>, tags: Vec<u32> /* tag of each edge used */ }`.
- Determinism: heap ordered by `(dist.total_cmp, node id)`; on equal tentative distance keep the smaller predecessor id. Edges whose tag fails `allowed` are skipped.

- [x] Tests: hand graph (5 nodes, two routes) picks the shorter; closing a tag forces the longer; disconnected → None; `from == to` → km 0, nodes [from]; tie between two equal routes always returns the same path (run 100×).
- [x] Commit `feat(geo): weighted graph with deterministic Dijkstra`.

### Task 3: MARNET converter and committed network factorset

**Files:** `tools/marnet/convert.py`; output `factorsets/marnet/searoute-py-<upstream short commit or download date>/{manifest.toml, nodes.csv, edges.csv}`; `factorsets/README.md` table row.

Converter (stdlib, `python3 -I tools/marnet/convert.py <in.geojson> <out_dir> --source-url <url>`):
- Wrap longitudes to (-180, 180]; treat −180 as 180 so split lines join. Round coordinates to 1e-6°.
- Nodes = distinct vertices, sorted by (lat, lon), ids 0..n. Edges = consecutive vertices of each LineString, undirected, deduplicated (min id first, keep the first passage tag seen — report conflicts), zero-length edges dropped, length = haversine with R = 6371.0088 km (must match `nautilus_geo::EARTH_MEAN_RADIUS_KM`), written with 6 decimals.
- `nodes.csv`: `id,lat,lon`; `edges.csv`: `a,b,km,passage` (passage empty when none). Manifest: id `marnet-searoute-py`, publisher `Eurostat (MARNET) via searoute-py`, license `EUPL-1.2`, `redistributable = "yes"`, source_url, notes (origin: ORNL Global Shipping Lane Network 2000 + Eurostat AIS additions), `metadata.upstream_sha256`, `metadata.distance_unit = "km"`, `files` digests.
- Prints a summary: nodes, edges, connected components and their sizes, per-passage edge counts. Deterministic: running twice gives byte-identical files.

- [x] Run it on the downloaded file (director provides the path; the download lives in the scratchpad, not the repo). Report the summary. Expect one giant component; list small components (they are dropped only if the ocean loader needs it — decide from the summary).
- [x] Run twice, `cmp` the outputs.
- [x] Commit `data(marnet): converted MARNET sea network factorset + converter`.

### Task 4: nautilus-ocean — sea-route graph and SFD

**Files:** `crates/nautilus-ocean/src/route/{mod.rs, passage.rs}`; tests `crates/nautilus-ocean/tests/route.rs`.

**Interfaces — Produces:**
- `enum Passage { Suez, Panama, BabAlMandab, Malacca, Sunda, Gibraltar, Bosporus, Dardanelles, Ormuz, SouthAfrica, Chili, Bering, Northwest, DonVolga }` with `fn from_tag(&str) -> Option<Passage>` (exact MARNET strings) and `fn tag(self) -> &'static str`.
- `struct PassagePolicy { closed: BTreeSet<Passage> }`; `Default` closes `Northwest`, `Bering`, `DonVolga` (not container routes); `fn closing(mut self, p: Passage) -> Self`.
- `struct SeaRouteGraph` with `fn from_factorset(fs: &Factorset) -> Result<Self, OceanRouteError>`, `fn sfd(&self, from: &Location, to: &Location, policy: &PassagePolicy) -> Result<Traced<Kilometres>, OceanRouteError>`.
- SFD = great-circle(from → nearest node) + graph path + great-circle(nearest node → to). Nearest node by `nautilus_geo::great_circle`, linear scan, tie → lower id. Snap > `MAX_SNAP_KM = 100.0` → `SnapTooFar { location_id, km }`. Trace node label `"sea distance (SFD)"`, quality Modelled/Secondary, factor = network `factor_ref()`, inputs: leaves `"snap origin"`, `"network path"` (label lists passages used, e.g. `"network path via suez, babalmandab"`), `"snap destination"`; closed passages listed in the path node label too (`"closed: northwest, bering, don-volga"`).
- `enum OceanRouteError { Factors(FactorError), SnapTooFar { location_id: String, km: f64 }, NoRoute { from: String, to: String }, BadNetwork(String) }`.
- `struct SfdDistance { graph: SeaRouteGraph, policy: PassagePolicy }` implementing `nautilus_core::DistanceModel` (maps errors into `CoreError` — add `CoreError::Distance(String)` in core if no existing variant fits; that is the only core change allowed).

- [x] Tests (load the committed MARNET factorset): `shanghai_rotterdam_via_suez` (31.23 N 121.50 E → 51.95 N 4.05 E; 10 525–10 600 nm ±3 % → km range; passages include suez); `shanghai_rotterdam_via_cape` (close Suez → 13 800–13 843 nm ±3 %, passages include south_africa); `cape_over_suez_ratio` within 1.31 ± 0.05; `pacific_crosses_antimeridian` (Yokohama 35.44 N 139.64 E → Los Angeles 33.74 N 118.26 W: SFD < 1.15 × great-circle); `panama_shortens_asia_us_east` (Shanghai → New York 40.67 N 74.04 W: closing Panama increases SFD); `no_route_errors` (close Suez and SouthAfrica, Shanghai → Rotterdam: Chili/Magellan or Panama may still connect — close Panama and Chili too → `NoRoute`); `far_port_errors` (Denver → `SnapTooFar`); `sfd_is_deterministic` (same call twice, identical trace JSON); `symmetric_within_snap` (A→B vs B→A within 1e-6 relative).
- [x] Commit `feat(ocean): MARNET sea-route graph, passages and SFD`.

### Task 5: Trade-lane profile and OceanPipeline

**Files:** `crates/nautilus-ocean/src/trade_lane.rs`, `crates/nautilus-ocean/src/pipeline.rs`; fixture factorset `crates/nautilus-ocean/tests/fixtures/trade-lane-demo/1/` (synthetic lanes, NOT real values); test `crates/nautilus-ocean/tests/trade_lane.rs`.

Factorset contract (also used by Task 6's real data):
- `lanes.csv`: `lane_id,lane_name,cargo,wtw_g_per_teu_km,ttw_g_per_teu_km,wtt_g_per_teu_km` — `cargo` ∈ {`dry`, `reefer`}; TTW/WTT may be empty if the source only publishes WTW (then `metadata.wtt_share_of_wtw` must exist and the split is traced as derived).
- Manifest metadata keys (all required): `unit = "gCO2e/TEU-km"`, `scope = "wtw"`, `distance_basis = "actual"|"sfd"`, `daf` (e.g. `"1.15"`), `utilisation_basis = "actual"|"70pct"`, `gwp_basis` (e.g. `"AR5"`), `passage_mix` (free text, e.g. Cape share in data year).

**Interfaces — Produces:**
- `struct TradeLaneToc { fs: Factorset, tonnes_per_teu: f64 }` implementing `TocProvider`: key id `"<lane_id>/<cargo>"`; intensity per t·km = (g/TEU-km × daf_if_actual_basis) ÷ tonnes_per_teu, placed in `GasVector.co2e` (already CO2e, passes through every GWP set). Trace: leaf `"lane factor <lane_id>/<cargo>"` (factor ref = factorset digest, quality Default/Secondary), leaves `"distance adjustment factor"` (value daf, or 1.0 when basis is sfd) and `"tonnes per TEU"` (quality Default/Secondary, label notes "GLEC default" when 10.0), derived `"TOC intensity per t-km"`.
- `struct TradeLaneProfile { toc: TradeLaneToc, hoc: nautilus_core::stub::StubHocTable /* empty: Clean Cargo has no hub factors */, distance: SfdDistance, gwp: Gwp100 }` implementing `MethodProfile` with `scope = Wtw`, id = the lane factorset `manifest.id`. `fn new(lanes: Factorset, network: Factorset, policy: PassagePolicy) -> Result<Self, OceanError>`; `DEFAULT_TONNES_PER_TEU = 10.0` (doc: GLEC default, research report line ~141).
- `struct OceanPipeline { profiles: Vec<TradeLaneProfile> }` implementing `ModePipeline`: `mode = Ocean`, `supports(leg) = leg.mode == Ocean`, `compute_leg` = `nautilus_core::compute_leg` (no re-implementation).
- Guard: a supplied leg distance is taken as SFD (doc comment); `distance_basis = "actual"` with `daf` missing → error at load.

- [x] Tests with the synthetic fixture (oracle: hand arithmetic): `lane_intensity_conversion` (60 g/TEU-km, daf 1.15, 10 t/TEU → 6.9 g/t-km exact); `daf_applied_once` (basis `sfd` → factor 1.0; leg with supplied 1000 km, 20 t → 20 × 1000 × 6.0 = 120 000 g WTW); `wtw_split_when_only_wtw` (wtt_share 0.15 → ttw + wtt == wtw, wtt = 15 %); `unknown_lane_errors`; `result_names_factorset_digest` (walk trace: a node's factor digest equals `fs.digest`); `ocean_chain_golden` (Shanghai → Rotterdam leg, no distance, synthetic lane, default policy; JSON golden, run twice identical).
- [x] Commit `feat(ocean): Clean Cargo trade-lane profile and OceanPipeline`.

### Task 6: GLEC v3.1 container trade-lane factorset (data)

Source: GLEC Framework v3.1 (Smart Freight Centre, Oct 2024), Tables 14 (p. 109) and 15 (p. 110), https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf. Text decoded via the PDF's ToUnicode CMaps (director, scratchpad `pdftext/glec_table.txt`).

- [x] Director transcribes `factorsets/glec/v3.1-container/lanes.csv`: end-user WTT/TTW/WTW per lane × dry/reefer (one lane, "Other", has no published values — omit it); lane ids slugged from names.
- [x] Manifest: id `glec-v3.1-container`, vintage 2024, license `GLEC Framework v3.1 © Smart Freight Centre 2024 — reproduction with acknowledgement, non-commercial`, `redistributable = "yes"` (with that condition in `notes`), `metadata`: unit gCO2e/TEU-km, scope wtw, `distance_basis = "sfd"`, `daf = "1.15"` (already included in end-user values), `utilisation_basis = "70pct"`, `gwp_basis = "AR6"`, `data_year = "2023"` (Clean Cargo reporting year), `passage_mix` (not stated in source).
- [x] Test `glec_v31_spot_values`: industry average dry WTW 72.7 = WTT 11.0 + TTW 61.7, reefer 148.0; Asia–North Europe dry WTW 44.1 (oracle: GLEC v3.1 Table 14; 72.7 and 44.1 also quoted in the research report). Loaded via `load_pinned`. Plus every row: |WTT + TTW − WTW| ≤ 0.1 (published rounding).
- [x] README table row. Commit `data(glec): v3.1 container trade-lane factors`.

---

**Out of scope:** lane inference from port pairs (milestone 11), per-consignment TEU counts, GLEC non-container profile, reefer plug energy, transshipment HOCs, CLI conformance case `conformance/cases/ocean_basic.json` (needs milestone 10 CLI; Task 5's golden stands in), dated passage tables (the policy is a pipeline input for now).
