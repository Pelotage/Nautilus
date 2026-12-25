# Biofouling Growth as a Dynamical System: Candidate Model Formulations (hull and propeller, with cleaning resets)

Research date: 2026-11-05. These notes build on `research_notes/Ocean freight emission drivers/biofouling_hull_condition.md`, which already covers penalty magnitudes by fouling class, the Schultz k_s scale, fleet-level estimates, regulation, and a short summary of Uzun et al. (2019). They do not repeat that material. They add four things:
1. the full equations and coefficient tables of Uzun et al. (2019), which I extracted from the open-access Strathprints PDF;
2. how GloFouling 2022 drove its 5-year scenarios;
3. coating (SPC) dynamics from Kiil et al.;
4. other growth forms and data-driven formulations, ending with candidate ODE structures.

Abbreviations:
- **SST**: sea surface temperature.
- **FR**: fouling rating.
- **SC**: surface coverage (%).
- **k_s**: equivalent sand-grain roughness height (µm).
- **ΔC_F**: added frictional resistance coefficient.

The search tool hit its usage limit near the end of the session. Some intended look-ups (barnacle Q10 values, settlement-rate models, explicit impulsive-ODE literature) could therefore not be run; they are listed under Gaps.

---

## 1. Uzun, Demirel, Coraddu & Turan (2019): exact equations, state variables, coefficients, roughness mapping, validation

### Takeaway
The Uzun model is a phenomenological, idle-time-driven curve fit, not a mechanistic ODE. Its parts are:
- **Fouling ratings:** three "half-Gaussian" curves (slime, non-shell, calcareous) in cumulative idle time.
- **Calcareous coverage:** a two-term logistic curve in idle time.
- **Temperature:** parameters are linearly interpolated in SST between two static-panel test sites (Equatorial and Mediterranean) for one SPC coating.
- **Accumulation:** rate × idle-time increments, summed over port stays.
- **Roughness:** FR and SC are mapped to k_s by piecewise polynomials, then Granville scaling gives ΔC_F.
- **What it ignores:** growth while sailing, detachment, and cleaning.

Every growth term can be rewritten exactly as an autonomous ODE, which suits a state-reset design (see Inferences).

