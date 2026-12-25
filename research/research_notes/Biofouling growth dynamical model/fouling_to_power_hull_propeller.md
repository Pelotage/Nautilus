# From fouling state to roughness, resistance, delivered power and fuel, for hull and propeller separately

Research date: 2026-11-05. This file builds on `research_notes/Ocean freight emission drivers/biofouling_hull_condition.md`, which already has:
- the Schultz 2007/2011 roughness-to-power tables,
- the GloFouling 2022 penalty magnitudes,
- the Uzun 2019 FR/SC → k_s regressions,
- the Song/Farkas headline propeller numbers.

None of that is repeated here except where an equation needs it. This file covers the computational chain and its equations.

**Notation:**
- k_s: equivalent sand-grain roughness (m)
- k⁺ = k_s·U_τ/ν
- ΔU⁺: roughness function, the log-law downward shift
- C_F: frictional resistance coefficient
- Re = V·L/ν
- S: wetted surface (m²)
- ρ: water density (kg/m³)
- J = V_A/(nD), K_T = T/(ρn²D⁴), K_Q = Q/(ρn²D⁵), η₀ = J·K_T/(2π·K_Q)

**Source access:**
- Full text read for: ITTC 7.5-02-03-01.4 (2017 rev. 04); the Kim et al. (2026) supplementary Granville procedure; Holtrop & Mennen (1982); the Song et al. (2020) JOMAE accepted manuscript; Uzun et al. (2019); Schultz et al. (2011).
- Partial text only: Demirel et al. (2017) Biofouling (its k values table was not extracted).
- MAN "Basic Principles of Ship Propulsion" did not download, so only search snippets are cited for it.
- Numbers marked **[my calc]** are my own computations with the cited equations. They are not published values.

---

## 1. Hull: Granville similarity-law scaling, roughness functions, ΔC_F for a full-scale ship, and simpler non-CFD approximations

### Takeaway
The standard non-CFD route from k_s to ΔC_F has five steps:
1. Pick a roughness function ΔU⁺(k⁺).
2. Shift the smooth Schoenherr friction line by κΔU⁺/ln10.
3. Intersect it with the constant-L⁺ line.
4. Iterate until Re equals the ship's Re.
5. Take ΔC_F = C_F,rough − C_F,smooth and ΔR = ½ρV²S·ΔC_F.

This needs only ship length, speed, wetted surface, water viscosity and k_s. It can run in milliseconds, so it suits a dynamical model.

The cheaper ITTC-1978 / Townsin formula, ΔC_F = 0.044[(k_s/L)^⅓ − 10Re^−⅓] + 0.000125, was built for paint roughness (AHR, about 150 µm). It underpredicts fouling penalties by roughly a factor of 2–3 at k_s ≥ 300 µm compared with Granville scaling **[my calc]**. It should be used only for unfouled coating roughness.

