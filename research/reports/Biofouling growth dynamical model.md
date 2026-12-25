# Model fouling as exposure clocks with partial resets

Modelling ship fouling as a dynamical system is the right approach, and the published work already points toward the design. In that design the hull and propeller have separate states. Growth runs on exposure-weighted time rather than calendar time. Cleaning and dry-docking appear as jumps in the state. The strongest published model, Uzun et al. (2019), drives fouling with cumulative idle days weighted by sea temperature. On one tanker it cut the power-prediction error from **14.7% to 2.7%**. GloFouling 2022 built on it with separate propeller states and partial resets. Ward et al. (2026) schedule cleanings on a cumulative fouling vector that resets to zero.

Your initial idea needs five corrections:

- **Resets go to a floor, not to zero.** Even a fresh recoat left one ship **about 26% above hydraulically smooth** in skin friction.
- **Coating roughness is a separate, slow state.** Only dry-docking resets it.
- **Recruitment is gated.** New fouling settles only in water moving at **about 1 kn or less past the hull**, near shore and in port. Organisms already attached keep growing at sea.
- **Freshwater arrests growth rather than resetting it.** It kills soft fouling within hours but leaves barnacle shells in place.
- **Temperature should scale rates with a Q10 near 2.** Uzun's linear interpolation becomes unphysical above about 29 °C.

I recommend a staged hybrid (impulsive) ODE built behind one state-and-reset interface:

- **Stage 1:** one effective-exposure clock per surface plus a coating clock. It can be bootstrapped from GloFouling's trigger points at about **0.12% power per effective idle-day at 25 °C**.
- **Stage 2:** Uzun's three fouling classes, rewritten as temperature-scaled age clocks.
- **Stage 3:** an optional coating-chemistry and succession block. Most of its parameters are not calibrated.

Converting fouling to fuel is cheap at run time: a precomputed Granville lookup, an ITTC propeller correction, and the engine's existing SFOC curve. The catch is that each roughness height scale must be paired with the roughness function it was derived with. A mismatch alone can turn a 1% penalty into a 27% one. Free data cover every environmental driver. Cleaning events, however, cannot be observed for most of the global fleet, so they have to be simulated as maintenance policies. Free data can identify only one or two parameters per surface. The fleet-average output must therefore stay anchored to the IMO's calibrated 9% fouling factor and to EU MRV, and the model must never be applied on top of measured fuel.

## The verdict: a hybrid jump system is right, but exposure must replace calendar time

The evidence supports a time-evolving state. Across 53 ships inspected at Halifax, Vancouver and Churchill, **coating age (days since dry-dock) was the only significant predictor of fouling cover (R² 33%)**. Ships with coatings older than 630 days averaged 9.3% cover. Port residence predicted species richness, and sailing speed was not significant ([Chan et al. 2022](https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2022.808055/full)).

Uzun et al. turned this accumulation into an operational model:

- three fouling-rating curves (slime, soft "non-shell" fouling, calcareous coverage);
- driven only by cumulative idle time;
- parameters interpolated by sea surface temperature (SST) between an equatorial and a Mediterranean panel site.