### Cited Findings
All findings in this section come from [Uzun et al. 2019, accepted manuscript (Strathprints)](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf), published as *Ocean Engineering* 191:106432 ([TU Delft record](https://research.tudelft.nl/en/publications/time-dependent-biofouling-growth-model-for-predicting-the-effects/)). I extracted the PDF text and checked the layout of Eq. 7 from glyph positions.

**"Ideal" model, which the authors then simplify**
- Eq. 1: BG = f1(SST, psu, pH, v, I, S, t, m_t, σ, θ_c, R_t, η_c). The arguments are temperature, salinity, pH, flow speed, light, nutrients, exposure time, micro-texture, surface potential, contact angle, roughness, and coating performance.
- **Simplified to:**
  - Eq. 2: BG = f2(t, η_c)
  - Eq. 3: η_c = g(ΔSST), where η_c is the "antifouling coating performance parameter".
- **Justifications for the simplification:**
  - Light is roughly constant over drafts of 5–20 m.
  - Salinity (30–36 psu) and pH (7.74–8.4) vary little and sit within organisms' tolerances.
  - Nutrients and flow are taken as equal at every port.
  - Surface properties are absorbed into the coating-specific field-test parameters.

**Data**
- One SPC coating, tested on static immersion panels for 1–3 years at an Equatorial and a Mediterranean site.
- Panels were rated monthly to ASTM D6990-05 and D3623-78a, supported by image analysis.
- The data were supplied by a paint company and are not public.
- Coverage ratings use a Braun-Blanquet-like scale (Table 1):

| Coverage rating | Area covered |
|---|---|
| 0 | 0% |
| 1 | 0–2% |
| 2 | 3–5% |
| 3 | 6–25% |
| 4 | 26–50% |
| 5 | 51–100% |

**Three fouling classes and their maximum rating a**

| Type | Class | Max rating a |
|---|---|---|
| C | Slime | 20 |
| B | Non-shell organisms under 5 mm (weed, soft-bodied, very isolated barnacles) | 50 |
| A | Calcareous over 5 mm (barnacles, mussels, tubeworms) | 100 |

**Eq. 4, FR adapted from the paint company's Antifouling Performance Index (Silva et al. 2019):**
- FR = 0.2 × (area covered by slime) + 0.5 × (area covered by non-shell organisms under 5 mm) + 15 × (area covered by calcareous fouling over 5 mm).
- Areas are taken at the upper limit of each coverage-rating band.
- FR = 0 means clean; API = 100 means clean.
- Note: the "15" is as text-extracted. It is not consistent with a maximum of 100 if area is in %, so check the typeset PDF.

**Eq. 5, growth curve, a "half-bell" Gaussian:**
- FR = a·exp[−((t − t0)/τ)²], with the rating held at a once t ≥ t0 (saturation).
- t is the cumulative idle time. The nomenclature gives its unit as "Hour/Day"; the fitted values in Table 2 are clearly in days.
- t0 is the time at which the rating reaches its maximum, and τ is the half-width. Together (t0, τ) form the coating performance parameter η_c.
- The authors first expected a sigmoid, but found the Gaussian fit "better accuracy with less parameters".
- Seasonal scatter came from replicate panels immersed in different seasons. The fit averages this out deliberately.

**Table 2, SPC coating performance parameters (days)**

| Fouling type | Region | t0 | τ |
|---|---|---|---|
| Calcareous (A) | Equatorial | 379.4 | 187.2 |
| Calcareous (A) | Mediterranean | 726.4 | 129.7 |
| Non-shell (B) | Equatorial | 271.4 | 73.11 |
| Non-shell (B) | Mediterranean | 383.5 | 124.4 |
| Slime (C) | Equatorial | 87 | 37.08 |
| Slime (C) | Mediterranean | 271.9 | 99.31 |

**Eq. 6, accumulation over idle periods:**
- FR_tot = Σ_i (∂FR/∂t)_i · t_i.
- For idle period i, the "specific growth rate" ∂FR/∂t is computed from Eq. 5 using that region's (t0, τ), then multiplied by the period's duration t_i.
- The point at which the derivative is evaluated is not stated explicitly. The cumulative-idle-time reading is the natural one; see Gaps.
- In the validation, FR_tot was the sum of slime and non-shell ratings: 6.3 + 0.4 ≈ 6.7.

**Eq. 7, calcareous surface coverage (%), a two-term logistic:**
- SC = (P − p) / (1 + exp(b − c·t)) + d / (1 + exp(f − g·t)), with t the cumulative idle time in days.
- The fraction layout was verified from glyph positions in the PDF.
- The authors added this because FR (Eq. 4) does not resolve coverage (25% against 50%) for calcareous fouling.

**Table 3, logistic constants**

| Constant | Equatorial | Mediterranean |
|---|---|---|
| P | 100 | 0.00517 |
| b | 16 | 10 |
| c | 0.0407 | 40 |
| d | 3.5 | 50 |
| f | 10.32 | 32.81 |
| g | 0.7759 | 0.04715 |
| p | 3.101 | 0 |

- The text says the growth parameter interpolated with temperature is "b for Equatorial region and f for the Mediterranean region".

**Eq. 8, SC accumulation:** SC_tot = Σ_i (∂SC/∂t)_i · t_i, the same scheme as Eq. 6.

**Eq. 9, temperature dependence (the only environmental driver):**
- Linear interpolation or extrapolation of each coating parameter (t0, τ, b, f) in SST between the two test sites x and y:
  η_ca = [η_cy·(SST_a − SST_x) + η_cx·(SST_y − SST_a)] / (SST_y − SST_x).
- The test-site SSTs are not given in the paper. GloFouling 2022 used 25 °C (Equatorial) and 17 °C (Mediterranean) when running this model ([GloFouling 2022 §2.2.2](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)).

**Eq. 10, SST from latitude (NOAA climatology regression):**
- SST_a = 12.5 + 15·cos(latitude_deg / 28.64), with the cosine argument in radians.
- 90/28.64 ≈ π, so this gives 27.5 °C at the equator and −2.5 °C at the poles.
- The effect of longitude is neglected.

**Idle definition:** operational modes were split into "sailing (if the operation involves speed) and idle times (if there is no speed)". No numeric speed threshold is given.

**Roughness mapping**

Table 4 reproduces Schultz (2007): NSTM rating, k_s and Rt50. Table 5 is the authors' mapping:

| Condition | FR | k_s (µm) | Roughness function |
|---|---|---|---|
| SPC coating | 0 | 30 | Schultz 2007 |
| Slime | 0–20 | 30–300 | Schultz 2007 |
| Non-shell and very isolated barnacles (up to 5% SC) | 0–70 | 30–1,000 | Schultz 2007 |
| Calcareous at 25% SC | – | 2,000 | Uzun et al. 2017, "20% Mix" barnacle configuration |
| Calcareous at 50% SC | – | 6,000 | Uzun et al. 2017, "50% Mix" barnacle configuration |
| Calcareous at 100% SC | – | 10,000 | Schultz 2007, heavy calcareous |

- **Eq. 17:** k_s = 0.007143·FR_tot² + 13.36·FR_tot + 30 for 0 < FR_tot ≤ 70, and k_s = 30 when FR_tot = 0.
- **Eq. 18:** used whenever SC_tot > 5%:
  - k_s = 2.4669·SC² − 24.84·SC + 1065.7 for 5 < SC ≤ 50;
  - k_s = 80·SC + 2000 for 50 < SC ≤ 100.
- **Resistance:** k_s goes into Granville (1958, 1987) similarity-law scaling with the matching roughness function to get ΔC_F. Then C_T = C_F(1 + k0) + C_R + ΔC_F + C_AA (Eq. 13), and %ΔP_E = 100·ΔC_F / C_TS (Eq. 16).

**Validation 1: 176 m handymax tanker, one year (03/2012–03/2013), same SPC coating**
- Data: onboard 15 s data averaged to 15 min, filtered to calm water (wind under 3 kn, sea state under Beaufort 2, rudder within ±1°, and limits on rate of change).
- Clean-hull power prediction used Guldhammer–Harvald resistance plus an engine–propeller matching model.
- Results by case:

| Case | Condition | Samples | Relative error (REP) |
|---|---|---|---|
| A | Clean period | 76 | 1.8% |
| B | Fouled period, no fouling correction | 98 | 14.7% |
| C | Fouled period, with predicted ΔC_F | 98 | 2.7% |

- Predicted values at year end: FR_slime ≈ 6.3, FR_non-shell ≈ 0.4, SC_calc ≈ 4×10⁻⁶ % (that is, none), ΔC_F ≈ 32% at 14 kn.

**Validation 2: 258 m crude carrier, about 3 years, noon reports, about 322 idle days**
- Predicted: FR_slime ≈ 20, FR_non-shell ≈ 30, FR_tot ≈ 50, SC ≈ 2×10⁻³ %, ΔC_F ≈ 43%, and ΔP_E ≈ 25% at 15 kn after 3 years.
- A performance company reported about 21% ΔP_E as a period average. The model's time-averaged ΔP_E differed from it by about 4%.

**Limitations the authors state**
- Calibrated on static data only, because no dynamic data were available. Growth while cruising is ignored, on the reasoning that growth during idle periods outweighs it.
- Fouling detachment from ship speed or cleaning is neglected. The authors reason that shear stress on biocidal coatings cannot overcome adhesion (citing Oliveira & Granhag 2016).
- The model is "not/less suitable" for foul-release coatings.
- Two test sites with a single interpolation variable (SST) "would not precisely simulate real conditions".

**Related open material**
- Uzun's PhD thesis (Strathclyde 2019): [Pure record](https://pureportal.strath.ac.uk/en/studentTheses/the-development-of-time-dependent-biofouling-model-for-ships/); a STAX thesis download also appeared in search results ([STAX](https://stax.strath.ac.uk/concern/theses/9019s247x?locale=en)).
- Follow-up life-cycle assessment based on the model: [Pure](https://pureportal.strath.ac.uk/en/publications/life-cycle-assessment-of-an-antifouling-coating-based-on-time-dep/fingerprints/).

### Inferences
These derivations and calculations are my own and are not in the paper.

**Autonomous ODE form of Eq. 5**
- For t < t0, let u = (t − t0)/τ < 0. Then dFR/dt = −(2u/τ)·FR.
- Substituting u = −√(ln(a/FR)) gives:
  **dFR/dt = (2/τ)·FR·√(ln(a/FR)) for 0 < FR < a, and 0 at FR = a.**
- This is a "square-root Gompertz" law; the classical Gompertz law is r·N·ln(K/N). The state is FR itself, so a cleaning reset is simply FR ← FR_reset.
- In this form t0 enters only through the seed value FR(0) = a·exp(−(t0/τ)²). So the delay is encoded in the initial condition, and τ alone sets the rate.
- **Consequence:** the FR-state formulation and Uzun's cumulative-idle-time formulation (where the region's t0 also shifts the rate) diverge when the ship changes region. Pick one deliberately.
  - **Option 1:** keep an "effective biological age" state A, with dA/dt = 1 while idle, and FR = G(A).
  - **Option 2:** use the FR-state ODE with a temperature-scaled τ.

**Seed values FR(0) under the two regional parameter sets**

| Type | Equatorial | Mediterranean |
|---|---|---|
| Slime | 20·e^(−5.50) ≈ 0.08 | ≈ 0.011 |
| Non-shell | ≈ 5×10⁻⁵ | ≈ 4×10⁻³ |
| Calcareous | 100·e^(−4.11) ≈ 1.6 | ≈ 0 |

The non-zero calcareous seed suggests the authors did not add Type A FR into FR_tot. They handled calcareous fouling through SC instead, and the validation FR_tot equals slime plus non-shell.

**Each logistic term in Eq. 7 is an autonomous logistic ODE**
- With L_i = A_i / (1 + e^(b_i − c_i·t)), dL_i/dt = c_i·L_i·(1 − L_i/A_i), seeded at L_i(0) = A_i / (1 + e^(b_i)).
- **Equatorial:** a fast term (d = 3.5%, rate g = 0.776 /day, midpoint about 13 days) and a main term (96.9%, rate c = 0.0407 /day, midpoint 16/0.0407 ≈ 393 days).
- **Mediterranean:** a negligible term (0.005%) and a main term (d = 50%, rate g = 0.0472 /day, midpoint 32.81/0.04715 ≈ 696 days), saturating at 50%.
- This explains the Mediterranean "plateau at small calcareous fouling" in GloFouling.

**Implied temperature sensitivity**
- Treat 1/t0 as a rate and assume the test sites are 25 °C and 17 °C (the GloFouling values).
- The implied Q10 = (t0,Med / t0,Eq)^(10/8) is:
  - slime: 3.125^1.25 ≈ **4.2**
  - non-shell: 1.413^1.25 ≈ **1.5**
  - calcareous: 1.915^1.25 ≈ **2.3**
- These give usable Q10 or Arrhenius priors for a temperature-scaled rate model.

**Linear interpolation in SST breaks down when extrapolated** (my arithmetic, same site-temperature assumption)

| Parameter | Slope | Consequence |
|---|---|---|
| Slime t0 | −23.1 d/°C | Reaches 0 at about 28.8 °C |
| Slime τ | −7.8 d/°C | Reaches 0 at about 29.8 °C |
| Calcareous t0 | −43.4 d/°C | Reaches 0 at about 33.7 °C |
| Calcareous τ | +7.2 d/°C | Rises with temperature; reaches 0 near −1 °C |

- Real tropical SSTs of 29–31 °C would therefore produce non-physical parameters.
- For the engine: clamp to the 17–25 °C range, or replace the linear rule with multiplicative Q10 scaling of the rates (1/t0, 1/τ, c, g).

**Mapping continuity:** Eqs. 17 and 18 are nearly continuous at their joins. k_s(FR = 70) ≈ 1,000 µm; k_s(SC = 25) ≈ 1,986; k_s(SC = 50) ≈ 5,991 from the quadratic and 6,000 from the linear branch. They can serve as an observation function y = h(x).

### Gaps
- **Test-site temperatures.** The exact SST_x and SST_y used to fit Eq. 9 are not stated in the paper. 17 °C and 25 °C come from GloFouling's application.
- **Derivative evaluation point in Eqs. 6 and 8.** This is ambiguous. Under the cumulative-idle-time reading, an Equatorial-like ship with more than about 20 idle days should reach about 3.5% SC from the fast logistic term. The tanker's reported SC of about 4×10⁻⁶ % cannot easily be reproduced from Table 3. Either the evaluation point differs or the fast term is applied differently. The PhD thesis may resolve this; I did not download it.
- **Eq. 4 coefficient.** The calcareous coefficient (15) needs checking against the typeset article.
- **Underlying data.** The panel data and Figs. 1–3 (raw ratings against time) are proprietary. Only the fitted parameters are public.
- **Granville roughness functions.** The functional forms used (Colebrook-type for barnacles) were not reproduced in numeric form in the paper text.

---

## 2. IMO GloFouling 2022 (5-year bulk carrier scenarios): which growth model drove it, its form and parameters

### Takeaway
The GloFouling time-based scenarios are a direct application of Uzun et al. (2019b):
- one SPC coating;
- SST fixed at 25 °C (Equatorial) or 17 °C (Mediterranean);
- growth driven by cumulative idle time.

It adds two things on top: an explicit partial-reset rule (cleaning returns the hull or propeller to k_s = 40 µm, a "slightly deteriorated" surface), and a separate propeller state using the same growth model, mapped to efficiency loss through Farkas et al. (2021) CFD results. It is a hybrid system with impulsive partial resets at scheduled times.

### Cited Findings
All findings in this section come from [GloFouling 2022 §2.2.2, Tables 11–13](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf).

**Growth model**
- "The time-dependent biofouling growth model of Uzun et al. (2019b) was adopted… [it] takes into account the seawater temperature… temperatures of 25°C and 17°C were used for the Equatorial and Mediterranean regions."

**Vessel (Table 11)**
- Bulk carrier, 40,000 dwt, 179 m × 28 m, design draft 10.6 m.
- Wetted surface 7,350 m², SPC coating, 14 kn, bunker C.
- Clean consumption 20.4 t/day.
- Over 5 years: 556 idle days (including port stays) and 1,271 operating days.
- The engine power is printed as "6.6 kW", an evident typo.
- The operating profile is virtual.

**Assumptions (Table 13)**
1. Holtrop et al. (1982) resistance; C_T,rough = C_TS + ΔC_F, with ΔC_F from Granville extrapolation.
2. Hull growth follows Uzun (2019b), homogeneous over the whole hull; the unfouled hull is a typical as-applied AF surface.
3. After a hull cleaning, the hull becomes "a slightly deteriorated AF coating (i.e. k_s = 40 µm)".
4. Propeller growth follows the same Uzun model, homogeneous. Efficiency loss is estimated "following the results of Farkas et al. (2021)".
5. After a propeller cleaning, k_s = 40 µm ("slightly damaged propeller surface").
6. An ultrasonic system keeps the propeller always clean.
7. "Always clean" is an ideal reference.

**Cleaning schedules (Table 12)**
- Hull and/or propeller cleaning at years 3 and 4 (the "reactive" case).
- Proactive cleaning at 1.5, 2, 2.5, 3, 3.5, 4 and 4.5 years.

**Propeller efficiency loss (Equatorial)**

| Scenario | Efficiency loss |
|---|---|
| No propeller measure | −13% by year 5 |
| Propeller cleaning at years 3 and 4 | −8% before first clean, then within 6% |
| Proactive cleaning | −3% before first clean, then within 2.5% |

- In the "Always clean" scenario a small constant ΔC_F remains from the roughness of the applied coating.

**Farkas et al. (2021) citation:** "The impact of biofouling on the propeller performance", *Ocean Engineering* 219:108376, cited in [Zinati et al., Polish Maritime Research 2023](https://reference-global.com/download/article/10.2478/pomr-2023-0059.pdf). It uses Grigson/Colebrook-type roughness functions for hard fouling and biofilm (same source).

**Roughness-mapping formulas reproduced in GloFouling §1.3.1** (useful for the richer models in §7). [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Biofilm (Schultz et al. 2015):** k_s = 0.055·k_biofilm·√(%SC_biofilm), where k_biofilm is the biofilm thickness and %SC_biofilm its coverage.
- **Barnacles (Demirel et al. 2017b):** equivalent Grigson roughness
  k_G = −17.53 − 8.128·SC + 0.6957·h + 0.4501·SC² + 0.4165·SC·h − 14.81·h² − 0.00548·SC³ + 0.000456·SC²·h + 0.937·SC·h²,
  with h the barnacle height (mm) and SC the coverage (%).
- **Light calcareous tubeworm surface (Monty et al. 2016):** Ra = 94 µm, k_s = 325 µm.
- **Townsin et al. (1990) AHR formula:** recognised as valid only for unfouled coatings with Rt50 below 230 µm. The ITTC standard AHR is 150 µm. The formula itself is an image in the PDF and was not text-extractable.

### Inferences
- GloFouling's structure is: state x = (hull growth clock or rating, propeller growth clock or rating), driven by idle time with fixed SST; at scheduled times τ_k, x is reset to the state corresponding to k_s = 40 µm, not to the as-applied 30 µm.
- This is a standard impulsive (measure-driven) differential equation with partial reset. To implement the reset in the FR-state ODE of §1, invert Eq. 17 to get the FR at k_s = 40 µm: FR ≈ 0.75 (FR such that 0.007143·FR² + 13.36·FR + 30 = 40).
- Applying the hull-SPC-calibrated growth curve to a propeller (normally uncoated metal) is an assumption the report does not justify. Propeller fouling dynamics should be treated as weakly constrained.

### Gaps
- The Farkas et al. (2021) relation between k_s (or fouling class) and Δη₀ was not retrieved in numeric or functional form. It is in a paywalled Ocean Engineering article; check for an open preprint.
- The GloFouling idle-day time series (Fig. 6) is only available as a figure.

---

## 3. Other growth and time models: logistic, Gompertz, succession, barnacle growth, settlement, temperature dependence

### Takeaway
I found no peer-reviewed, ship-scale multi-compartment succession ODE (biofilm → algae → calcareous) with published parameters. Usable building blocks exist:
- **Uzun 2019:** three parallel class curves (half-Gaussian and logistic) with an implied Q10 of about 1.5–4.2.
- **Stochastic biofilm establishment** with exponentially distributed waiting times whose mean grows exponentially with surface biocide concentration (Sinclair et al. 2022).
- **Barnacle size-at-age data:** a Dynamic Energy Budget entry for *Amphibalanus amphitrite* (ultimate basal diameter about 18 mm, life span about 511 days) and a Brody–von Bertalanffy fit (Simpson & Hurlbert 1998).
- **Historical linear drag allowance:** about 0.25–0.5% per day (already in the earlier notes).

### Cited Findings

**Sinclair et al. (2022), *Frontiers in Microbiology* 13:920014: stochastic agent-based model of microbial colonisation of an antifouling (AF) surface.** [PMC9551280](https://pmc.ncbi.nlm.nih.gov/articles/PMC9551280/)
- **Structure:** a 1-D stack of microhabitat slices (δz = 1 µm, lateral area 0.5 × 0.5 mm).
- **Biocide gradient:** c_i = c_max·e^(−α(i+½)δz), with c_max = 5 ppm and α = 0.01 µm⁻¹.
- **Immigrant tolerance (MIC, minimum inhibitory concentration):** log-normal, μ = 2.48, σ = 0.71, mean 3.179 ppm. 16% of immigrants have MIC above c_max.
- **Growth or kill rate:** φ(c, MIC) = r_max·(1 − 6(c/MIC)² / (5 + (c/MIC)²)), with r_max = 0.083 h⁻¹. Below MIC the per-capita growth is φ·(1 − N/K), with K = 550.
- **Other rates:** background death 0.018 h⁻¹, immigration 20 h⁻¹, migration 0.1 h⁻¹, detachment 0.22·r_max. The transition to biofilm occurs at N* = 0.75K.
- **Two-stage dynamics:** a loosely attached pre-biofilm phase, then a stochastic transition after which the biofilm grows roughly linearly in time.
- **Establishment probability:** 100 of 625 runs (16%) established within 6 months.
- **Waiting times are exponential**, p_s(t) = e^(−t/t_f), which is Poisson-like and memoryless.
- **Coating dependence:** the mean establishment time t_f **increases exponentially with c_max**. It decreases with more resistant immigrants and higher immigration, and increases with detachment rate and with N*/K.
- **Caveat:** the authors say many parameters are poorly constrained by data (for example the resistant fraction).

**Barnacle individual growth**
- **AmP Dynamic Energy Budget (DEB) entry for *Amphibalanus amphitrite*** (model type "abj", fit error MRE 0.036). [AmP entry](https://bio.vu.nl/thb/deb/deblab/add_my_pet/entries_web/Amphibalanus_amphitrite/Amphibalanus_amphitrite_res.html)
  - Settlement about 8 days after birth.
  - Basal diameter about 0.25 cm at metamorphosis and about 0.75 cm at puberty.
  - Ultimate basal diameter 1.85 cm observed (1.78 predicted).
  - Life span about 511 days.
  - Ultimate wet weight about 4.7 g.
  - Pseudo-data are at T_ref = 20 °C, with energy conductance v = 0.02 cm/d and κ ≈ 0.99 fitted.
  - Basal-diameter-against-time data for four individuals come from Simpson & Hurlbert (1998).
  - Reproduction requires temperatures above 15 °C.
  - The Arrhenius temperature and von Bertalanffy rate were not displayed on the page I retrieved.
- **Simpson & Hurlbert (1998), *Hydrobiologia*:** fitted a Brody–Bertalanffy growth model to *Balanus amphitrite* in the Salton Sea. Growth was fastest at 48 g/L and slowest at 65 g/L salinity. This is a salinity, not temperature, gradient. [Springer](https://link.springer.com/article/10.1023/A%3A1003283709665)
- **Temperature effects on *Amphibalanus improvisus* (Baltic):**
  - Nauplii developed faster at intermediate and high temperatures across 12, 20 and 28 °C. [Åbo Akademi record](https://research.abo.fi/en/publications/being-young-in-a-changing-world-how-temperature-and-salinity-chan/)
  - Juvenile growth was hardly affected by warming from 20 to 24 °C, or by raised pCO₂, over 8–12 weeks. [Catalogue record](https://vufind-test.katalog.k.utb.cz/SummonRecord/FETCH-LOGICAL-c316t-3fbe233dfe96c6542235f91aced611e875ef3c234c588cb5f211f20edebec2613)
  - These come from search-result summaries, not full texts.

**Uzun's justification for temperature dominance** cites Crisp & Bourget 1985, Qiu & Qian 1998, Thiyagarajan et al. 2003, Epelbaum et al. 2009 and Farhat et al. 2016, and notes that no salinity-growth-rate model exists (citing Darvehei et al. 2018). [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

**Theses with growth-dynamics models (not retrieved; only search-snippet information)**
- **Centorrino, TU Delft MSc**, "Full-Scale CFD Analysis and Growth Dynamics Modelling of Soft Biofouling Effects on Ship Resistance". Inputs: light, SST, draft and nutrients. Temperature and nutrients were found more relevant to growth than light intensity or draft. [TU Delft repository](https://repository.tudelft.nl/record/uuid:50f57ef5-7fb4-4e0f-b57e-c54410625ece)
- **de Haas et al., TU Delft**, "Power Increase due to Marine Biofouling: a Grey-box Model Approach". It combines an experimental roughness-growth model with a neural network for a superyacht. [TU Delft repository](https://repository.tudelft.nl/record/uuid:1a9230f0-f4bf-409d-9600-f46449e97c5f)
- The TU Delft repository refused connections during this session, so neither thesis's equations were obtained.

### Inferences
**Succession as a compartment model.** Uzun's three classes have ordered delays at both sites (t0: slime < non-shell < calcareous, that is 87 < 271 < 379 days Equatorial and 272 < 384 < 726 days Mediterranean). They can be read as a parallel-delay approximation of succession. A sequential-compartment alternative:
- dS/dt = r_S(T)·S·(1 − S/S_max) for slime (biofilm) coverage;
- dW/dt = r_W(T)·W·(1 − (S+W)/1)·φ_W(S), with soft-fouling settlement facilitated by biofilm through φ_W;
- dC/dt = r_C(T)·[σ0 + C]·(1 − C/C_max), for calcareous coverage with a settlement seed σ0.
- Rates scale as r_i(T) = r_i,ref·Q10_i^((T − T_ref)/10).
- Use Q10 ≈ 4.2 (slime), 1.5 (soft), 2.3 (calcareous) from §1 until better priors are found.

**Barnacle size as a separate state** (enables the Demirel k_G(h, SC) mapping): a temperature-scaled von Bertalanffy law
- dL/dt = k_B(T)·(L∞ − L), with L∞ ≈ 18 mm basal diameter (AmP).
- k_B is not available from what I retrieved.
- Height-to-diameter allometry is needed to get h; not sourced.

**Biofilm onset as a hazard.** Sinclair's result suggests treating biofilm onset as a hazard λ = 1/t_f that decreases exponentially with surface biocide concentration. In a deterministic engine, use the expected-value form: d(onset probability)/dt = λ(c_surf)·(1 − P). This couples coating state to fouling onset.

### Gaps
- No Q10 or Arrhenius values for barnacle growth or settlement were obtained from primary literature. The search tool hit its usage limit before targeted searches on Crisp & Bourget 1985 or thermal performance curves could run.
- No settlement or recruitment rate models (larval supply × settlement probability × speed or shear gating) were retrieved.
- No published multi-compartment ship-hull succession ODE with fitted parameters was found.
- Centorrino's and de Haas's equations were not accessed.

---

## 4. Coating models: SPC polishing and biocide leaching dynamics (Kiil, Dam-Johansen, Yebra) and the coupling to fouling onset

### Takeaway
The DTU/Hempel SPC model is a moving-boundary reaction–diffusion model with two fronts: a dissolving pigment front and an eroding polymer front. The leached layer between them sets the biocide release. It responds to temperature, pH, salinity and ship speed with lags of about 20–100 days, so the coating rarely reaches steady state on a trading ship. Speed enters through a single adjustable parameter X_max, the polymer surface conversion at which erosion occurs. It is lower at higher speed, so a speed increase instantly strips part of the leached layer, which is an impulsive event.

These papers do not couple coating state to fouling growth.

### Cited Findings
Unless marked otherwise, findings come from [Kiil, Dam-Johansen, Weinell, Pedersen & Arias Codolar (2002), "Dynamic Simulations of a Self-Polishing Antifouling Paint Exposed to Seawater", *J. Coatings Technology* 74(929):45–54, free PDF](https://www.paint.org/wp-content/uploads/2021/09/jctJUNE02Kiil.pdf).

**Model structure**
- **Paint:** TBT-methacrylate/MMA active binder, a BMA/MMA retarder, and Cu₂O pigment.
- **Rate steps:**
  - Cu₂O dissolution at the pigment front: ½Cu₂O + H⁺ + 2Cl⁻ ⇌ CuCl₂⁻ + ½H₂O, and CuCl₂⁻ + Cl⁻ ⇌ CuCl₃²⁻;
  - hydrolysis of the binder throughout the leached layer (Polymer–COO–TBT + Na⁺ + Cl⁻ → Polymer–COO⁻Na⁺ + TBTCl);
  - erosion when the surface conversion reaches X_max;
  - effective diffusion through the leached layer;
  - external mass transfer.
- **Assumptions:** dissolution is fast relative to diffusion, so it occurs only at the front; the pigment volume concentration is above percolation but below the critical value (CPVC about 57 vol%); there is no water swelling.
- **Adjustable parameter:** X_max is the only one. All other constants (diffusivities, rate constants, activation energies, solubilities) come from the literature. The full equations are in Kiil et al. (2001), *Ind. Eng. Chem. Res.* 40(18):3906 ([DTU Orbit](https://orbit.dtu.dk/en/publications/analysis-of-self-polishing-antifouling-paints-using-rotary-experi/)). That paper validated the model on rotary experiments; it matched 2 of 3 paints, and the third failed because of polymer swelling.

**Base case (Table 1)**
- Seawater: 30 °C, pH 8.2, NaCl 0.55 M, 20 kn.
- Paint: 40% Cu₂O, 54% active binder, 6% retarder (by solids volume).

**Speed dependence**
- X_max = 0.75 at 20 kn and about 0.96 at 0 kn; "the higher the speed of the ship the lower the value of X_max".
- External mass transfer at 0 kn is modelled as diffusion from a slab into stagnant liquid. At 20 kn the model is insensitive to the mass-transfer coefficient.

**Polishing rates**
- Stable rates are **17.2 µm/month at 20 kn** and **8.5 µm/month at 0 kn**. Transient rates range from 0 to about 32 µm/month.
- There is no polishing for the first 13 days, while hydrolysis brings the surface conversion from 0 to 0.75.
- After a 20 → 0 kn speed drop, polishing stops for 20 days (the time for conversion to rise from 0.75 to 0.96). It then resumes, and the new steady state is reached after about 80 days.
- After a 0 → 20 kn speed rise, about 60% of the leached layer is washed off instantly (9.3 → 3.8 µm), then regrows to 7.2 µm in about 30 days.

**Temperature response**
- Dropping from 30 to 15 °C slows polishing and grows the leached layer to about 14 µm. Growth takes about 2 months, and a stable thickness takes about 100 days. The cause is that pigment dissolution has a lower activation energy than hydrolysis.
- Biocide release rates drop instantly to about half.
- Rising from 15 to 30 °C restores the layer to about 7 µm within 20–30 days.

**Combined drop** (30 → 15 °C and 20 → 0 kn): the leached layer grows from 7.2 to 23.2 µm over about 300 days.

**pH and salinity**
- pH 8.2 → 7.8: leached layer 7.2 → 10.6 µm in about 30 days. Cu₂O dissolution rate is proportional to [H⁺].
- NaCl 0.55 → 0.28 M: 7.2 → 4.9 µm in about 30 days.

**Simulated route** (northern Europe at 10 °C to tropics at 30 °C, 2-day port stays)
- Leached layer 6–13 µm.
- TBTCl release 3–22 µg/cm²/day; Cu²⁺ release 36–126 µg/cm²/day, a variation by a factor of 3–7.
- Release is highest in the tropics, "where the fouling is most severe".

**Coupling to fouling:** whether the speed-induced stripping of the leached layer also removes fouling "is not known". The paper has no fouling model.

**Later work**
- The parameter study (Kiil et al. 2002, *Chem. Eng. Res. Des.* 80(A1):45) found that pigment solubility and diffusivity dominate and particle size matters little. [DTU Orbit](https://orbit.dtu.dk/en/publications/mathematical-modelling-of-a-self-polishing-antifouling-paint-expo/)
- Yebra, Kiil, Dam-Johansen & Weinell (2006, *AIChE J.*, doi 10.1002/aic.10787) extended the approach to tin-free chemically active paints and found significant differences between AF technologies in leaching and polishing. Only the abstract was seen. [Zendy](https://zendy.io/title/10.1002/aic.10787)

**Coating service lives:** SPC about 5 years, controlled-depletion polymer about 3 years, conventional coatings 12–18 months. Foul-release coatings self-clean only at speeds above about 15 kn and need high activity. [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

### Inferences
A reduced-order coating state suitable for an engine can be built from the Kiil numbers.
- **Remaining film thickness D (µm):**
  dD/dt = −p(v, T), with p ≈ 8.5 µm/month idle and 17.2 µm/month at 20 kn (Kiil base case, 30 °C), scaled down at lower T.
  Coating exhaustion (D → 0) then triggers a loss of efficacy.
  Typical as-applied SPC thickness was not sourced. It is needed to turn polishing rate into a lifetime and to cross-check against the about 5-year life.
- **First-order lag on release efficacy E:**
  dE/dt = (E_ss(T, v) − E)/T_lag.
  - E_ss(30 °C) is about 2× E_ss(15 °C).
  - T_lag is about 20–30 days for increases and about 80–100 days for decreases.
  - On a speed increase, the leached layer is reduced by about 60% instantly (an impulse).
- **Coupling to fouling:** E gates the fouling growth rates, for example r_i,eff = r_i(T)·(1 − E)^n or r_i·exp(−β_i·E), following Sinclair's exponential dependence of establishment time on c_max. β_i is uncalibrated.
- Kiil's base case is a TBT paint, banned from 2008 (as the paper itself notes). Absolute rates for modern Cu-acrylate or silyl SPCs will differ; Yebra 2006 is the relevant source for tin-free paints.

### Gaps
- I did not retrieve the full equation set of Kiil et al. (2001, *IECR*): moving-front ODEs, hydrolysis kinetics and Arrhenius parameters. It appears paywalled.
- The Yebra (2006) tin-free model parameters were not retrieved.
- I found no published model that couples coating release-rate dynamics to fouling growth on ships.

---

## 5. Data-driven degradation models of ship performance against time since cleaning

### Takeaway
Most data-driven studies do not fit an explicit parametric growth curve. They put "days since cleaning" (DSC), days since dry-dock, hours in speed bands, or anchorage days since cleaning into a fuel or power regression or ML model, and read the fouling effect by setting those covariates back to zero.

Where trends are reported:
- **Shape:** linear in time, or non-monotone (fast early increase, then a later jump).
- **Rate:** about 20% extra power after about 300 days since cleaning in one synthetic benchmark.
- **Dry-dock cycle:** 30–50% power rise per dry-dock cycle on one Japanese ship.

I found no study showing that an exponential form fits better than linear or saturating forms.

### Cited Findings

**Ward, Thormann, Wharton & Zemkoho (2026), "Data-Driven Hull-Fouling Cleaning Schedule Optimization to Reduce Carbon Footprint of Vessels"** (arXiv 2602.11248, 11 Feb 2026). [arXiv abs](https://arxiv.org/abs/2602.11248); [HTML](https://arxiv.org/html/2602.11248v1)
- **Data:** hourly sensor data from ten sister tramp vessels over more than 1,000 voyages (the abstract says nine), plus cleaning reports and Open-Meteo weather.
- **Fouling covariates** (the "vector of biofouling measures"):
  - days since in-water survey (DSIWS);
  - days since dry-dock maintenance (DSDDM);
  - DSC, the days since the most recent of either;
  - hours spent in speed ranges since cleaning, "to account for self-polishing effects";
  - HaS0, anchorage time since cleaning, inspired by de Haas et al. (2023);
  - a counter for data gaps.
- The authors credit Bakka et al. (2022) and Laurie et al. (2021) with suggesting DSC as the fouling proxy.
- **Models compared:** linear regression, LASSO, random forest, extra trees, XGBoost, kNN, MLP and SVR. SHAP values are used for interpretation.
- **Explicit state reset:**
  - b_j is the cumulative fouling measure before voyage j, and B_j is the fouling accumulated over voyage j;
  - b_j resets to 0 if the ship is cleaned beforehand, otherwise b_j = b_(j−1) + B_(j−1).
  - The schedule is optimised by dynamic programming, assuming fuel use is monotone in fouling.
- **Result:** up to 5% fuel reduction over 4 years, including the cost of 1–2 extra cleanings.

**Goren Huber et al. (2017):** linear regression on log fuel consumption, with propeller polishing, hull cleaning and dry-dock features embedded in a mixed-integer linear programme for maintenance. Cited in Ward et al.; not retrieved. [arXiv HTML](https://arxiv.org/html/2602.11248v1)

**Japanese observed-data study (Tokyo University of Marine Science and Technology), one ship, 2011–2020**
- Power demand rose about 30–50% after each dry-dock.
- The rise was concentrated in the 0–60-day and 300–360-day windows after docking.
- Speed–power curves for each fouling condition were fitted by ordinary least squares on an ITTC form.
- From a search summary. [Kaiyodai PDF](https://www2.kaiyodai.ac.jp/~kifune/ja/research-themes/reseach-themes_3_pitch%20propeller/Analysis%20of%20Biofouling%20Influence%20on%20Hull%20and%20Propeller%20Based%20on%20Observed%20Ship%20Data%20(1).pdf)

**Tree-based hull and propeller degradation (NTUA), *Applied Sciences* 14(20):9363**
- The KPI is expected against measured shaft power under the same conditions.
- In synthetic data, 300 days since hull cleaning meant an average +20.5% power.
- From a search summary. [MDPI](https://www.mdpi.com/2076-3417/14/20/9363)

**SA Agulhas II:** a deterministic performance model used to separate hull and propeller degradation from environmental effects. It found a cyclic deterioration–recovery pattern. [Stellenbosch](https://scholar.sun.ac.za/handle/10019.1/130430)

**Linear growth assumption** in an industry cleaning-frequency study: "a conservative linear increase in fuel consumption over time"; optimum six cleanings in two years. **[VENDOR]** [Caterpillar case study](https://wwwawsqaext.cat.com/en_US/support/operations/cat-connect-solutions/energy-transportation/customer-stories/marine/marineassetintelligenceoptimizeshullcleaningfrequency.html)

**Fixed-effects regression on noon reports**, with an economic cleaning-interval optimisation: 0.3–1.4% savings over 3 years. [NHH thesis](https://openaccess.nhh.no/nhh-xmlui/handle/11250/2982783?show=full)

**Uzun's 258 m case:** the performance company's ΔP_E rose linearly because it was a period average. Uzun's model trajectory was step-like and driven by idle time, and the averages agreed within about 4%. [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

### Inferences
- **Calibration.** Data-driven work supports cumulative exposure counters as the observable driver: days since cleaning, idle or anchorage hours, and hours in low-speed bands. In ODE terms these are integrals of indicator functions, ∫1[v < v_idle]dt. So a growth ODE whose time variable is "effective exposure" (idle time × temperature factor) can be calibrated against fleet data in the same way. Fit the k_s-to-power mapping, or directly a power multiplier φ(x), to noon or sensor residuals.
- **Default shape.** Given about 5–7% noon-report noise (earlier notes), a linear or saturating-exponential φ(t_exposure) is likely all that can be identified from typical data. A richer mechanistic structure would be prior-driven rather than data-identified.

### Gaps
- I did not retrieve Coraddu et al., Adland et al. (beyond the earlier notes), Gupta et al. or Laurie et al. (2021) functional forms or fitted coefficients. The search tool limit was reached before targeted searches.
- I did not check the de Haas et al. (2023) anchorage-days result in the primary source.

---

## 6. Hybrid and impulsive dynamical-system treatments with cleaning resets (full or partial)

### Takeaway
No paper found frames biofouling explicitly as an impulsive ODE. Three published models nonetheless implement resets:
- **GloFouling 2022:** partial reset of hull and propeller to k_s = 40 µm, deterministic schedules.
- **Ward et al. 2026:** full reset of a cumulative fouling vector to 0, with the cleaning schedule as the decision variable in a dynamic programme.
- **Kiil 2002:** an implicit impulsive event in the coating state, where a speed increase instantly removes about 60% of the leached layer.

Uzun 2019 contains no reset and no detachment.

### Cited Findings
- **GloFouling 2022:** cleaning leaves "a slightly deteriorated AF coating (i.e. k_s = 40 µm)" on the hull and "a slightly damaged propeller surface (i.e. k_s = 40 µm)" on the propeller, then growth restarts under the same model. Proactive cleaning starts at the 20% power-penalty point and repeats every half year. [GloFouling 2022 Tables 12–13](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Ward et al. 2026:** b_j = 0 if cleaned before voyage j, else b_j = b_(j−1) + B_(j−1). Dry-dock and in-water cleaning are distinguished in the covariates (DSDDM, DSIWS) but combined in DSC. [arXiv](https://arxiv.org/html/2602.11248v1)
- **Kiil 2002:** a 0 → 20 kn step causes the instantaneous removal of the leached layer down to the depth where conversion equals the new X_max (9.3 → 3.8 µm). The authors exclude this "(hypothetical) infinite polishing rate" from plots. [Kiil et al. 2002](https://www.paint.org/wp-content/uploads/2021/09/jctJUNE02Kiil.pdf)
- **Uzun 2019:** "The cleaning phenomenon was neglected". [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)
- **Earlier notes:** barnacle base plates often remain after cleaning, and reactive cleaning can remove coating. Both are arguments for partial reset and coating damage at cleaning events. See `biofouling_hull_condition.md` §6 (GloFouling, I-Tech).

### Inferences
**Recommended formalism: an impulsive (jump) ODE.**
- Continuous flow: ẋ = F(x, u(t)), where u = (idle indicator, SST, speed).
- Jumps: x(τ_k⁺) = R_k(x(τ_k⁻)) at cleaning events τ_k.
- **Reset maps:**
  - **In-water hull cleaning, partial:** fouling states go to residual values (FR → FR(k_s = 40 µm) ≈ 0.75; SC → ρ·SC, where ρ is a residual base-plate fraction, uncalibrated). Optionally the coating thickness D falls by ΔD (coating damage), and the roughness floor k_s,min rises.
  - **Dry-dock with recoat, full:** fouling goes to 0, D goes to D0, E goes to E0, and k_s,base returns to about 30 µm. Townsin-type AHR deterioration of about 20–40 µm/yr before full recoat is in the earlier notes.
  - **Propeller polish:** propeller state goes to k_s = 40 µm (GloFouling). It is independent of the hull state.
- **Speed-induced coating strip (Kiil):** a jump in the coating leached-layer state when v crosses upward. This is optional.
- Hull and propeller should be separate state blocks sharing the same exogenous inputs u(t). The propeller has no coating state, or a "bare metal" efficacy of 0.

### Gaps
- No empirical study was found quantifying the residual fraction after in-water cleaning, by fouling type, in a form usable for ρ.
- The search limit prevented a targeted search for impulsive or hybrid ODE fouling models in the operations-research or control literature.

---

## 7. Recommended candidate model structures, simplest to richest, with literature parameters

### Takeaway
These are three nested structures. Model A (one exposure state) is identifiable from data and is the recommended default. Model B reproduces Uzun and GloFouling and is the best-documented literature model. Model C adds coating state and sequential succession; it is more physical but largely uncalibrated.

All three use idle time with temperature weighting as the driver, separate hull and propeller blocks, and impulsive resets.

### Cited Findings
These are the parameter sources the candidates draw on; derivations are in §§1–6.
- **Uzun Tables 2 and 3, Eqs. 5, 7, 9, 10, 17, 18.** [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)
- **Reset to k_s = 40 µm; separate propeller block; SST of 25 and 17 °C.** [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Polishing rates and lags.** [Kiil et al. 2002](https://www.paint.org/wp-content/uploads/2021/09/jctJUNE02Kiil.pdf)
- **Biofilm hazard dependence on biocide.** [Sinclair et al. 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9551280/)
- **Barnacle ultimate size.** [AmP](https://bio.vu.nl/thb/deb/deblab/add_my_pet/entries_web/Amphibalanus_amphitrite/Amphibalanus_amphitrite_res.html)
- **Biofilm and barnacle roughness mappings** (Schultz 2015; Demirel 2017b). [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Exposure-counter covariates and DP with reset.** [Ward et al. 2026](https://arxiv.org/html/2602.11248v1)

### Inferences

**Model A: one-state exposure model (recommended default)**

States:
- **Hull:** x_h ∈ [0, 1], a normalised fouling index.
- **Propeller:** x_p ∈ [0, 1], with the same form.

Dynamics:
- Temperature-weighted exposure rate: ε(t) = 1[v < v_idle]·θ^((SST − T_ref)/10) + δ·1[v ≥ v_idle].
  - θ is about 2.3, the implied calcareous Q10 from §1.
  - T_ref = 25 °C.
  - δ ≪ 1 is the relative growth while sailing; Uzun sets it to 0.
- Saturating growth: dx/dt = ε(t)·k·(1 − x).
  - Alternative: logistic, dx/dt = ε·k·x·(1 − x), with a seed.
- One rate constant k per coating class.

Observation: power multiplier φ(x) = φ0 + φ_max·x.
- φ0 is about 0.02–0.05 and φ_max about 0.8–1.0 (heavy calcareous), from the Schultz scale in the earlier notes.
- Alternatively map x to k_s on a log scale between 30 and 10,000 µm and use Granville or Demirel-2019 tables.

Calibration of k:
- Use Uzun Equatorial calcareous: the logistic main-term rate c = 0.0407 /day.
- Or calibrate to GloFouling's Equatorial trigger points: 20% power about 1.5 years after coating and 40% about 3 years after, with 556 idle days in 5 years.
- Or fit to noon-report residuals.

Resets: x ← x_res at cleaning (x_res matching k_s = 40 µm); x ← 0 at dry-dock.

Pros and cons:
- **Pros:** 1–2 parameters per coating; identifiable from fleet data; trivially supports resets.
- **Cons:** no succession delay (slime is fast, barnacles are slow) and no coating ageing.

**Model B: Uzun–GloFouling three-class model in autonomous ODE form**

States, per hull and per propeller:
- FR_C (slime, a = 20) and FR_B (non-shell, a = 50);
- calcareous coverage as two logistic sub-states, L1 and L2 (SC = L1 + L2).

Dynamics, applied only while idle (v < v_idle):
- dFR_i/dt = (2/τ_i(SST))·FR_i·√(ln(a_i/FR_i)), seeded at a_i·exp(−(t0_i/τ_i)²).
- dL_j/dt = c_j(SST)·L_j·(1 − L_j/A_j).

Parameters:
- Uzun Tables 2 and 3.
- SST from AIS position: Eq. 10, or better a free SST climatology. Using NOAA OISST as an open alternative is my suggestion and was not verified in this session.
- Temperature interpolation by Eq. 9, clamped to [17, 25] °C, or replaced by Q10 scaling (about 4.2, 1.5 and 2.3).

Observation:
- FR_tot = FR_B + FR_C → k_s by Eq. 17; if SC > 5%, k_s by Eq. 18.
- ΔC_F by Granville scaling, or a simplified k_s → ΔC_F lookup.
- Propeller: k_s → Δη₀ using Farkas 2021. This mapping still needs to be obtained.

Resets (GloFouling):
- Cleaning: FR_tot to the k_s = 40 µm equivalent (about 0.75), SC to about 0 or ρ·SC.
- Dry-dock: back to the seeds.

Pros and cons:
- **Pros:** the only published, ship-validated parameter set (REP improved from 14.7% to 2.7% on one tanker); directly reproduces the GloFouling scenarios.
- **Cons:**
  - one proprietary SPC coating, two sites;
  - no growth while sailing, no detachment;
  - linear SST extrapolation fails above about 29 °C;
  - Eq. 6/8 ambiguity;
  - not valid for foul-release coatings.

**Model C: coating + sequential succession + barnacle size (research-grade)**

States:
- Coating thickness D and release efficacy E.
- Biofilm coverage S and thickness h_b.
- Soft-fouling coverage W.
- Barnacle coverage C and mean barnacle size L.
- Propeller block without the coating states.

Dynamics:
- **Coating:**
  - dD/dt = −p(v, T), with p from Kiil (8.5 to 17.2 µm/month).
  - dE/dt = (E_ss(T, v) − E)/T_lag, with T_lag about 25 days rising and about 90 days falling.
  - Exhaustion at D = 0 makes E_ss → 0.
- **Biofilm:** onset hazard λ_S = λ0·exp(−βE) (Sinclair-type), then logistic growth, dS/dt = r_S(T)·S·(1 − S).
- **Soft fouling:** dW/dt = r_W(T)·g(S)·(1 − E)·W·(1 − S − W).
- **Barnacles:** dC/dt = [σ(T)·1_idle + r_C(T)·C]·(1 − E)·(1 − C/C_max), with C_max about 100% (Equatorial) or 50% (Mediterranean), per Uzun's d.
- **Barnacle size:** dL/dt = k_B(T)·(L∞ − L), with L∞ ≈ 18 mm (AmP).
- **Optional:** speed-dependent detachment −κ·max(0, τ_wall − τ_adh)·(state), relevant for foul-release coatings.

Observation:
- Biofilm: k_s = 0.055·h_b·√S (Schultz 2015).
- Barnacles: k_G(h, SC) (Demirel 2017b).
- Combine them, for example by taking the maximum or a coverage-weighted value; this is an assumption.
- Then Granville scaling to ΔC_F.

Resets:
- Cleaning: S, W → 0; C → ρC (base plates); L kept for survivors; D → D − ΔD.
- Dry-dock: everything back to initial values.

Pros and cons:
- **Pros:** physically interpretable; separates coating ageing from fouling; handles foul-release coatings through detachment; supports partial resets.
- **Cons:** most rate constants are uncalibrated (r_W, σ, k_B, β, κ, ρ); not identifiable from noon data. Use it as a prior or for scenario analysis, and pin its outputs to Model B or A behaviour.

**Practical recommendation**
- Implement Model B's ODE form as the reference.
- Expose Model A as the calibrated production model: fit k per coating and climate band to Model B trajectories, then refine on primary data where available.
- Keep Model C as an optional extension behind the same state and reset interface.
- **Avoid double counting.** Where measured fuel exists, the fouling state should be estimated from residuals (a state observer or Kalman filter on x) rather than added on top.

### Gaps
- **Farkas 2021 propeller k_s → Δη₀ mapping.** Needed for the propeller observation function in Models A–C; not retrieved.
- **Barnacle growth data.** Temperature-dependent growth rate k_B and settlement rate σ(T) are not sourced.
- **Coating data.** Modern (tin-free) SPC polishing and release parameters are not sourced. Typical SPC dry-film thickness, needed to convert polishing rate to lifetime, is not sourced.
- **Cleaning residual.** The residual fraction ρ after in-water cleaning is not quantified.
- **Granville scaling.** A numeric k_s → ΔC_F lookup by ship length and speed was not retrieved (the Demirel et al. 2019 diagrams, a gap already noted earlier).