### Cited Findings
**Granville procedure (as described by Schultz 2007).** Written out step by step in the supplementary material of Kim, Liu, Lagerström, Granhag & Ytreberg (2026), *Ocean Engineering* 357:125590. [Kim et al. 2026 supplement (Chalmers)](https://research.chalmers.se/publication/551806/file/551806_AdditionalFile_e3f156e8.pdf); [record](https://research.chalmers.se/publication/551806)

1. Take k_s for the current hull state, as output by the fouling-growth model.
2. Assume an initial k⁺ = k_s·U_τ/ν and evaluate a roughness function. The supplement uses the Demirel, Turan & Incecik (2017, *Appl. Ocean Res.* 62:100–118) model with κ = 0.42:
   - ΔU⁺ = 0 for k⁺ < 3
   - ΔU⁺ = (1/κ)·ln(0.26·k⁺)·sin[(π/2)·log(k⁺/3)/log(5)] for 3 < k⁺ < 15
   - ΔU⁺ = (1/κ)·ln(0.26·k⁺) for k⁺ > 15
3. Build the rough-surface friction line by shifting the smooth Karman–Schoenherr line, 0.242/√C_F = log₁₀(Re·C_F), horizontally along the log(Re) axis by κΔU⁺/ln(10).
4. Build the line the vessel must satisfy at the assumed k⁺:
   - Re = L⁺ / [√(C_F/2)·(1 − (1/κ)·√(C_F/2))], with L⁺ = L·U_τ/ν.
   - Scale from plate to ship by shifting by log(L_ship/L_plate).
5. Intersect the two lines to get C_F and Re.
6. Adjust k⁺ and iterate until Re equals the ship's Reynolds number Re_s.
7. ΔC_F = C_F,rough − C_F,smooth.
8. ΔR_fouling = ½·ρ·V²·S·ΔC_F, with ρ in kg/m³ and S the hull wetted surface in m².

**Why the roughness function matters.** Roughness shifts the log-law down: U⁺ = (1/κ)·ln(y⁺) + B − ΔU⁺(k⁺). Once ΔU⁺(k⁺) is known, it can feed either Granville's similarity-law analysis or a CFD wall function. [Song et al. 2020 JOMAE (Strathprints)](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)
- Granville's method assumes zero pressure gradient. It is therefore valid for hull skin friction but "may not be appropriate" for propellers, whose thrust and torque are pressure-dominated (same source).

**Barnacle roughness function.** Demirel et al. (2017, *Biofouling*) found that the roughness functions of 3D-printed barnacle surfaces "could be defined by the roughness function model of Grigson." They expressed each surface as a single representative roughness height k_G.
- The barnacles were Balanus improvisus: big 5 mm high × 10 mm diameter; medium 2.5 × 5 mm; small 1.25 × 2.5 mm.
- Coverages were 10/20% (big) and 10/20/40/50% (medium and small).
- The plate tests ran at Re ≈ 2.6–5×10⁶ in the Kelvin Hydrodynamics Laboratory (76 m tank).
- [Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf); [Demirel et al. 2017 Biofouling (Strathprints)](https://strathprints.strath.ac.uk/61570/8/Demirel_etal_Biofouling_2017_Effect_of_barnacle_fouling_on_ship_resistance_and.pdf)

**Kempf (1937) coverage non-linearity**, quoted by Demirel 2017: drag peaked at 75% barnacle coverage, and at only 5% coverage 66% of the maximum drag increase was already present. [Demirel et al. 2017](https://strathprints.strath.ac.uk/61570/8/Demirel_etal_Biofouling_2017_Effect_of_barnacle_fouling_on_ship_resistance_and.pdf)

**Commercial pipes versus engineered roughness.** Colebrook's roughness function was built on commercial pipes, while many engineered surfaces follow Nikuradse-type behaviour. Flack & Schultz note that the Colebrook function behind the Moody diagram may not apply to generic roughness, so k_s usually has to be found experimentally. These points come from search-result snippets; I did not read the full texts. [Uniroma1 2023 DNS paper](https://iris.uniroma1.it/retrieve/dee78ece-f6a0-4b3e-b06b-e2bfe2ca4cdf/De%20Maio_direct-numerical_2023.pdf); [Flack & Schultz 2010 (DTIC)](https://apps.dtic.mil/sti/pdfs/ADA535047.pdf)

**ITTC-1978 roughness allowance** (ITTC 7.5-02-03-01.4, rev. 04, 2017). [ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)
- ΔC_F = 0.044·[(k_S/L_WL)^(1/3) − 10·Re^(−1/3)] + 0.000125
- k_S = 150×10⁻⁶ m "when there is no measured data". "For modern coating different value will have to be considered."
- The 19th ITTC separated the roughness allowance ΔC_F from the correlation allowance C_A, "essential to allow for the effects of newly developed hull coating systems."
- With that separation: C_A = (5.68 − 0.6·log₁₀Re)×10⁻³.
- Full-scale total resistance: C_TS = (1+k)·C_FS + ΔC_F + C_A + C_W + C_AAS. Here C_FS is the ITTC-1957 line, and C_AAS = C_DA·(ρ_A·A_VS)/(ρ_S·S_S), with C_DA ≈ 0.5–1.0 (default 0.8).

**Townsin et al. (1984) and Bowden–Davison.** Both express the roughness allowance in terms of AHR/L_PP, and both are listed in ITTC (2008).
- A CFD comparison found "best agreement with the Townsin et al. correlation."
- Townsin noted that new-build AHR of 80–100 µm was becoming common, so a 150 µm "poor finish" could no longer be assumed.
- [MARINE 2021 paper (Edinburgh journals), via search snippet](https://journals.ed.ac.uk/MARINE2021/article/download/6853/9050/22229)
- The ITTC formula above has the Townsin functional form with AHR replaced by k_S. I could not confirm verbatim from a primary text in this session that it is identical to Townsin 1984.

**Schultz's view of the old allowances.** His group described the existing naval-architecture allowances for paint, corrosion and fouling as of doubtful accuracy. [Flack & Schultz 2010 via search snippet](https://apps.dtic.mil/sti/pdfs/ADA535047.pdf)

### Inferences
**[my calc] Granville scaling with the Demirel 2017 Nikuradse-type function** (κ = 0.42, ν = 1.19×10⁻⁶ m²/s), ΔC_F/C_F,smooth. My Python script is in the scratchpad.

| Ship / speed | k_s 30 µm | 100 µm | 300 µm | 1 mm | 3 mm | 10 mm |
|---|---|---|---|---|---|---|
| 124 m frigate, 15 kn (Re 8.0e8) | +1.8% | +23% | +45% | +77% | +115% | +173% |
| 176 m tanker, 14 kn | +1.0% | +21% | +42% | +72% | +109% | +163% |
| 230 m container ship (KCS), 24 kn | +7.2% | +28% | +51% | +82% | +119% | +175% |
| 320 m VLCC, 15 kn | +1.3% | +21% | +41% | +69% | +103% | +153% |
| 100 m feeder, 12 kn | +0.3% | +20% | +42% | +74% | +112% | +170% |

- **Consistency check against Schultz (2007), frigate at 15 kn.** Multiplying my ΔC_F/C_F by a frictional share C_F/C_T ≈ 0.5 reproduces Schultz's ΔC_T at 15 kn closely: 0.9/11/22/38/57/86% against Schultz's 2/11/20/34/52/80%. This suggests Schultz's table is consistent with a Nikuradse-type function and the k_s values listed.
- **A Colebrook-type function, ΔU⁺ = (1/κ)·ln(1+k⁺), applied to the same k_s, gives about +27% even at 30 µm.** This is incompatible with Schultz's 2% for an as-applied coating. The k_s scale in Schultz/Uzun Table 4 must therefore be paired with the roughness function it was derived with. Mixing functions and k_s scales is a major error source.
- **ITTC/Townsin formula with k_s set to fouling roughness, [my calc]:** about 4–9% of C_F at 100 µm, 13–20% at 300 µm, and 30–37% at 1 mm. That is roughly 2–5× lower than Granville scaling. At 30 µm and low Re it goes negative, because it is an allowance relative to the ITTC-57 line, not to a smooth line.
- **How to use each method:** use ITTC/Townsin with AHR (about 80–150 µm) for the coating-only baseline. Use Granville with k_s for fouling.
- **Relative penalty is fairly insensitive to length and speed** at fixed k_s across 100–320 m (within about ±10% relative). A precomputed 2-D lookup ΔC_F/C_F(k_s, Re) is therefore enough for a fleet engine. Nautilus does not need the iterative solver at runtime.

**Data needed per step:**
- *k_s → ΔC_F:* L_WL (m), V through water (m/s), ν(T_water), k_s.
- *ΔC_F → ΔR:* S (m²) and ρ.
- *ΔR → ΔP_E:* ΔP_E = ΔR·V (W).

### Gaps
- I did not retrieve Schultz (2007) itself. I therefore could not confirm the exact roughness-function form he used (Colebrook versus Nikuradse versus Grigson, and the constant B), nor the Granville shift sign convention. My consistency check supports a Nikuradse-type form, but this is an inference.
- Demirel 2019 added-resistance diagrams were not retrieved (same gap as in the prior notes).
- Bowden–Davison's original coefficients (1974) were not verified.
- No primary accuracy statistic for the Townsin formula against full-scale trials was found.

---

## 2. Mapping a fouling description (slime thickness, barnacle % coverage, barnacle height) to k_s, including partial coverage

### Takeaway
There are three usable mappings:
1. Schultz 2007 categorical k_s with the matching Rt50 (good for NSTM-type ratings).
2. Uzun 2019 coverage-based k_s for calcareous fouling (25% → 2,000 µm; 50% → 6,000 µm; above 50% → 10,000 µm).
3. Demirel 2017 barnacle height × coverage k values, used with the Grigson-type function.

Partial coverage is handled implicitly. Each measured k_s already represents a patchy surface at a given coverage, and drag is strongly concave in coverage. Area-weighting k_s or ΔC_F linearly by coverage underestimates the penalty at low coverage.

### Cited Findings
**Uzun et al. 2019 Table 4**, after Schultz 2004/2007: NSTM rating, k_s and Rt50. [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

| Condition | NSTM rating | k_s (µm) | Rt50 (µm) |
|---|---|---|---|
| Hydraulically smooth | 0 | 0 | 0 |
| As-applied AF coating | 0 | 30 | 150 |
| Deteriorated coating / light slime | 10–20 | 100 | 300 |
| Heavy slime | 30 | 300 | 600 |
| Small calcareous / weed | 40–60 | 1,000 | 1,000 |
| Medium calcareous | 70–80 | 3,000 | 3,000 |
| Heavy calcareous | 90–100 | 10,000 | 10,000 |

- The Schultz plates behind these k_s values had about 60% coverage (medium calcareous) and 75% (heavy calcareous).
- For that reason Uzun et al. state that Schultz's roughness functions "are not suitable to represent" 25% and 50% barnacle coverage.

**Uzun 2019 Table 5 (coverage-aware mapping):**
- **Slime:** FR 0–20, coverage 0–100%, k_s 30–300 µm, Schultz 2007 roughness function.
- **Non-shell organisms plus isolated barnacles (≤5% coverage):** FR 0–70, k_s 30–1,000 µm, Schultz 2007 function.
- **Calcareous fouling:**
  - coverage rating 3 (25%): k_s = 2,000 µm, Uzun et al. 2017 "20% Mix" function;
  - coverage rating 4 (50%): k_s = 6,000 µm, Uzun et al. 2017 "50% Mix" function;
  - coverage rating 5 (100%): k_s = 10,000 µm, Schultz 2007 function.
- The roughness function is switched as well as k_s. [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

**Coverage rating scale** (Braun-Blanquet-type, Uzun Table 1): 0 = 0%; 1 = 0–2%; 2 = 3–5%; 3 = 6–25%; 4 = 26–50%; 5 = 51–100%. The upper bound is used when computing FR. [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

**Fouling groups and maximum ratings:** slime 0–20; non-shell organisms (<5 mm) 0–50; calcareous (>5 mm) 0–100. [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

**Growth-model constants.** These fill a gap flagged in the prior notes.
- *Gaussian half-bell* for FR against cumulative idle days. FR rises to its maximum at t₀ and then saturates.
- *Table 2 coating parameters, SPC coating* (I read the column order as t₀ then τ, in days):

  | Fouling type | Equatorial t₀ / τ (days) | Mediterranean t₀ / τ (days) |
  |---|---|---|
  | Calcareous (type A) | 379.4 / 187.2 | 726.4 / 129.7 |
  | Non-shell (type B) | 271.4 / 73.11 | 383.5 / 124.4 |
  | Slime (type C) | 87 / 37.08 | 271.9 / 99.31 |

- *Table 3 logistic constants* for calcareous coverage SC(t):
  - Equatorial: P = 100, b = 16, c = 0.0407, d = 3.5, f = 10.32, g = 0.7759, p = 3.101.
  - Mediterranean: P = 0.00517, b = 10, c = 40, d = 50, f = 32.81, g = 0.04715, p = 0.
  - The growth parameter is b (Equatorial) or f (Mediterranean).
- *Temperature interpolation:* parameters are interpolated linearly in SST between the two test sites (Eq. 9). SST comes from a latitude regression on NOAA data; longitude is neglected.
- *Growth increment per idle period:* the growth rate is ∂FR/∂t (and ∂SC/∂t) multiplied by the idle time, summed over idle periods (Eqs. 6 and 8).
- [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

**Typical new-build coating roughness:** maximum peak-to-trough height 30–150 µm overall; 30–129 µm for SPC; 7–85 µm for foul-release coatings (citing Howell & Behrends 2006 and Candries 2001). [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)

**Barnacle height matters more than coverage.**
- Schultz (2004): the height of the largest barnacles dominates drag, and the coverage effect is largest at low coverage. [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)
- Demirel 2017: 10% cover of 5 mm barnacles ≈ 50% cover of 1.25 mm barnacles in added power. [Demirel et al. 2017](https://strathprints.strath.ac.uk/61570/8/Demirel_etal_Biofouling_2017_Effect_of_barnacle_fouling_on_ship_resistance_and.pdf)
- In Song 2020, the "B20%" condition (5 mm, 20%) has the highest k value of all the Demirel test surfaces, so it is the most severe. [Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)

**Low-coverage reality on in-service hulls.** On DDG-51 hulls the maximum fouling rating usually covered 10% or less of the hull. Schultz notes that drag at such low coverage "is highly nonlinear and extremely complex." So the class was characterised as FR-30 overall, with FR-60 as an upper bound. In effect, hull-averaged k_s was set by the second-highest rating, not the maximum. [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

### Inferences
**Suggested state variables for Nautilus.** Carry two hull states:
- **Soft fouling rating FR_soft (0–70):** mapped with the Uzun quadratic regression from the prior notes to k_s,soft = 30–1,000 µm.
- **Calcareous coverage SC (0–100%), optionally with a barnacle size class h (1.25 / 2.5 / 5 mm):** mapped to k_s,calc. Use the Uzun breakpoints (25% → 2 mm, 50% → 6 mm, 100% → 10 mm), or Demirel k values when h is tracked.

The effective hull k_s is then max(k_s,soft, k_s,calc). Using the maximum, rather than a sum, follows the Uzun logic that coverage above 5% overrides FR.

**Patchy hulls** (for example a fouled flat bottom against a clean topside or boot-top):
- Area-weight ΔC_F, not k_s: ΔC_F,hull = Σ (S_i/S)·ΔC_F(k_s,i).
- This is a common engineering approximation that I have not verified against a source. It ignores the boundary-layer history effect, where downstream patches see a thicker boundary layer.
- Within one patch, use the coverage-specific k_s from the experiments, not linear interpolation.

### Gaps
- I did not extract the numeric k_G values from Demirel 2017 (its Table 3), nor the Uzun 2017 "Mix" roughness functions. Both are needed to implement a height × coverage barnacle option. The Demirel data are openly archived at [Strathclyde data repository](https://doi.org/10.15129/bc0b8d10-7719-4c6f-8d60-8427aafcbb70).
- I found no open source giving k_s as a function of slime thickness (µm). Slime is mapped only via rating or description.
- I found no validated method for heterogeneous hull-zone coverage. Area-weighting is an assumption.
- The Uzun Eq. 7 logistic form (how P, p, b, c, d, f and g combine) was not extracted. It is an image equation in the PDF.

---

## 3. Hull frictional share, wetted surface from main dimensions, and the ITTC-1957 line

### Takeaway
ΔC_F becomes a percentage of total resistance through ΔR_T/R_T = ΔC_F/C_T, with C_T = (1+k)·C_F + C_A + C_W + C_AA.

The frictional share varies with ship type and speed:
- It is high for full, slow ships. Schultz cites up to 90% for some hulls.
- It is about 50% for a 124 m frigate at 15 kn, implied by Schultz's own numbers **[my calc]**.
- It is lower for high-Froude-number ships.

Use Holtrop–Mennen for S, the form factor and C_W when only main dimensions are known.

### Cited Findings
**Frictional share.** "Frictional drag on some hull types can account for as much as 90% of the total drag even when the hull is free of fouling (Kempf 1937)." [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**Speed dependence (DDG-51, 142 m, S = 3,001 m², Δ = 8,768 t).** The same fouling gives a lower relative penalty at 30 kn than at 15 kn, because wave resistance dominates at high speed:
- Heavy calcareous: ΔR_T 69% at 15 kn against 43% at 30 kn.
- Heavy calcareous: ΔP_S 76% at 15 kn against 47% at 30 kn.
- In absolute terms: ΔR_T 261 kN against 1,088 kN; ΔP_S 3,274 kW against 27,315 kW.
- [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**ITTC-1957 line.** The ITTC procedure states that C_FS is "according to the ITTC-1957 model-ship correlation line," C_F = 0.075/(log₁₀Re − 2)². The formula itself is the standard ITTC line and is not printed in the 2017 procedure text. [ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)

**Holtrop & Mennen (1982) wetted surface:**
S = L·(2T + B)·√C_M·(0.453 + 0.4425·C_B − 0.2862·C_M − 0.003467·B/T + 0.3696·C_WP) + 2.38·A_BT/C_B
- L: waterline length (m); T: mean moulded draught (m); B: beam (m).
- C_M: midship coefficient; C_B: block coefficient on L_WL; C_WP: waterplane coefficient.
- A_BT: transverse bulb area at the waterline (m²).

**Holtrop & Mennen (1982) other relations:**
- Resistance split: R_T = R_F(1+k₁) + R_APP + R_W + R_B + R_TR + R_A.
- Form-factor regression: 1+k₁ = c₁₃·{0.93 + c₁₂(B/L_R)^0.92497·(0.95 − C_P)^−0.521448·(1 − C_P + 0.0225·lcb)^0.6906}.
- Run length: L_R/L = 1 − C_P + 0.06·C_P·lcb/(4C_P − 1).
- c₁₂ = (T/L)^0.2228446 for T/L > 0.05.
- Appendage resistance: R_APP = 0.5·ρV²·S_APP·(1+k₂)_eq·C_F, with 1+k₂ = 1.3–1.5 for a rudder behind the stern and 1.5–2.0 behind a skeg.
- I read the exponents from an OCR'd copy; they match the widely reproduced form.
- [Holtrop & Mennen 1982, ISP 29 (copy hosted by Univ. Trieste)](https://moodle2.units.it/pluginfile.php/493107/mod_resource/content/0/Holtrop%20calcolo%20statistico%20resistenza.pdf)

**Kristensen & Lützen (DTU/SDU).**
- They analysed the wetted surface of 129 newer ships and found the standard Mumford formula (S ≈ 1.7·L·T + ∇/T) can be off by up to 7%.
- They fitted adjusted constants per ship type (bulk carriers, tankers, container ships, Ro-Ro and others), including rudder, skeg and shaft area.
- They give a method to correct S for draught changes.
- The exact coefficients were not readable in this session. [Kristensen & Lützen, course copy (USP)](https://edisciplinas.usp.br/mod/resource/view.php?id=3257708); [Mumford base form (Scribd lecture)](https://www.scribd.com/document/437630070/Frictional-Resistance)

**MAN.** "The frictional resistance of the large, full-bodied ships will very easily be changed in the course of time because of fouling." [MAN Basic Principles (search snippet)](https://man-es.com/docs/default-source/document-sync-archive/basic-principles-of-ship-propulsion-eng.pdf)

### Inferences
**Back-calculated share for the Schultz frigate [my calc]:** C_F/C_T ≈ 0.45–0.55 at 15 kn (see section 1). For full-form tankers and bulkers at Fn ≈ 0.12–0.15, (1+k)·C_F/C_T is commonly cited as about 0.7–0.85. The prior notes' Swain calculation used 0.7. I did not verify a primary source in this session.

**Practical relations:**
- %ΔR_T = ΔC_F / [(1+k)·C_F0 + C_A + C_W + C_AA].
- %ΔP_E = %ΔR_T at constant speed.
- To reduce bias, use the same friction line (ITTC-57 or Schoenherr) for both C_F0 and the Granville baseline. They differ by less than 0.2% at Re ~ 10⁹ **[my calc]**.

**When the AIS/engine model already has a speed–power curve:** the frictional share is implicit in it. It can be derived as f_F(V) = (1+k)·C_F(V)·½ρV³S / P_E,clean(V). The penalty is then ΔP_E/P_E = f_F(V)·ΔC_F/[(1+k)·C_F]. Strictly ΔC_F is not multiplied by (1+k): ITTC adds ΔC_F outside the form factor.

### Gaps
- No verified open table of frictional share by ship type and Froude number was obtained. The MAN "Basic Principles" PDF failed to download.
- Kristensen & Lützen per-type S coefficients were not extracted.

---

## 4. Propeller: roughness and fouling to K_T, K_Q, η₀; the ITTC-1978 corrections; magnitudes; idle growth; polishing

### Takeaway
Blade roughness or fouling lowers K_T and raises K_Q, mostly through the frictional torque component, so η₀ falls.

**Scale of the effect:**
- Rough-but-clean blades: about 1–5% η₀ loss.
- Small calcareous fouling: about 10–15%.
- Heavy barnacles: 19–31%.

**Two calculation routes:**
- **ITTC-1978 strip correction (cheap):** ΔK_T and ΔK_Q from the change in blade-section drag, C_D(k_p). It captures the torque and efficiency trend but underestimates the thrust loss.
- **CFD with a modified wall function (Song, Owen, Farkas):** captures both.

Propeller roughness is reset by polishing far more often than hull roughness.

### Cited Findings
**ITTC-1978 propeller scale and roughness correction.** [ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)
- K_TS = K_TM − ΔK_T and K_QS = K_QM − ΔK_Q, where:
  - ΔK_T = −ΔC_D·0.3·(P/D)·(c·Z/D)
  - ΔK_Q = ΔC_D·0.25·(c·Z/D)
  - ΔC_D = C_DM − C_DS
- C_DM = 2·(1 + 2t/c)·[0.044/Re_c0^(1/6) − 5/Re_c0^(2/3)] (smooth, model).
- C_DS = 2·(1 + 2t/c)·(1.89 + 1.62·log₁₀(c/k_P))^(−2.5) (full scale, fully rough).
- Parameters are taken at r/R = 0.75: c = chord, t = maximum thickness, P/D = pitch ratio, Z = blade number.
- Standard blade roughness k_P = 30×10⁻⁶ m. Re_c0 (Kempf definition) must be at least 2×10⁵.

**Song, Demirel, Atlar et al. (2020), JOMAE 142(6): full-scale KP505 (KCS propeller) CFD, barnacle roughness functions from Demirel 2017 in the wall function.** [Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)
- **B20% case (5 mm barnacles, 20% cover), J = 0.2 → 0.8:**
  - K_T −3.7% → −11.1%
  - K_Q +2.6% → +10.2%
  - η₀ −6.2% → −19.3%
- **Peak efficiency shifts:** peak η₀ moved from J ≈ 0.8 (smooth) to J ≈ 0.7 (fouled).
- **Diminishing increments:** each further step of fouling changes K_T, K_Q and η₀ less, in line with full-scale behaviour noted by Atlar et al.
- **Components at J = 0.7:**
  - the shear component of thrust (always negative) grew 154% and the pressure thrust fell 8.1%;
  - pressure torque fell 5.1% and frictional torque rose 168%, so net K_Q rises.
- **Power method:**
  - required thrust T = R_T/(1−t), with t taken from SIMMAN data and held unchanged under fouling;
  - V_A = V(1−w), with w for the fouled hull from Song et al.'s hull CFD;
  - solve for n such that T(n) = T_req, read K_Q, then P = 2π·ρ·n³·D⁵·K_Q.
- **Results at KCS design speed (24 kn):**
  - fouled propeller and clean hull: up to +19.8% delivered power;
  - fouled hull and fouled propeller: +84% (body text, Table 5) or "up to 96.8%" (conclusions).
  - The paper is internally inconsistent here. The prior notes cite +82% from the related Song 2020c self-propulsion paper.

**Earlier propeller-roughness results** (as reviewed in Song et al. 2020):
- McEntee (1915): up to 35% efficiency loss on artificially roughened model propellers.
- Taylor (1943): about 10% power loss even with a propeller in moderately good condition.
- Mosaad (1986): propeller condition is less critical than hull condition overall, but more significant per unit area.
- Atlar et al. (lifting-surface model plus Mosaad drag increments, Rubert-comparator roughness after years in service): up to 12% efficiency loss.
- Seo et al.: 14.6% loss for small calcareous fouling. These drag-coefficient methods showed "no considerable" thrust effect but large torque increases.
- Owen et al. (model-scale CFD): 30.3% efficiency loss for severe calcareous fouling.
- Korkut & Atlar: a foul-release coating raised roughness amplitude but reduced texture, causing only slight thrust and torque reductions.
- [Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)

**Other studies:**
- **Zinati et al. 2023**, *Polish Maritime Research*: medium calcareous fouling at J = 1.2 cut thrust about 26%, raised torque about 7% and lowered η₀ about 31%. "Even slight roughness" causes a large η₀ drop. [PoMR 2023-0059](https://reference-global.com/download/article/10.2478/pomr-2023-0059.pdf)
- **A Korean propeller study** reports up to about 15% η₀ loss at J = 0.5 for small calcareous fouling (k_s = 1 mm), via search snippet. [KoreaScience JAKO201610254116370](https://koreascience.kr/article/JAKO201610254116370.pdf)
- **Farkas, Degiuli & Martić**: CFD of three propellers in open water with the roughness-function method (*Ocean Engineering* 219). The prior notes give 28–32% η₀ loss at 7 mm and 25% barnacle cover. [CROSBI record](https://www.bib.irb.hr/1092440)

**Mosaad (1986) PhD thesis (Newcastle, supervised in Townsin's group).** The power penalty scales with relative blade roughness to the 1/3 power, and penalties are tied to Rubert comparator gauges. Townsin, Spencer & Mosaad give a standard in-service measurement method (stylus or Rubert gauges) and a nomograph from mean propeller roughness to power penalty. Exact coefficients were not extracted. [Mosaad 1986 thesis](https://theses.ncl.ac.uk/jspui/bitstream/10443/1006/1/Mosaad%2086.pdf); ["Rough propeller penalties" (TRID)](https://trid.trb.org/View/395189)

**Propeller roughness is significant but less established than hull roughness.** Schultz et al. 2011 cite Svenson & Medhurst (1984) and Townsin et al. (1985) for the size of propeller-roughness effects, and Atlar (2003) for propeller coatings. They note propeller fouling is "not as well established as for generic roughness." [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**Cleaning frequency (US Navy DDG-51, 2004–2006, 46 ships).**
- Interim cleanings (propellers, shafts, struts, rudders) averaged 2.4 per ship-year, against 0.21 per ship-year for full hull cleanings.
- 2009 cost: $18,735 per interim cleaning against $26,808 per full cleaning.
- [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**Does propeller fouling grow mainly while idle?** The only evidence found is a boating magazine (weak evidence) saying barnacles stay firmly attached to propellers even at higher speeds and must be removed by hand. [Boote Magazin](https://www.boote-magazin.de/en/water-resistance-due-to-fouling-braked-out/)
- I found no peer-reviewed study of settlement on rotating ship propellers against stationary ones.

### Inferences
**[my calc] ITTC-1978 C_DS formula applied with k_P set to fouling roughness.** Illustrative blade with D = 7.9 m, Z = 5, P/D = 0.95, c/D = 0.28, t/c = 0.035, J = 0.7, K_T = 0.185, K_Q = 0.0315, η₀ = 0.654. The KP505-like values are approximate and not taken from the paper.

| k_P | 60 µm | 100 µm | 300 µm | 1 mm | 3 mm | 10 mm |
|---|---|---|---|---|---|---|
| Δη₀ | −1.3% | −2.4% | −5.2% | −9.4% | −14.5% | −22.2% |
| ΔK_Q | +1.1% | +2.0% | +4.6% | +8.5% | +13.8% | +22.9% |
| ΔK_T | −0.2% | −0.4% | −0.9% | −1.7% | −2.7% | −4.4% |

- The η₀ trend is the same order as CFD: Song gives −19% for B20%, Seo −14.6% at small calcareous fouling.
- But ΔK_T is about 3–4× too small compared with CFD (−11% at high J). This is the known limitation of the drag-only approach.
- **Recommended Nautilus treatment:** use the ITTC formula as the propeller-roughness state model (k_P,clean = 30 µm, growing with time since polishing). Optionally scale ΔK_T by a CFD-calibrated factor of about 3 for barnacle states. That factor is my inference from Song 2020 and is not validated.

**Simplified power effect.** If thrust and wake are held fixed, a fouled propeller changes delivered power at constant speed roughly as P_D,fouled/P_D,clean ≈ η₀,clean/η₀,fouled, with an extra rpm shift because K_T falls.
- Song's 19.3% maximum η₀ loss corresponds to ≈ +24% by this ratio, against +19.8% computed. The operating J moves to where losses are smaller, so the simple ratio is a slightly conservative upper bound.

**Propeller state dynamics:** blade roughness k_P(t) grows with time since polishing (Rubert grade). Calcareous fouling on blades is plausibly concentrated in idle periods. The latter is my judgement, consistent with hull settlement below 6 kn in the prior notes, but not sourced for propellers.

### Gaps
- No open dataset gives η₀ loss against Rubert grade or against months in service with numeric coefficients. The Mosaad nomograph and the Townsin–Spencer–Mosaad formula were not extracted.
- The ks/k values of Song's Table 1 (Demirel barnacle surfaces) were not extracted.
- I found no peer-reviewed evidence on whether propeller fouling occurs mainly while idle.
- Farkas Ocean Engineering 219 numeric tables were not read.

---

## 5. Interaction effects: fouled hull changing wake and thrust deduction; combining hull and propeller penalties

### Takeaway
A rougher hull thickens the boundary layer and increases the full-scale wake fraction w. ITTC's wake scaling makes this explicit through ΔC_F.

Thrust deduction t is normally held constant. Because added resistance loads the propeller more heavily, η_D falls slightly, which is why ΔP_S is a few points larger than ΔR_T in Schultz's tables.

Combining hull and propeller penalties multiplicatively is a good approximation. Song's numbers give 1.58 × 1.20 ≈ 1.89 against 1.84 or 1.97 computed directly.

### Cited Findings
**ITTC full-scale wake.** [ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)
- w_TS = (t + w_R) + (w_TM − t − w_R)·[(1+k)·C_FS + ΔC_F] / [(1+k)·C_FM]
- w_R = 0.04 by default (rudder effect). If w_TS > w_TM, set w_TS = w_TM.
- For twin-screw open sterns, w_TS = w_TM is common.
- Hull efficiency: η_H = (1−t)/(1−w_TS).
- t and η_R are assumed equal at model and full scale.

**ITTC load-variation coefficients** (used for "added resistance" conditions). [ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)
- η_DM/η_D = ξ_P·(ΔR/R₀) + 1
- Δn/n = ξ_n·(ΔP/P_D0)
- Δn/n = ξ_V·(ΔV/V)
- They are fitted from at least 4 self-propulsion runs at about 0, 10% and 20% added resistance, and reported as overload factors.

**Full-scale propeller operating point.**
- K_T/J² = S·C_TS / [2·N_P·D²·(1−t)·(1−w_TS)²]
- n = (1−w_TS)·V/(J·D)
- P_D = 2π·ρ·D⁵·n³·K_QTS/η_R × 10⁻³ (kW)
- η_D = P_E/(N_P·P_D)
- [ITTC 2017](https://www.ittc.info/media/8017/75-02-03-014.pdf)

**Song 2020 interaction handling:** t held constant (from SIMMAN), fouled-hull w from CFD, and the propeller curve re-solved for the new thrust. Hull-only, propeller-only and combined penalties as in section 4. [Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)

**ΔP_S slightly exceeds ΔR_T in Schultz.** The prior notes' tables show this consistently, for example 80% → 86% (FFG-7) and 69% → 76% (DDG-51) for heavy calcareous fouling at 15 kn. [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

### Inferences
**Recommended combination for Nautilus:**
P_D,fouled = P_D,clean × (1 + ΔR_T/R_T,clean) × [η_D,clean/η_D,hull-fouled] × [η₀,clean/η₀,prop-fouled]

- The middle term captures the heavier loading. ξ_P ≈ −0.05 to −0.1 would reproduce Schultz's ratio of ΔP_S to ΔR_T (about 1.08 at +80% ΔR). That is my back-calculation, not a published ξ_P.
- In a simple engine, set this term to 1 + 0.1·(ΔR/R) as a default.
- **Wake effect:** in ITTC terms, a higher w_TS raises η_H, which partly offsets the extra resistance. Holding w fixed is slightly conservative.
- Applying the factors as a product is the default. The Song case suggests the error is within about ±5 percentage points at +85–95% combined.

### Gaps
- No open source gives measured full-scale changes in w or t due to hull fouling. Only Song's CFD wake values exist, and they were not extracted numerically.
- I found no published ξ_P values for merchant hulls.

---

## 6. Turning added delivered power into fuel: constant speed against constant power (speed loss), and SFOC

### Takeaway
**At constant speed:** fuel rate = SFOC(load)·P_B. P_B rises by the full power penalty, and SFOC shifts with the new engine load.

**At constant power or rpm:** the ship slows down. With P ∝ V^n (n ≈ 3), speed falls by (1+φ)^(−1/n) and fuel per nautical mile rises only by about (1+φ)^(1/n) − 1. For example, φ = 18% gives about 6% speed loss and about 6% more fuel per mile. However, the voyage takes longer.

The heavy-running propeller curve also limits available power. MAN recommends a 4–7% light-running margin for exactly this.

### Cited Findings
**US Navy NSTM performance triggers** for hull cleaning (which show the measurable signatures of fouling):
- a 1 kn speed reduction at constant shaft rpm;
- a 5% increase in fuel use to maintain a set shaft rpm;
- a 5% increase in shaft rpm to maintain a given speed.
- [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**Schultz 2011 fuel method:** required shaft power is entered into the engine SFC curve (LM2500 gas turbine) to get kg/kWh, then combined with operating tempo (2,835 steaming h/yr; about 90% at 15 kn, 10% at 30 kn) to give annual fuel. [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**MAN light-running margin:** "normally 4.0–7.0%, however, for special cases up to 10%." It ensures the ship can deliver maximum power in conditions less ideal than sea trials, as hull and propeller degrade (the heavy-running propeller curve). [MAN two-stroke project guide](https://www.man-es.com/applications/projectguides/2stroke/content/199061341.pdf)

**IMO 4th GHG Study (2020) fouling treatment:**
- It adopts the 3rd Study's constant fouling correction factor η_f = 0.917, representing a 9% resistance, fuel and emissions penalty, applied to main-engine power.
- It cites Olmer et al. (ICCT): a variable hull fouling factor based on L_PP, initial roughness, age and years since dry-dock raised main-engine power by 7% on average (2–11%). The IMO Study kept the constant factor for lack of empirical data.
- [Fourth IMO GHG Study 2020 (full report)](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)

### Inferences
**Constant speed (scheduled liner, AIS-observed speed):**
- P_B,fouled = P_D,fouled/η_S, with shaft efficiency η_S ≈ 0.98–0.99 (typical value, unverified here).
- FC_rate = SFOC(P_B/MCR)·P_B.
- Fouling raises engine load. At slow-steaming loads (30–60% MCR) a two-stroke engine's SFOC usually falls slightly as load rises, so the fuel penalty is a little smaller than the power penalty.
- GloFouling's assumption that the fuel penalty equals the power penalty is therefore slightly conservative.
- If the model already uses a load-dependent SFOC curve (for example the IMO GHG4 parabola), simply evaluate it at the fouled load.

**Constant power (tramp or weather-limited):**
- V_f = V_c·(1+φ)^(−1/n) and FC per nm = FC_c,per-nm·(1+φ)^(1/n), with SFOC unchanged.
- For n = 3: φ = 10% → −3.1% speed, +3.2% fuel per nm; φ = 50% → −12.6% speed, +14.5% fuel per nm.
- For an AIS-driven engine the right choice is constant observed speed: the AIS speed already reflects any speed loss, so apply the full power factor at that speed.
- Do not double-count. If an observed speed loss is explained by fouling, the power demand at that speed should still be the fouled curve.

**Consistency with field data:** Jotun's "6% speed loss ≈ 18% power" (prior notes) implies n ≈ 2.9, consistent with these relations.

### Gaps
- I did not verify the IMO GHG4 SFOC load-curve coefficients in this session. Get them from the IMO GHG4 Annex or Nautilus's existing engine module.
- I found no open data on fouling-induced torque-rich operation (heavy running) pushing engines into torque or overload limits, other than the LRM recommendation.

---

## 7. Typical relative magnitudes: hull versus propeller contribution

### Takeaway
On a per-ship basis, hull fouling dominates total penalties because of the much larger area. In the Song 2020 example the hull adds +58% and the propeller +20%.

Per unit area, the propeller is more damaging (Mosaad), and it is much cheaper to fix. In the GloFouling 5-year bulk-carrier scenario, propeller-only cleaning saved about 1% against 14% for hull cleaning (prior notes).

A reasonable default split of the fouling penalty is about 70–85% hull and 15–30% propeller when both are fouled. With routine polishing, the propeller share drops to a few percent of power.

### Cited Findings
- **Song 2020, KCS at 24 kn, 5 mm barnacles at 20%:** propeller-only fouling +19.8% delivered power; both fouled +84% to +96.8%. The internal inconsistency is noted in section 4. [Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)
- **Mosaad (1986):** propeller condition is "less critical than the hull condition, but more significant in terms of energy loss per unit area." [Song et al. 2020 citing Mosaad](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf); [Mosaad 1986](https://theses.ncl.ac.uk/jspui/bitstream/10443/1006/1/Mosaad%2086.pdf)
- **Taylor (1943):** about 10% power loss is typical even with "moderately good" propellers. [Song et al. 2020](https://strathprints.strath.ac.uk/72550/1/Song_etal_JOMAE_2020_Propeller_performance_penalty_of_biofouling_computational.pdf)
- **Navy practice** cleans propellers about 11× more often than hulls (2.4 against 0.21 per year). [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

### Inferences
**[my calc] ITTC propeller formula for a clean-but-roughened blade** (k_P from 30 µm to 100–300 µm, roughly Rubert C to E): η₀ −2% to −5%. This matches the industry 3–8% polishing-savings range in the prior notes when wake and rpm effects are added.

**Sensible Nautilus defaults:**
- **Propeller roughness state:** k_P(t) from 30 µm at polish, rising to about 100–300 µm over 1–2 years, giving a 2–5% power penalty. Treat calcareous blade fouling as a separate rare state worth up to +20%.
- **Hull state:** k_s(t) from the Uzun-type growth model.
- **Total:** the product of the two factors.

### Gaps
- I found no fleet statistics separating hull and propeller contributions in measured service data. Ballegooijen 2016's −3.7% propeller efficiency over 1.5 years (prior notes) is the only full-scale split found.