On a 176 m tanker, adding the predicted roughness to a clean-hull power model brought the relative error from 14.7% down to 2.7%. On a 258 m crude carrier, the 3-year time-averaged effective-power increase came within about 4% of a performance company's figure ([Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)). GloFouling's 5-year bulk-carrier scenarios used the same model, added a separate propeller state, and reset both surfaces at scheduled cleanings ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)). On the data-driven side, Ward et al. put "days since cleaning", hours in speed bands and anchorage time since cleaning into fuel models for ten sister vessels. Their cumulative fouling measure resets to zero at each cleaning, and a dynamic programme then chooses the cleaning schedule ([Ward et al. 2026](https://arxiv.org/html/2602.11248v1)). Your proposal formalises what these studies already do.

The core state equation is an impulsive ODE. Between events the state follows a continuous flow ẋ = F(x, u(t)), where the input u bundles speed through water, SST, salinity, distance to coast and port status along the AIS track. At each event τ_k the state jumps, x(τ_k⁺) = R_k(x(τ_k⁻)). Each event type has its own reset map R_k, and the hull and propeller blocks share u(t) but have separate states. Nothing in the literature calls this an "impulsive ODE", but GloFouling's scheduled partial resets and Ward's reset recursion are exactly this structure.

The proposal needs five corrections, each grounded in the evidence below:

1. **Growth runs on exposure, not calendar time.** Recruitment requires near-still, near-shore water, while organisms already attached keep growing at sea.
2. **Resets do not return to zero.** Every event leaves a residual roughness, and only dry-docking touches the coating.
3. **Coating roughness and coating age are a separate slow state.** This is why dry-docking recovers about twice what in-water cleaning does.
4. **Freshwater and brackish water modulate fouling.** They arrest growth or kill part of the fouling rather than resetting the state.
5. **Temperature acts through a thermal performance curve or a Q10 law.** Uzun's linear interpolation breaks down in tropical water.

There is also a hard limit on how rich the model can usefully be. Noon-report baselines have a noise floor of about **7%**: the deviation in fuel per mile sat at about 7% before fouling and after cleaning, and exceeded 13% only during fouling ([Chinese Journal of Ship Research](https://english.ship-research.com/en/article/doi/10.19693/j.issn.1673-3185.04395)). Free data will therefore pin down one growth rate and one reset level per surface, not a six-compartment succession model.

Placement inside Nautilus matters as much as the model structure. The Fourth IMO GHG Study applies a constant fouling factor of η_f = 0.917, roughly a 9% penalty. It also cites an ICCT variable factor (Olmer et al.), based on length, initial roughness, age and years since dry-dock, that averaged **7% (range 2–11%)** ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). With the weather factor alongside it, that combination reproduced EU MRV fuel to within −0.2% for bulk carriers, 3% for tankers and 6% for container ships ([IMO GHG4 Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)). A dynamic fouling model should therefore replace η_f only inside the modelled AIS tier. Its fleet-mean penalty must either stay near 7–9%, or the weather-and-fouling product must be re-fitted against MRV. Wherever measured fuel exists, the dynamic model belongs in a state observer that infers fouling from residuals. It must not be added on top of the measured fuel.

## Exposure, not time: what environment and activity actually gate

### Temperature sets the pace, with a Q10 near 2 and a cold-side gate

Temperature mostly changes how fast fouling develops. Within each species' tolerance window it rarely switches fouling on or off.

| Species | Larval development vs temperature | Q10 (calculated from the published times) | Source |
|---|---|---|---|
| *Amphibalanus improvisus* | 21 days at 12 °C to 6 days at 28 °C | about 2.2 | [Nasrolahi et al. 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5007501/) |
| *A. amphitrite* | 9–11 days at 20 °C to 5–6 days at 30 °C | about 1.8 | [Anil et al. via core.ac.uk](https://core.ac.uk/download/78493601.pdf) |

The historical British Navy drag allowance tells the same story: **+0.25% per day in temperate water against +0.50% per day in tropical water** ([Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)).

Uzun's fitted delays imply class-specific values. Treat the time to reach maximum rating (t0) as a rate, and assume GloFouling's site temperatures of 25 °C and 17 °C. Then the implied Q10 is about **4.2 for slime, 1.5 for soft fouling and 2.3 for calcareous fouling** (derived from [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf) Table 2 and [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)). A Q10 of 2 is the defensible default for hard fouling, with slime more temperature-sensitive.

The cold side behaves like a gate:

- **Warm-water barnacles:** very few *A. improvisus* larvae survive to settlement at 12 °C ([Nasrolahi et al. 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5007501/)). *A. amphitrite* larval mortality at 15 °C was 43–99%, depending on salinity ([Anil et al. 1995](https://repository.ias.ac.in/99933)).
- **Boreal barnacles:** *Semibalanus balanoides* runs the other way. It needs mean monthly water below about 7 °C to breed ([MarLIN](https://biotic.marlin.ac.uk/data/species/4223)).

A hard zero below 12 °C would therefore miss North Atlantic recruitment. A low floor in the cold-side gate is safer.

The warm side has no measured ceiling for hull species. *A. improvisus* showed no performance ceiling at 28 °C. The warm-side limit therefore rests on extrapolation, not on measurement.

That matters because of how Uzun's Eq. 9 treats temperature. It interpolates each parameter linearly in SST between the two sites. Extrapolated, slime t0 reaches zero at about 28.8 °C and slime τ (the curve half-width) at about 29.8 °C. Real tropical water at 29–31 °C would therefore produce negative growth delays. This is derived from Uzun's Table 2 under the 17 °C and 25 °C site assumption. The fix is to scale rates multiplicatively, with a thermal performance curve g_T(T) per class:

- zero (or a small floor) below T_min;
- a Q10 rise up to T_opt;
- a decline above T_max.

Tropical recruitment is also not always highest at the warmest time of year. In Hong Kong, *Hydroides elegans* recruits only from autumn to early spring, because summer freshening and low oxygen override the benefit of heat ([HKU](https://hub.hku.hk/bitstream/10722/190388/1/content.pdf)).

### Salinity is a first-order spatial control, and freshwater arrests rather than resets

Salinity is often the dominant driver where it varies. A 2026 compilation covered 35 sites across the Baltic, Northeast Atlantic, Mediterranean and Black Sea. **Salinity explained R² ≈ 0.39–0.40 of fouling intensity**, against ≤0.2 each for temperature, oxygen and phosphate ([Kim et al. 2026](https://research.chalmers.se/en/publication/550324)). The Baltic Fouling Index falls toward the north-east, and that decline is partly explained by the falling salinity ([Wrange et al. 2020 supplement](https://oceanrep.geomar.de/id/eprint/49342/2/1-s2.0-S0301479720303819-mmc1.pdf)).

Freshwater is lethal to soft fouling within hours:

| Organism or assemblage | Freshwater exposure | Outcome | Source |
|---|---|---|---|
| *Didemnum vexillum* (colonial tunicate) | 4 h | 100% dead | [VLIZ](https://www.vliz.be/imisdocs/publications/ocrd/315982.pdf) |
| *Ciona intestinalis* (solitary tunicate) | 3 h or more | 100% adult mortality | [PEI advisory](https://qatauth.gpei.ca/sites/default/files/publications/af_ain262015.pdf) |
| Mature sea-chest fouling | 2 h at salinity 7 | All macrobenthos except one ascidian dead within a week; salinity 20 was ineffective | [Ocean Science 2018](https://os.copernicus.org/articles/14/661/2018/) |

Shelled organisms are tougher. About 25% of a fouling bivalve survived **12 h in Gatun Lake water**, roughly the longest a Panama Canal transit takes ([DICYT](https://dicyt.com/news/introduction-through-panama-canal-pacific-jingle-shell-found-in-caribbean)). Barnacles seal their valves, and *A. improvisus* has been kept feeding and moulting for months below 0.3 PSU ([Frontiers in Physiology 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6712927)). Gatun Lake itself is getting saltier, from about 0.05 ppt in 2016 to about 0.35 ppt around 2020 ([Phys.org](https://phys.org/news/2024-03-panama-canal-averts-crisis.pdf)).

These results translate into four modelling rules:

- **Freshwater exposure is an arrest-and-cull event, not a reset.** It stops growth and recruitment in all classes. Exposure of a few hours or more removes most of the soft-fouling state. The calcareous roughness state is left untouched, because dead shells and tubes stay cemented to the hull.
- **A Panama Canal transit** justifies a modest soft-fouling decrement and no hard-fouling change.
- **A multi-day stay at a genuinely fresh river berth** justifies a larger soft-fouling cull. This matches the old naval practice of sending ships upriver: the USS Constitution was ordered up the Delaware in 1810 so that fresh water would kill the growth, and it "succeeded in killing most" ([USS Constitution Museum](https://ussconstitutionmuseum.org/collection-items/letter-from-paul-hamilton-to-isaac-hull-july-27-1810/)).
- **Brackish ports at salinity 5–15 are not protective for euryhaline barnacles.** *A. improvisus* larvae perform best at 5–15 and worst at 30 ([Nasrolahi et al. 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5007501/)). The salinity response therefore has to differ by class: stenohaline soft fouling drops out below about 10–25, while euryhaline barnacles stay active down to about 5.

### Larvae settle only in near-still, near-shore water, which reconciles 0.5–1 kn with 6 kn

The settlement-speed conflict resolves once two quantities are kept apart: what lets a larva attach, and what AIS can resolve.

In flume work, *A. improvisus* cyprids attached only during lulls of at least about 0.1 s when the local flow was below **1.9–2.4 cm/s**, a bed shear stress of about **0.053–0.062 Pa** ([Larsson et al. 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4963079/)). The drag on a cyprid at that threshold is about two orders of magnitude below the force needed to dislodge an attached one. Settlement is therefore limited by making contact, not by staying on.

Scaling the threshold to a ship's turbulent boundary layer places it at about **0.5 kn** of hull speed on the shear-stress route, or **0.65 kn** on the local-velocity route. That conversion assumes a friction velocity of about 3% of speed through water. It is the research team's calculation, not a ship measurement. The "settle mainly when stationary or below about 6 kn" rule in industry literature is about ten times higher and has no primary source ([I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf), **vendor**).

The two figures answer different questions. The 6 kn figure works as an operational AIS class for "not in passage": manoeuvring, drifting, waiting and port approach. It is not a settlement threshold. Two further points shape the gate:

- **Faster-swimming species.** *S. balanoides* swims about twice as fast as *A. improvisus* and may settle in somewhat stronger flow ([Larsson et al. 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4963079/)).
- **Speed through water, not over ground.** Tidal currents of 0.2–1 m/s pass over a moored hull. A ship at zero speed over ground is not necessarily in still water, so the gate should use speed through water. Treating port and anchorage time as fully open (gate ≈ 1) is the pragmatic default.

The recommended settlement gate A(v) is about 1 below 0.5 kn speed through water. It falls along a smooth logistic curve to about 0 by 2 kn. Hours in the 2–6 kn band are kept as a separate counter for calibration, following Ward et al.'s speed-band covariates.

Where the ship sits matters as much as how fast it moves:

- **Nearshore retention.** Barnacle cyprids are consistently more abundant inshore. Settlement "even over short distances (hundreds of meters) can vary by orders of magnitude" ([Hagerty et al., MEPS](https://www2.whoi.edu/site/pinedalab/wp-content/uploads/sites/125/2021/03/Hagerty_et_al_MEPS.pdf)).
- **Port residence.** Fouling species richness rose with the number of biogeographic realms visited and with port residence of 20 days or more ([Chan et al. 2022](https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2022.808055/full)).
- **The pelagic exception.** Goose barnacles (*Lepas*) recruit offshore and grow about **1–1.45 mm per day** on ships and buoys ([UNSW](https://www.unsw.edu.au/news/2021/02/could-a-common-barnacle-help-find-missing-persons-lost-at-sea-)).

Recruitment should therefore carry a propagule factor P(x): about 1 inside port and anchorage polygons and within roughly 10–20 km of the coast, decaying beyond the shelf to a small floor that covers *Lepas* only. These distances are assumptions. No offshore decay constant was found.

Growth of organisms that have already settled is not gated in the same way. Uzun's tanker trajectory shows step increases after idle periods, followed by a continued but slower rise while trading ([Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)). No study resolves whether hull barnacles grow faster or slower when underway.

Sailing also removes fouling, but only from foul-release coatings:

| Fouling on silicone foul-release | Speed needed for removal | Source |
|---|---|---|
| 3-week *Ulva* sporelings | Largely removed at 10 kn | [Granhag 2012](https://research.chalmers.se/en/publication/162881) |
| Newly settled cyprids | Removed at 20 kn, more readily than metamorphosed barnacles | [Granhag 2012](https://research.chalmers.se/en/publication/162881) |
| Organisms on a towed plate | Release begins above 12 kn | [DTIC](https://apps.dtic.mil/sti/pdfs/ADA341101.pdf) |
| Slime | Can stay attached above 30 kn | [Newcastle](https://eprints.ncl.ac.uk/8060) |

On biocidal self-polishing copolymer (SPC) coatings, the main effect of speed is polishing, which renews the biocide surface. It is not mechanical release.

### Chlorophyll and light are second-order multipliers

Productivity matters, but no transferable coefficient exists. At one Alexandria harbour, temperature and chlorophyll-a explained fouling biomass ([Ramadan et al. 2006](https://ejournals.epublishing.ekt.gr/index.php/hcmr-med-mar-sc/article/view/12140)). In the European compilation, phosphate explained no more than 20% of the variance ([Kim et al. 2026](https://research.chalmers.se/en/publication/550324)).

Light controls algae near the waterline. *Ulva linza* growth saturates at about 136 µmol photons m⁻² s⁻¹ ([KOPRI](https://repository.kopri.re.kr/handle/201206/7999)). Barnacles, by contrast, concentrate on the shaded flat bottom ([Riviera](https://www.rivieramm.com/news-content-hub/study-confirms-barnacle-biofouling-is-a-big-burden-84628), vendor-commissioned).

Chlorophyll should therefore enter only as an optional saturating food term, (1 + α·chl/(chl + K)), with α at zero until it is calibrated. A waterline-versus-flat-bottom zone split belongs to Stage 3.

### Free datasets cover every driver; ports and fresh berths need overrides

No free global fouling-pressure map exists. The I-Tech/Marine Benchmark idling metric and AkzoNobel's Intertrac Vision are proprietary ([PCI Magazine](https://www.pcimag.com/articles/112375-big-data-technology-accurately-predicts-realized-vessel-performance-over-five-years), vendor). Nautilus must build the field itself, as Π(x, t) = g_T(SST) · s(SSS) · P(coast, port) · food(chl), from the open products below.

| Driver | Recommended dataset | Resolution / period | Licence | Source |
|---|---|---|---|---|
| SST (primary) | NOAA OISST v2.1 | 0.25°, daily, Sep 1981–present | US-government data; licence statement not found on the product page | [NCEI](https://www.ncei.noaa.gov/products/optimum-interpolation-sst) |
| SST (coastal detail) | OSTIA L4 (REP and NRT) | 0.05°, daily, from Oct 1981 (REP) | Copernicus Marine (free, attribution) | [CMEMS](https://data.marine.copernicus.eu/product/SST_GLO_SST_L4_NRT_OBSERVATIONS_010_001/description) |
| SST (alternative) | ERA5 | Hourly, 1940–present | CC BY 4.0 | [ECMWF](https://confluence.ecmwf.int/x/l-xCDQ) |
| Salinity, T(z), currents | GLORYS12 reanalysis | 1/12°, daily, 50 levels, from 1993 | Copernicus Marine | [CMEMS](https://data.marine.copernicus.eu/product/GLOBAL_MULTIYEAR_PHY_001_030/description) |
| Salinity (satellite) | RSS SMAP L3 V5.3 | About 70 km, 8-day; poor within 40–100 km of land | NASA open data | [data.gov](https://catalog.data.gov/dataset/rss-smap-level-3-sea-surface-salinity-standard-mapped-image-8-day-running-mean-v5-3-valida) |
| Chlorophyll-a | Copernicus-GlobColour L4 | 4 km, daily or monthly, from 1997 | Copernicus Marine | [CMEMS](https://data.marine.copernicus.eu/product/OCEANCOLOUR_GLO_BGC_L4_MY_009_104) |
| Distance to coast | NASA OBPG grid | 0.01°, static | CC0 | [data.gov](https://catalog.data.gov/dataset/distance-to-nearest-coastline-0-01-degree-grid) |
| Coastline | GSHHG v2.3.7 | Five resolutions | LGPL | [SOEST](https://www.soest.hawaii.edu/pwessel/gshhg) |
| Ports | NGA World Port Index (Pub 150) | About 3,700 ports | US public domain | [DTIC Pub 150](https://apps.dtic.mil/sti/pdfs/ADA510220.pdf) |
| Anchorages, port visits | Global Fishing Watch anchorages | More than 160,000 points, about 32,000 ports | Not confirmed | [GFW](https://globalfishingwatch.org/datasets-and-code-anchorages/) |
| Dry-dock polygons (US only) | USACE IENC; NOAA ENC `Dry_Dock_area` | Polygons | "No special restrictions" (USACE) | [NASA NCCS mirror](https://maps.nccs.nasa.gov/mapping/rest/services/hifld_open/transportation_water/MapServer/79); [NOAA ENC](https://encdirect.noaa.gov/arcgis/rest/services/encdirect/enc_approach/MapServer/179) |
| Regional AIS | Kystverket (Norway, NLOD, from 2005); DMA (Denmark); MarineCadastre (US, from 2015) | Full resolution or 1-minute | NLOD; others not verified | [Kystverket](https://kystverket.no/en/navigation-and-monitoring/ais/access-to-ais-data); [ERDC overview](https://www.cmts.gov/Portals/75/Documents/page_maritime_data/2023_Kress_Mitchell_AIS%20data%20an%20overview%20of%20free%20sources_ERDC-CHL_CHETN-IX-62.pdf) |
| Annual per-ship fuel | EU MRV (THETIS-MRV) | Annual | Reuse terms not found | [EMSA](https://mrv.emsa.europa.eu/#public/emission-report) |

The Copernicus licence is free for any purpose with the attribution "Generated using E.U. Copernicus Marine Service Information" ([CMEMS licence](https://eds.hub.copernicus.eu/licences/CMEMS-licence)).

Two practical limits apply:

- **Inner estuaries are not resolved.** Even GLORYS at 1/12° cannot see berths such as Antwerp, Hamburg or Shanghai's inland terminals. A small port override table keyed to WPI IDs, classing each berth as fresh, brackish or marine, is needed.
- **Climatology or history.** Forward runs can use a day-of-year climatology, which is cheap. Historical re-runs should use the actual daily fields.

## Recommended structure: three nested stages behind one state-and-reset interface

All three stages share the same inputs: per AIS segment, the speed through water, SST, salinity, distance to coast, port or anchorage status, and duration. They also share the same event types and the same observation chain, which maps the state to a roughness height (k_s), then to the added friction coefficient (ΔC_F), then to the propeller efficiency loss (Δη₀) and finally to a power factor.

Each stage extends the state vector of the one before:

| Surface | Stage 1 state | Stage 2 adds | Stage 3 adds |
|---|---|---|---|
| Hull fouling | Effective exposure E_h (days at reference conditions) | Class clocks A_C (slime), A_B (soft); calcareous coverage SC = L1 + L2 | Biofilm coverage S and thickness h_b; soft cover W; barnacle cover C and size L |
| Hull coating | Coating roughness AHR, or time since dry-dock | Same | Film thickness D and biocide efficacy E_b |
| Propeller | Blade roughness k_P (or η₀ loss) | Calcareous blade cover SC_P on the same clocks | — |

Inputs are piecewise constant over each AIS segment, so every stage has closed-form segment updates. A linear clock simply adds w·Δt, and each logistic term has an exact solution. The Rust engine needs no numerical ODE solver and stays deterministic.

### Stage 1: one exposure clock per surface (implement first)

The hull clock runs on a weighted rate:

dE_h/dt = w(t) = g_T(SST) · s(SSS) · [A(v)·P(x) + δ·(1 − A(v)·P(x))]

The terms are:

- **g_T(SST)** is the temperature factor, Q10^((SST − 25)/10) with Q10 = 2. It has a cold-side floor of about 0.1 below 12 °C, and is clamped at 32 °C.
- **s(SSS)** is the salinity factor. It equals 1 above 20, ramps to about 0.5 at 5, and is 0 in fresh water (below about 1–2).
- **A(v)·P(x)** is the settlement-and-coast gate from the previous section.
- **δ** is the relative accumulation while sailing.

The default is δ = 0, which keeps the model compatible with Uzun. Sensitivity runs should use 0.1–0.3. That range is an assumption, because no sourced value exists. The salinity and cold-floor shapes are likewise starting assumptions, to be calibrated.

The observation function φ_h(E_h) converts the clock into a power penalty. Its bootstrap comes from GloFouling's equatorial (25 °C) case: the hull reaches a **20% power penalty about 1.5 years after coating and 40% about 3 years after**, with **556 idle days in 5 years** ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)). If those idle days are spread evenly (111 per year), both trigger points sit on one line through the origin, **φ_h ≈ 0.0012 per effective idle-day**. That is my calculation; GloFouling's virtual operating profile may not be uniform.

The same scenario then exceeds a 100% penalty by year 5. A purely linear clock would give only about 67%, so the curve accelerates. The cause is Uzun's equatorial calcareous coverage term, whose main logistic midpoint sits at about **393 idle days**, which works out to roughly year 3.5 at that idle share.

A saturating exponential, 1 − e^(−kE), is therefore the wrong shape. The bootstrap should be linear and capped at the heavy-calcareous level. Once Stage 2 exists, Stage 1 should switch to a φ_h(E) table generated by running Stage 2 at reference conditions for each ship's length and speed.

The bootstrap has a wide error band. The Uzun tanker had roughly 110 warm idle days in its year. The linear rate gives it about +13% power, against the about +20% implied by Uzun's 32% friction increase. The VLCC's 322 idle days give +39%, against Uzun's +25%. The rate is therefore uncertain by about ±50%.

The coating clock is the second hull state. It tracks average hull roughness (AHR) from its out-docking value:

- **Historical rate:** Townsin's data show new-ship AHR of about 113–129 µm and in-service deterioration of about **20–40 µm per year** ([IMarEST](https://library.imarest.org/record/2291/files/2318.pdf)).
- **Modern rate:** an AkzoNobel case shows about 70 µm at out-docking and 85 µm at in-docking, about **3 µm per year** ([Maritime Executive](https://maritime-executive.com/corporate/new-predictions-for-hull-roughness), vendor, snippet only).

The two rates differ by an order of magnitude, so this parameter needs a sensitivity range rather than a point value.

The propeller gets its own blade-roughness state. Its default drift is **−2.6% open-water efficiency per year**, taken from the one full-scale hull-and-propeller split found: a 13,000 TEU ship that lost 3.7% over 1.5 years ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf), citing Ballegooijen 2016). That rate is consistent with GloFouling's own result of **−13% propeller efficiency by year 5** with no propeller cleaning. Polishing resets it.

Stage 1 has only two or three parameters per surface, so it can be identified from fleet data and handles resets trivially. Its known weakness is that one clock cannot represent fast slime alongside slow barnacles.

### Stage 2: Uzun's three classes as temperature-scaled age clocks (the reference model)

Stage 2 rewrites Uzun's curves as autonomous ODEs and replaces SST interpolation with clocks.

**Soft fouling ratings.** For the slime class (C, maximum rating a = 20) and the soft "non-shell" class (B, a = 50), the half-Gaussian is

FR = a·exp[−((t − t0)/τ)²], held at a for t ≥ t0.

Because the curve depends on time only through t − t0, it is equivalent to the ODE

dFR/dt = (2/τ)·FR·√(ln(a/FR))

seeded at FR(0) = a·exp(−(t0/τ)²). That ODE is a "square-root Gompertz" law. This derivation is mine; it is not in the paper.

**Calcareous coverage.** Uzun's Eq. 7 is a sum of two logistic terms in idle time. Each term is an exact logistic ODE, dL/dt = c·L·(1 − L/A).

**Why age clocks rather than rating states.** In the rating-state form, t0 enters only through the seed. In Uzun's form, a region's t0 also shifts the rate. The two forms diverge whenever a ship changes region. The cleaner choice is a per-class effective-age clock:

dA_i/dt = gate_i · Q10_i^((SST − 25)/10) · s_i(SSS)

with FR_i = G_i(A_i), where G_i is Uzun's **equatorial** curve, used as the 25 °C reference. In practice:

- The Q10 values (about 4.2, 1.5 and 2.3 for slime, soft and calcareous) reproduce the Mediterranean delays by construction.
- Tropical water above 25 °C speeds the clocks up smoothly. Linear extrapolation instead produces negative delays.
- A reset sets the age, A_i ← G_i⁻¹(residual).

Uzun's Table 2 gives the coating performance parameters for the single SPC coating tested:

| Class | Equatorial t0 / τ (days) | Mediterranean t0 / τ (days) |
|---|---|---|
| Calcareous (A, max 100) | 379.4 / 187.2 | 726.4 / 129.7 |
| Soft, non-shell (B, max 50) | 271.4 / 73.11 | 383.5 / 124.4 |
| Slime (C, max 20) | 87 / 37.08 | 271.9 / 99.31 |

Calcareous coverage (Table 3) behaves differently in the two regions:

| Region | Term | Size | Rate | Midpoint |
|---|---|---|---|---|
| Equatorial | Fast | 3.5% | 0.776/day | about 13 days |
| Equatorial | Main | 96.9% | 0.0407/day | about 393 days |
| Mediterranean | Main | 50% | 0.0472/day | about 696 days |

The Mediterranean main term **plateaus at 50%**, which pure time-scaling cannot reproduce. The asymptote of the main calcareous term therefore needs its own temperature dependence. A placeholder is 50% at 17 °C rising to 100% at 25 °C, clamped. That placeholder rests on only two sites ([Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)).

Three implementation details follow from the paper:

- **Excluding calcareous FR.** Uzun's validation FR_tot equals slime plus soft (6.3 + 0.4). The calcareous seed is non-zero (about 1.6). So the calcareous rating should be left out of FR_tot, and calcareous fouling handled through coverage instead.
- **The fast equatorial term.** It saturates at 3.5%, below the 5% coverage at which Eq. 18 takes over. It therefore never affects roughness, and its conflict with the tanker's near-zero predicted coverage is harmless.
- **Clamping the parameter set.** Uzun warns the model is unsuitable for foul-release coatings. Its parameters come from one proprietary SPC coating at two sites. Stage 2 should refuse to run with a foul-release coating unless a release term is enabled.

### Stage 3: coating chemistry, succession and barnacle size (optional, prior-driven)

Stage 3 separates coating ageing from fouling, in four parts.

**Coating chemistry.** The DTU self-polishing model gives the reduced-order numbers ([Kiil et al. 2002](https://www.paint.org/wp-content/uploads/2021/09/jctJUNE02Kiil.pdf)):

- **Polishing rate:** **17.2 µm/month at 20 kn and 8.5 µm/month at 0 kn** (30 °C).
- **Lag after slowing:** after a 20 → 0 kn drop, polishing stops for 20 days. The new steady state takes about 80 days.
- **Strip on speeding up:** a 0 → 20 kn step instantly strips about 60% of the leached layer, a coating-state jump.
- **Temperature:** cooling from 30 to 15 °C roughly halves biocide release.

These map onto two states. Film thickness follows dD/dt = −p(v, T). Biocide efficacy follows a first-order lag, dE_b/dt = (E_ss(T, v) − E_b)/T_lag, with T_lag about 25 days when release is rising and about 90 days when it is falling. Efficacy then gates fouling growth as r·exp(−β·E_b).

Two caveats apply. Kiil's base case is a TBT paint, banned since 2008. The tin-free extension (Yebra 2006) was seen only as an abstract.

**Biofilm onset.** The onset can be a hazard. In an agent-based model, waiting times to biofilm establishment were exponential. Their mean grew **exponentially with surface biocide concentration**, and 16% of runs established within 6 months ([Sinclair et al. 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9551280/)).

**Barnacle size.** Size can follow a von Bertalanffy law with ultimate basal diameter L∞ ≈ **18 mm** (*A. amphitrite*, life span about 511 days) ([AmP](https://bio.vu.nl/thb/deb/deblab/add_my_pet/entries_web/Amphibalanus_amphitrite/Amphibalanus_amphitrite_res.html)). This unlocks the height-and-coverage roughness mapping. No temperature-dependent growth constant k_B was found.

**Release while sailing.** For foul-release coatings, a removal term κ·max(0, v − v_c) applies to young soft fouling, with v_c ≈ 8–12 kn. Adult barnacles are removed only above about 15–20 kn, and slime never.

Most Stage 3 rates are uncalibrated: k_B, settlement σ(T), β, κ and the residual base-plate fraction. Stage 3 belongs in scenario analysis, pinned so that its outputs reproduce Stage 2 trajectories.

### The propeller block

The propeller has no coating state. It carries two components:

- **Blade roughness k_P.** It starts at **30 µm**, the ITTC standard blade roughness, and drifts toward about 100–300 µm over 1–2 years. This matches the Rubert scale, where grade B is a new or well-polished propeller and grades D–E correspond to 1–2 years in service ([Motorship](https://www.motorship.com/?p=130064)).
- **Calcareous blade cover.** It is idle-gated and worth up to −14% to −32% in open-water efficiency at 5–7 mm barnacles ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)).

GloFouling ran the hull's SPC-calibrated growth curve on an uncoated bronze propeller without justification. The only evidence that propeller fouling is concentrated in idle periods is a boating magazine. Propeller growth parameters should therefore be treated as weakly constrained.

## Cleaning and docking are partial jumps, and most events must be inferred or simulated

### Every event leaves a residual, and only docking touches the coating

GloFouling resets both hull and propeller after cleaning to **k_s = 40 µm**, a "slightly deteriorated" surface, rather than to the 30 µm as-applied value ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)). That small offset matters. With the Granville prototype for a 176 m tanker at 14 kn, the added friction relative to a smooth hull (ΔC_F/C_F) is:

| k_s (µm) | ΔC_F/C_F |
|---|---|
| 30 | +1.0% |
| 40 | +4.2% |
| 60 | +11.4% |
| 100 | +21.0% |
| 120 | +24.1% |

These are my runs of the [prototype script](/tmp/claude-1000/-home-jbesi-Nautilus/58658886-06bc-4776-bd37-73626795dcac/scratchpad/scripts/granville.py) with a Nikuradse-type roughness function.

A full-scale measurement after a sand-blast and full recoat found **about 26% skin-friction drag above an ideal smooth hull, constant over 2.5 years with no fouling present**. The authors attribute it to paint application, weld seams and docking-block areas ([Hutchins et al., MARINE 2025](https://marine2025.cimne.com/event/contribution/d56a1bba-ce56-11ef-94cb-000c29ddfc0c)). On the table above, that corresponds to a k_s of about 120 µm, not 30.

The lesson is that the residual floor sits in the steepest part of the roughness curve. It must be defined *relative to the reference state already embedded in the ship's clean speed–power curve*, not relative to a smooth plate. Nautilus's baseline power model comes from sea trials or the IMO reference, so it already includes the as-built roughness. The fouling model should add only the change from that reference.

Recovery differs by event. On eight identical Aframax tankers, **dry-docking cut daily fuel by about 17% and underwater hull cleaning by about 9%**, a statistically significant difference ([Adland et al. 2018](https://ideas.repec.org/p/hal/journl/hal-03732129.html)). Smaller figures also appear: 2.1–3.2% per additional cleaning ([NHH thesis](https://openaccess.nhh.no/nhh-xmlui/handle/11250/2982783?show=full)) and about 7% for combined hull and propeller cleaning ([Riviera](https://www.rivieramm.com/news-content-hub/how-to-achieve-a-lsquocleanrsquo-fuel-saving-of-us2m-between-dry-dockings-56269)).

These figures do not conflict once the model is correct. Recovery is the **state at the event minus the residual after it**. It depends on how much fouling had accumulated, so it is an output to be validated, not a parameter to be set. Dry-docking recovers more because it also resets the coating roughness and the biocide, which is exactly why the coating needs a separate state.

Gentle cleaning is not destructive. Monthly or bi-monthly waterjet cleaning for a year, at wall shear stress up to 1.3 kPa, damaged neither a biocidal coating nor a foul-release coating. The biocidal coating needed bi-monthly cleaning to stay at incipient slime ([Oliveira & Granhag 2020](https://research.chalmers.se/publication/517294/file/517294_Fulltext.pdf)). High-force reactive cleaning of calcareous fouling is reported to damage coatings ([Swain et al. 2022](https://frontiersin.org/articles/10.3389/fmars.2021.808549/pdf), snippet only).

The reset maps then follow:

| Event | Hull fouling | Coating roughness and age | Propeller | Evidence |
|---|---|---|---|---|
| Dry-dock, full blast and recoat | All classes to seed / E_h ← 0 | AHR ← out-docking value (about 70–150 µm); biocide and film renewed | Polished to 30–40 µm | Adland 17%; Hutchins residual; AkzoNobel AHR |
| Dry-dock, spot repair | All classes to seed | AHR keeps the inherited value plus a fraction of new paint; biocide partly renewed | Polished | AkzoNobel: blasting is a key driver (vendor) |
| Reactive in-water cleaning | Slime and soft → residual equivalent to 40 µm (FR ≈ 0.75); calcareous → ρ·SC (base plates; ρ uncalibrated, try 0–0.3) | Unchanged, or AHR raised by a small increment if fouling was heavy | Unchanged unless polished | GloFouling 40 µm; Swain damage risk |
| Proactive grooming | Slime and soft → near-seed; no calcareous remnant | Unchanged | — | Oliveira & Granhag |
| Propeller polish | — | — | k_P → 30–40 µm; blade calcareous cover → 0 | ITTC; GloFouling |
| Freshwater berth (more than about 3 h; stronger over days) | Soft classes culled (×0–0.5); calcareous *frozen*; all clocks paused | Unchanged | Same as hull | Tunicate kill times; bivalve survival |
| Panama Canal transit | Small soft-fouling cull; no calcareous change | Unchanged | Same | Gatun salinity; 12 h transit |
| Speed-up on foul-release coatings | Young soft fouling removed above v_c | — | — | Granhag; DTIC |

The 0.75 rating comes from inverting Uzun's Eq. 17 at k_s = 40 µm. The cull factors and ρ are assumptions with sensitivity ranges.

### Schedules follow class rules, and cleaning should be simulated as a state-triggered policy

Bottom examinations are regulated. IACS UR Z3 requires **at least two outside-of-bottom examinations in each 5-year special survey period, no more than 36 months apart**. An in-water survey may replace one of them, generally only where a suitable high-resistance paint has been applied ([UR Z3](https://www.deutsche-flagge.de/de/redaktion/dokumente/dokumente-sonstige/ur-z3rev7.pdf)). Flag states impose age limits. Germany, for example, refuses in-water surveys in lieu of docking for ships over 30 years old ([Deutsche Flagge](https://www.deutsche-flagge.de/de/redaktion/dokumente/dokumente-dienststelle/fi_s_001_2020_00-e.pdf)).

The resulting default docking pattern, my inference from these rules, is:

- about **60 months** for younger ships with high-resistance coatings, with an in-water survey at the intermediate point;
- about **30 months** otherwise;
- in both cases ±3 months of jitter.

Cleaning frequencies are far less constrained. The only fleet statistic found is naval: the US Navy's DDG-51 class averaged **2.4 interim (propeller and running-gear) cleanings against 0.21 full hull cleanings per ship-year** ([Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)).

GloFouling's scenarios suggest a better approach than fixed dates: cleaning as a **policy that depends on the modelled state**. Its two policies are:

- **Proactive:** first clean at a 20% power penalty, then every 6 months.
- **Reactive:** first clean at 40%, then yearly.

Over a 5-year equatorial cycle these saved 22% and 14% respectively against no cleaning, and an always-clean hull saved 30% ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)). Closing the loop this way makes cleaning frequency respond to trade area automatically. Running ensembles over a small policy menu (none, reactive, proactive, propeller-only) then gives an honest uncertainty band. Cleaning availability is also a port attribute. The BIMCO/ICS standard requires at least 90% capture of macrofouling and local permission ([BIMCO](https://bimco.org/News/Priority%20news/20210402%20Shipping%20industry%20takes%20new%20step%20to%20protect%20marine%20environments)).

### Free data can reveal dry-docks regionally; in-water cleanings are almost invisible

Dry-dock visits can be detected from AIS. The heuristic is:

1. a stationary period longer than about 7 days;
2. inside a dry-dock polygon, or within about 1 km of a known shipyard;
3. often with an AIS gap;
4. timing consistent with the 30/36/60-month class cycle.

Open dry-dock polygons exist only for US waters ([NOAA ENC](https://encdirect.noaa.gov/arcgis/rest/services/encdirect/enc_approach/MapServer/179)). Free terrestrial AIS covers only Norway, Denmark and the US. Global cargo-ship tracks are not freely available. Global Fishing Watch publishes global anchorages, but whether its port-visit events are exposed for non-fishing vessels is unverified ([GFW](https://globalfishingwatch.github.io/GFW_technical_documentation/Anchorages-and-voyages.html)).

For globally trading ships, the realistic free stack has three parts:

- class-rule docking priors;
- an EU MRV year-over-year step detector on fuel per distance, looking for a docking year with an Adland-sized drop of about 17% (untested);
- simulated cleaning policies.

In-water cleanings leave no free trace at all.

## Roughness to fuel: pair each k_s scale with its own roughness function

### Fouling state to roughness height

Uzun's mappings are the default observation function ([Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)):

- **Soft fouling:** k_s = 0.007143·FR² + 13.36·FR + 30 µm for 0 < FR ≤ 70.
- **Calcareous coverage SC above 5%:** k_s = 2.4669·SC² − 24.84·SC + 1065.7 for 5 < SC ≤ 50, and k_s = 80·SC + 2000 for SC > 50.
- **Combining them:** take the larger of the two values. Calcareous coverage above 5% overrides the soft-fouling rating.

These curves are nearly continuous at the joins: about 1,000 µm at FR = 70, about 1,986 µm at SC = 25, and 5,991 or 6,000 µm at SC = 50. They sit on the Schultz scale:

| Condition | k_s (µm) |
|---|---|
| As-applied coating | 30 |
| Deteriorated coating or light slime | 100 |
| Heavy slime | 300 |
| Small calcareous | 1,000 |
| Medium calcareous | 3,000 |
| Heavy calcareous | 10,000 |

Coverage is strongly nonlinear. Kempf found that **5% barnacle coverage already gave 66% of the maximum drag increase** ([Demirel et al. 2017](https://strathprints.strath.ac.uk/61570/8/Demirel_etal_Biofouling_2017_Effect_of_barnacle_fouling_on_ship_resistance_and.pdf)). Barnacle height matters more than coverage: 10% cover of 5 mm barnacles costs about as much as 50% cover of 1.25 mm barnacles (same source). Linear area-weighting of k_s within a patch therefore underestimates drag. Across separate hull zones, area-weighting ΔC_F is the usual engineering approximation, though it was not verified against a source.

For Stage 3, two further mappings are available ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)):

- **Biofilm (Schultz 2015):** k_s = 0.055·thickness·√coverage.
- **Barnacles (Demirel 2017b):** a cubic height-by-coverage polynomial for the Grigson roughness k_G. It must be used with the Grigson roughness function.

### Roughness height to added friction

The Granville similarity-law procedure needs only the ship's length, speed through water, viscosity and k_s ([Kim et al. 2026 supplement](https://research.chalmers.se/publication/551806/file/551806_AdditionalFile_e3f156e8.pdf)). It has three steps:

1. Evaluate the roughness function ΔU⁺(k⁺). The supplement uses the Demirel 2017 Nikuradse-type form with κ = 0.42: ΔU⁺ = 0 below k⁺ = 3, a sine blend between 3 and 15, and (1/κ)·ln(0.26·k⁺) above 15.
2. Shift the Schoenherr line by κΔU⁺/ln 10.
3. Iterate until the Reynolds number matches the ship's.

The prototype at `/tmp/claude-1000/-home-jbesi-Nautilus/58658886-06bc-4776-bd37-73626795dcac/scratchpad/scripts/granville.py` implements this procedure with a Schoenherr baseline, ν = 1.19×10⁻⁶ m²/s, and both a Nikuradse-type and a Colebrook-type function. Its outputs (ΔC_F/C_F, Nikuradse-type function) are:

| Ship and speed | 30 µm | 100 µm | 300 µm | 1 mm | 3 mm | 10 mm |
|---|---|---|---|---|---|---|
| 124 m frigate, 15 kn | +1.8% | +22.8% | +45.0% | +76.6% | +115% | +173% |
| 176 m tanker, 14 kn | +1.0% | +21.0% | +42.2% | +72.4% | +109% | +163% |
| 230 m container ship, 24 kn | +7.2% | +28.3% | +50.5% | +81.7% | +119% | +175% |
| 320 m VLCC, 15 kn | +1.3% | +20.6% | +40.9% | +69.4% | +103% | +153% |
| 100 m feeder, 12 kn | +0.3% | +20.0% | +42.0% | +73.5% | +112% | +170% |

The pairing rule follows from a consistency check. The frigate row, multiplied by a frictional share of about 0.5, gives **0.9/11/22/38/57/86%**. Schultz's published total-resistance penalties at 15 kn are **2/11/20/34/52/80%** ([GloFouling 2022 Annex H](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)).

The **Colebrook-type function on the same k_s gives +27–28% at 30 µm**, which no as-applied coating shows. The Schultz/Uzun k_s scale is therefore tied to a Nikuradse-type function, and the Demirel k_G scale to Grigson's. Mixing a scale with the wrong function is the largest single error available in this chain.

Two practical consequences follow:

- **A precomputed table is enough at run time.** Relative ΔC_F/C_F varies by only about ±10% across 100–320 m ships at a fixed k_s. A precomputed 2-D table of ΔC_F/C_F over log k_s and log Re therefore replaces the iterative solver. The prototype's rows make good unit-test vectors.
- **The ITTC-1978/Townsin allowance is for paint only.** The allowance, ΔC_F = 0.044[(k_s/L)^⅓ − 10·Re^−⅓] + 0.000125, is defined with a default k_S of 150 µm for paint roughness ([ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)). Applied to fouling, it underpredicts by 2–5×, and at 30 µm it turns negative. It belongs only to the coating-roughness state, used as a difference against the out-docking AHR.

For the coating state, the ITTC formula gives (my calculations, 176 m tanker):

| AHR change | ΔC_F/C_F |
|---|---|
| 120 → 150 µm | +2.0% |
| 120 → 320 µm (five years at Townsin's historical rate) | +9.9% |
| About 15 µm (five years at the modern vendor rate) | Under +1% |

How to combine the coating ΔC_F with the fouling ΔC_F is unresolved. Summing them is the simple default. Taking the larger of the two roughness heights is the sensitivity case.

### Added friction to power, for the hull and the propeller

**Hull.** The added resistance is ΔR = ½ρV²S·ΔC_F, and the penalty fraction is ΔR/R_T,clean. Per ITTC, ΔC_F sits outside the form factor ([ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)). Using Nautilus's own clean resistance model keeps the frictional share consistent:

- it is about 0.45–0.55 for the frigate at 15 kn (back-calculated from Schultz);
- it is commonly cited at 0.7–0.85 for full-form ships, though not verified from a primary source;
- it falls at high speed. On the DDG-51, heavy calcareous fouling raised total resistance 69% at 15 kn but only 43% at 30 kn ([Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)).

When main dimensions are all that is known, Holtrop–Mennen gives the wetted surface ([Holtrop & Mennen 1982](https://moodle2.units.it/pluginfile.php/493107/mod_resource/content/0/Holtrop%20calcolo%20statistico%20resistenza.pdf)).

**Propeller.** The ITTC-1978 strip correction converts blade roughness into changes in thrust and torque through the change in section drag: ΔK_T = −ΔC_D·0.3·(P/D)·(cZ/D) and ΔK_Q = ΔC_D·0.25·(cZ/D), with full-scale drag C_DS = 2(1 + 2t/c)(1.89 + 1.62·log₁₀(c/k_P))^−2.5 ([ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)). For an illustrative 7.9 m, five-blade propeller (my calculation), it gives these open-water efficiency losses (Δη₀):

| k_P | 100 µm | 300 µm | 1 mm | 3 mm | 10 mm |
|---|---|---|---|---|---|
| Δη₀ | −2.4% | −5.2% | −9.4% | −14.5% | −22.2% |

These are the same order as CFD. Song et al. found η₀ losses of −6.2% to −19.3% across advance ratios for 5 mm barnacles at 20% cover, and +19.8% delivered power with a fouled propeller behind a clean hull ([Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)). The strip method understates the thrust loss by about 3–4× relative to that CFD, a known limitation of drag-only corrections.

**Combining the two.** Multiplication works well. Song's self-propulsion results give +58% for the hull alone and +19% for the propeller alone, against +82% for both ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)); 1.58 × 1.19 ≈ 1.88. The recommended chain is:

P_D,fouled = P_D,clean × (1 + ΔR/R) × (1 + 0.1·ΔR/R) × (η₀,clean/η₀,fouled)

The middle term is a heavier-propeller-loading factor that reproduces Schultz's ratio of shaft-power to resistance penalty (86% against 80%). It is a back-calculation, not a published coefficient.

### Power to fuel at the AIS-observed speed

AIS records the speed the ship actually made, so the full power factor should be applied at that speed. Fuel rate is then SFOC(P_B/MCR)·P_B, evaluated at the higher fouled load.

At slow-steaming loads, SFOC usually falls slightly as load rises. The fuel penalty is therefore a little smaller than the power penalty, and GloFouling's assumption that the two are equal is mildly conservative.

The constant-power framing, V_f = V_c·(1 + φ)^−1/3, applies only to forecasts at fixed engine settings. There it turns +18% power into about 6% speed loss. That matches Jotun's "6% speed loss ≈ 18% power" ([Maritime Executive](https://maritime-executive.com/corporate/proactive-measures-needed-to-improve-hull-performance), vendor). The two framings must not be combined. MAN's 4–7% light-running margin exists precisely because of this degradation ([MAN project guide](https://www.man-es.com/applications/projectguides/2stroke/content/199061341.pdf)).

## Calibrate on events and fleets, and observe rather than add where fuel is measured

Calibration should run in three layers, each tested against free data.

**Component layer.** Fit Q10 and the rate constants so that Stage 2 reproduces Uzun's two regional curves. Then check them against static-panel studies in Florida, Singapore and a seven-site comparison ([Singapore](https://link.springer.com/article/10.1007%2Fs11998-018-00153-7); [IAS seven-site](https://repository.ias.ac.in/99961)). The numeric coverage tables from those panel studies still need extracting. Chan et al.'s **9.3% mean cover at coating ages above 630 days** gives a fleet-level coverage check for temperate ports.

**Trajectory layer.** The model should reproduce:

- GloFouling's 20% and 40% trigger points;
- its cumulative fuel penalties without cleaning: **+30% equatorial and +22% Mediterranean** over 5 years;
- Uzun's two ship trajectories;
- about **+6.4% resistance and −2.6% propeller efficiency per year** for the 13,000 TEU ship (Ballegooijen, via [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf));
- the NTUA synthetic benchmark's +20.5% power at 300 days since cleaning ([Zenodo 14713197](https://zenodo.org/records/14713197), CC BY).

**Event layer.** The model should reproduce:

- Adland's roughly 2:1 ratio between dry-dock and in-water cleaning recovery on tanker-like profiles;
- Riviera's drop in mean added resistance from **44% to 31%** with three propeller cleanings and one hull cleaning;
- Hundley's destroyer, where **+115% fell to +70% after propeller cleaning and to +9% after hull and propeller cleaning** ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf));
- a non-zero floor after recoating.

The **fleet layer** compares predicted year-over-year changes in MRV fuel per distance with observed changes, on held-out years. The model's fleet-mean penalty must then land near the IMO-calibrated 7–9%, or the weather-and-fouling product must be re-fitted.

The metrics should be:

- mean absolute error in percentage power change over time;
- error in each event's recovery, in percentage points;
- bias in annual speed loss;
- precision and recall for inferred docking events where US or Norwegian AIS gives ground truth.

Identifiability limits what the layers can deliver. With a noise floor of 5–7%, noon or MRV data can fit one exposure-rate multiplier and one reset residual per surface, perhaps per coating class and climate band. Everything else is a prior. Where measured fuel exists (Tier 1 primary data), the dynamic model should run as a **state observer**, for example a Kalman filter on E_h. Fuel residuals then correct the exposure state, which the growth model predicts forward between observations. Fouling never gets added on top of measured fuel.

Uncertainty is best carried by ensembles rather than point estimates. Sample:

- Q10 from 1.5 to 4;
- δ from 0 to 0.3;
- ρ from 0 to 0.3;
- the residual k_s from 40 to 120 µm;
- the AHR drift from 3 to 40 µm per year;
- the cleaning policy.

Then report the resulting band alongside the central value.

## Consolidated parameters with values and sources

| Parameter | Value | Use | Source / status |
|---|---|---|---|
| Uzun slime t0/τ | Eq 87/37.08 d; Med 271.9/99.31 d; max a = 20 | Stage 2 slime clock | [Uzun 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf) Table 2 |
| Uzun soft t0/τ | Eq 271.4/73.11 d; Med 383.5/124.4 d; a = 50 | Stage 2 soft clock | Uzun Table 2 |
| Uzun calcareous t0/τ | Eq 379.4/187.2 d; Med 726.4/129.7 d; a = 100 (excluded from FR_tot) | Reference only | Uzun Table 2 |
| Uzun SC logistic, Eq | P = 100, p = 3.101, b = 16, c = 0.0407; d = 3.5, f = 10.32, g = 0.7759 | Calcareous coverage | Uzun Table 3 |
| Uzun SC logistic, Med | P = 0.00517, p = 0, b = 10, c = 40; d = 50, f = 32.81, g = 0.04715 | Calcareous coverage (50% plateau) | Uzun Table 3 |
| Site SSTs for Uzun | 25 °C (Eq), 17 °C (Med) | Reference temperatures | [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf); not stated by Uzun |
| Q10 slime / soft / calcareous | 4.2 / 1.5 / 2.3 | Stage 2 temperature scaling | Derived from Uzun + GloFouling SSTs |
| Q10 default (hard fouling) | 2 (range 1.8–2.2) | Stage 1 g_T | Derived from [Nasrolahi 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5007501/), Anil; Navy 2× ratio |
| Cold gate T_min (warm barnacles) | 12–15 °C, with floor about 0.1 | Recruitment gate | Nasrolahi; [Anil 1995](https://repository.ias.ac.in/99933); floor is an assumption |
| Boreal breeding threshold | Below about 7 °C monthly mean | *S. balanoides* season | [MarLIN](https://biotic.marlin.ac.uk/data/species/4223) |
| Warm clamp | 32 °C | g_T upper limit | Assumption (no measured T_max) |
| Salinity factor s(S) | 1 above 20; about 0.5 at 5 (euryhaline); 0 below about 1–2 | Recruitment and growth | Assumption from [Kim 2026](https://research.chalmers.se/en/publication/550324), Nasrolahi |
| Freshwater kill time, soft fouling | 3–4 h (tunicates); 2 h at S = 7 (mixed) | Freshwater cull event | [VLIZ](https://www.vliz.be/imisdocs/publications/ocrd/315982.pdf); [Ocean Sci.](https://os.copernicus.org/articles/14/661/2018/) |
| Settlement threshold | Local flow 1.9–2.4 cm/s; τ_wall 0.053–0.062 Pa | Physical basis of A(v) | [Larsson 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4963079/) |
| Settlement gate A(v) | 1 below 0.5 kn speed through water → 0 by 2 kn (logistic) | Recruitment | Derived; vendor 6 kn used only as an AIS "slow" band |
| Coastal propagule P(x) | 1 in port, anchorage and within 10–20 km of coast; floor beyond shelf | Recruitment | Assumption from [Hagerty](https://www2.whoi.edu/site/pinedalab/wp-content/uploads/sites/125/2021/03/Hagerty_et_al_MEPS.pdf) |
| Sailing accumulation δ | 0 (Uzun); sensitivity 0.1–0.3 | Stage 1 clock | Assumption |
| Stage 1 bootstrap slope | 0.0012 power per effective idle-day at 25 °C (±50%) | φ_h(E) | Derived from GloFouling trigger points |
| Calcareous onset (Eq) | Main logistic midpoint about 393 idle-days | Late acceleration | Uzun Table 3 |
| Foul-release release speeds | Soft/young 8–12 kn; cyprids about 20 kn; slime above 30 kn not removed | Stage 3 detachment | [Granhag](https://research.chalmers.se/en/publication/162881); [DTIC](https://apps.dtic.mil/sti/pdfs/ADA341101.pdf); [Newcastle](https://eprints.ncl.ac.uk/8060) |
| SPC polishing | 8.5 µm/month (0 kn), 17.2 (20 kn), 30 °C, TBT base case | Stage 3 film | [Kiil 2002](https://www.paint.org/wp-content/uploads/2021/09/jctJUNE02Kiil.pdf) |
| Coating response lags | About 20–30 d rising, 80–100 d falling; release ×0.5 for 30 → 15 °C | Stage 3 efficacy | Kiil 2002 |
| Coating service life | SPC about 5 yr; controlled-depletion polymer about 3 yr; conventional 12–18 months | Coating exhaustion | Uzun 2019 |
| Barnacle L∞ | About 18 mm basal diameter; life span about 511 d | Stage 3 size | [AmP](https://bio.vu.nl/thb/deb/deblab/add_my_pet/entries_web/Amphibalanus_amphitrite/Amphibalanus_amphitrite_res.html) |
| *Lepas* growth | 1–1.45 mm/day | Offshore exception | [UNSW](https://www.unsw.edu.au/news/2021/02/could-a-common-barnacle-help-find-missing-persons-lost-at-sea-) |
| FR → k_s | 0.007143·FR² + 13.36·FR + 30 µm (FR ≤ 70) | Observation | Uzun Eq. 17 |
| SC → k_s | 2.4669·SC² − 24.84·SC + 1065.7 (5–50%); 80·SC + 2000 (above 50%) | Observation | Uzun Eq. 18 |
| Schultz k_s scale | 30 / 100 / 300 / 1,000 / 3,000 / 10,000 µm | Class anchors | [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf) Table 1 |
| Biofilm k_s | 0.055·thickness·√SC | Stage 3 | Schultz 2015 via GloFouling |
| Roughness function | Nikuradse-type (Demirel 2017), κ = 0.42 | Granville, Schultz/Uzun scale | [Kim 2026 suppl.](https://research.chalmers.se/publication/551806/file/551806_AdditionalFile_e3f156e8.pdf) |
| Seawater ν | 1.19×10⁻⁶ m²/s (15 °C) | Granville Re | Prototype script |
| ITTC roughness allowance | 0.044[(k/L)^⅓ − 10Re^−⅓] + 0.000125; default k_S 150 µm | Coating AHR only | [ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf) |
| Post-cleaning floor | k_s = 40 µm (≈ FR 0.75; ≈ +4% ΔC_F/C_F) | In-water reset | GloFouling; derived |
| Post-recoat residual | About 26% skin friction above smooth (≈ 120 µm equivalent) | Baseline definition | [Hutchins 2025](https://marine2025.cimne.com/event/contribution/d56a1bba-ce56-11ef-94cb-000c29ddfc0c); equivalent derived |
| AHR at delivery or out-docking | 113–129 µm (historical); about 70 µm (modern, vendor) | Coating state reset | [Townsin](https://library.imarest.org/record/2291/files/2318.pdf); [AkzoNobel](https://maritime-executive.com/corporate/new-predictions-for-hull-roughness) |
| AHR drift | 20–40 µm/yr (historical); about 3 µm/yr (vendor) | Coating clock | Same |
| Calcareous remnant ρ | 0–0.3 | In-water reset | Uncalibrated assumption |
| Propeller k_P clean | 30 µm (ITTC); 40 µm after cleaning (GloFouling) | Propeller reset | ITTC 2017; GloFouling |
| Propeller drift | −2.6% η₀/yr; k_P → 100–300 µm over 1–2 yr | Stage 1 propeller | Ballegooijen via GloFouling; Rubert |
| Propeller calcareous η₀ loss | −14% (5 mm, 20%); −28 to −32% (7 mm, 25%) | Propeller cap | [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf) |
| Loading factor | (1 + 0.1·ΔR/R) | Power chain | Derived from Schultz |
| Docking interval | About 60 months (with intermediate in-water survey) or about 30 months; at most 36 months between bottom exams | Event prior | [IACS UR Z3](https://www.deutsche-flagge.de/de/redaktion/dokumente/dokumente-sonstige/ur-z3rev7.pdf) |
| Cleaning policies | Proactive: 20% trigger then 6-monthly; reactive: 40% then yearly | Simulated cleaning | GloFouling 2022 |
| Event recoveries (validation) | Dry-dock about 17%, in-water about 9% fuel | Validation target | [Adland 2018](https://ideas.repec.org/p/hal/journl/hal-03732129.html) |
| Fleet anchor | η_f = 0.917 (about 9%); ICCT variable factor 7% (2–11%) | Fleet-mean constraint | [IMO GHG4](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf) |
| Noise floor | About 7% (noon reports) | Identifiability | [CJSR](https://english.ship-research.com/en/article/doi/10.19693/j.issn.1673-3185.04395) |

## Open items to verify before coding

| # | Item | Why it matters | Where to resolve |
|---|---|---|---|
| 1 | Uzun Eq. 4 calcareous coefficient ("15", as text-extracted); point at which the derivative is evaluated in Eqs. 6 and 8; whether the fast equatorial logistic term is applied | Stage 2 fidelity, and reproducing the tanker's near-zero coverage | Typeset article; Uzun PhD thesis ([STAX](https://stax.strath.ac.uk/concern/theses/9019s247x?locale=en)) |
| 2 | Uzun test-site SSTs (17/25 °C are GloFouling's values) | All Q10 values derived here | Uzun thesis |
| 3 | Roughness function and constant B used by Schultz 2007 | Confirms the Nikuradse pairing inferred from the consistency check | Schultz 2007 *Biofouling* 23(5–6) |
| 4 | Demirel 2017 k_G table and Uzun 2017 "Mix" roughness functions | Barnacle height × coverage option; Uzun's 25% and 50% coverage branches | [Strathclyde data DOI](https://doi.org/10.15129/bc0b8d10-7719-4c6f-8d60-8427aafcbb70) |
| 5 | Demirel 2019 added-resistance diagrams | Independent check of the Granville lookup | [Strathprints 68297](https://strathprints.strath.ac.uk/68297) |
| 6 | Farkas 2021 relation between k_s and Δη₀ | Better propeller observation than the ITTC strip correction | Search for an open preprint ([CROSBI](https://www.bib.irb.hr/1092440)) |
| 7 | Primary source for the "about 6 kn" settlement figure | Confirms or retires the vendor threshold | I-Tech references |
| 8 | Growth of attached fouling while sailing (δ) and barnacle growth rate k_B(T) | Largest structural uncertainty in Stages 1 and 3 | Crisp & Bourget 1985; Centorrino and de Haas TU Delft theses |
| 9 | Residual calcareous fraction ρ after in-water cleaning; size of coating damage | In-water reset map | SERDP project results; cleaning-company inspection data |
| 10 | Rule for combining coating ΔC_F (ITTC) with fouling ΔC_F (Granville) | Avoids double counting the as-applied roughness | Literature on combined roughness, or calibration |
| 11 | Frictional share by ship type and Froude number | Hull penalty scaling where no resistance model exists | MAN "Basic Principles of Ship Propulsion" |
| 12 | IMO GHG4 SFOC load-curve coefficients | Fuel at the fouled load | IMO GHG4 Annex, or Nautilus engine module |
| 13 | Licences: OISST, GFW anchorages and port visits (and cargo-vessel coverage), MarineCadastre, DMA, EU MRV reuse; current WPI edition; GLORYS end date | Open-source redistribution | Provider terms pages |
| 14 | Global dry-dock and shipyard locations (OSM `man_made=dry_dock`, WPI repair codes) | Dry-dock detection outside the US | OSM extract; WPI field definitions |
| 15 | Salinity class for estuarine berths (Antwerp, Hamburg, Shanghai inland, Amazon, Great Lakes) | Freshwater cull events and the salinity factor | Port authority data, or GLORYS spot checks |
| 16 | Tin-free SPC polishing and release parameters; SPC dry-film thickness | Stage 3 coating lifetime | Yebra et al. 2006 *AIChE J.* |
| 17 | Numeric coverage-against-time tables from panel studies | Component calibration | Florida, Singapore and seven-site papers |
| 18 | Default coating mix by segment (coating type is not observable from AIS) | Choosing the parameter set; gating foul-release behaviour | Industry surveys; owner disclosures |
| 19 | Fleet-mean consistency with the IMO 9% and MRV validation | Prevents a systematic upward bias in modelled fuel | Nautilus modelled-tier calibration run |

## Conclusion

Three findings reshape the original plan.

First, the most consequential state is not the barnacle at all. It is the floor that each event leaves behind. On the steep part of the roughness curve, the difference between a 40 µm and a 120 µm residual is worth about 20 points of friction. Measured full-scale recoats sit at the high end of that range. The model's resets therefore matter more than the elegance of its growth law. Defining every penalty relative to the clean reference already embedded in the ship's speed–power curve is non-negotiable.

Second, the honest unit of time for fouling is a weighted idle-day near shore, not a calendar day. Once growth runs on such clocks, Uzun's two-site model generalises cleanly to tropical and brackish water. Linear interpolation of its parameters cannot do this.

Third, cleaning events cannot be observed for most of the fleet. So the dynamical system is only half of the model; the other half is the maintenance policy that closes the loop. Ensembles over that policy, plus anchoring the fleet mean to the IMO's MRV-validated 9%, will matter more to Nautilus's emissions numbers than any Stage 3 biology.

The practical path is to:

1. ship Stage 1 behind the same state-and-reset interface Stage 2 will use;
2. generate its observation curve from Stage 2 as soon as the Uzun ambiguities are settled;
3. treat Stage 3 as a research sandbox until someone publishes a temperature-dependent barnacle growth rate and a measured cleaning residual.
