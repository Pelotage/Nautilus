# Biofouling and Hull/Propeller Condition as Ocean Freight Emission Drivers

Research date: 2026-11-05. Scope: global. Unless a figure is otherwise attributed, "GloFouling 2022" means GEF-UNDP-IMO GloFouling Partnerships & GIA for Marine Biosafety (2022), *Analysing the Impact of Marine Biofouling on the Energy Efficiency of Ships and the GHG Abatement Potential of Biofouling Management Measures* (72 pp., technical work by Univ. of Strathclyde authors). I extracted its full text from the IMO-hosted PDF: [GloFouling 2022 PDF](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf); catalogue entry: [SEA Knowledge Bank](https://seaknowledgebank.net/e-library/analysing-impact-marine-biofouling-energy-efficiency-ships-and-ghg-abatement-potential). Vendor sources are labelled **[VENDOR]**.

---

## 1. Fouling penalty magnitudes by fouling type and severity

### Takeaway
The penalty depends on fouling type, height, coverage, ship length and speed. The sources line up as follows:
- **Deteriorated coating or light slime:** about +7–10% power.
- **Heavy slime or biofilm** (up to 0.5 mm, 50% cover): about +12–30%.
- **Small calcareous fouling or weed:** about +20–60%.
- **Medium or heavy calcareous fouling** (barnacles, tubeworms): about +45–110% or more at constant speed.

Schultz's 86% shaft-power figure is for heavy calcareous fouling on a frigate at 15 kn. Propeller fouling alone can add about 20% delivered power.

### Cited Findings

**Standard severity scale (GloFouling 2022, Table 1):** It maps US Navy NSTM ratings, Schultz equivalent sand-grain roughness (k_s, µm) and the draft IMO 0–5 rating proposed in PPR 9/7. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)

| Condition | NSTM rating | k_s (µm) | IMO rating |
|---|---|---|---|
| Typical as-applied AF coating | 0 | 30 | 0 |
| Deteriorated coating or light slime | 10–20 | 100 | 1 |
| Heavy slime | 30 | 300 | 2 |
| Small calcareous fouling or weed | 40–60 | 1,000 | 3 |
| Medium calcareous fouling | 70–80 | 3,000 | 4 |
| Heavy calcareous fouling | 90–100 | 10,000 | 5 |

**Schultz (2007), *Biofouling* 23(5–6):331–341** (doi 10.1080/08927010701461974)
- Method: lab drag data plus Granville boundary-layer similarity scaling for a 124 m Oliver Perry-class frigate (FFG-7).
- Heavy calcareous fouling raises shaft power by up to 86% at cruising speed (15 kn). Total resistance rises up to 80%.
- The predictions agree well with full-scale power trials. [PubMed abstract](https://pubmed.ncbi.nlm.nih.gov/17852068/); details in [GloFouling 2022 §1.3.3](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- Per-condition table from Schultz (2007), as reproduced in GloFouling 2022 Annex H at 15 kn (ΔCT / ΔPS). [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)

| Condition | ΔCT | ΔPS |
|---|---|---|
| As-applied coating | 2% | 2% |
| Deteriorated coating or light slime | 11% | 11% |
| Heavy slime | 20% | 21% |
| Small calcareous fouling or weed | 34% | 35% |
| Medium calcareous fouling | 52% | 54% |
| Heavy calcareous fouling | 80% | 86% |

- At 30 kn, the same Annex H table gives a lower relative penalty: 4%, 10%, 16%, 26%, 38%, 59% shaft power. The relative penalty falls at high speed because wave resistance takes a larger share of total resistance.
- An I-Tech white paper reproduces an "adapted from Schultz (2007)" table that differs slightly: 0 / 9 / 19 / 33 / 52 / 84% additional shaft power. **[VENDOR-reproduced]** [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf)

**Schultz, Bendick, Holm & Hertel (2011), *Biofouling* 27(1):87–98, DDG-51 destroyer (142 m)**

| Condition | ΔRT at 15 kn | ΔSP at 15 kn | ΔRT at 30 kn | ΔSP at 30 kn |
|---|---|---|---|---|
| As-applied AF coating | 1% | 1% | 3% | 3% |
| Deteriorated coating or light slime | 9% | 9% | 7% | 7% |
| Heavy slime | 17% | 18% | 12% | 12% |
| Small calcareous fouling or weed | 29% | 31% | 19% | 20% |
| Medium calcareous fouling | 44% | 47% | 28% | 30% |
| Heavy calcareous fouling | 69% | 76% | 43% | 47% |

- Fuel consumption against a hydraulically smooth hull:
  - FR-30 (heavy slime, the fleet-typical condition): +10.3%.
  - FR-60 (small hard fouling, the upper bound): +20.4%.
  - Even unfouled, the typical roughness of as-applied ablative AF paint (Rt50 = 150 µm) adds 1.4% fuel.
- Cost: $56M per year for the DDG-51 class, or $1B over 15 years. Fuel is the dominant cost; cleaning and painting are much smaller.

[Schultz et al. 2011 PDF (USNA)](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**Merchant ship hulls (similarity-law and CFD studies), summarised in GloFouling 2022 §1.3.3** [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Demirel et al. (2017b), 230 m container ship:** total resistance and effective power +66% with 5 mm barnacles at 20% coverage.
- **Demirel et al. (2017a), CFD, 230 m container ship:** +107.5% total resistance and effective power with heavy calcareous fouling.
- **Demirel et al. (2019):** added-resistance diagrams for 10–400 m lengths and 8–50 kn speeds, built on the Schultz (2007) conditions. These are a direct tool for parameterization.
- **Farkas et al. (2018, 2019), 500 µm biofilm at 50% coverage:**
  - total resistance +28.9% (230 m container ship) and +29% (175 m bulk carrier);
  - delivered power +25.8% in self-propulsion (Farkas 2020b).
- **Song et al. (2019, 2020e), 5 mm barnacles at 20% coverage:** total resistance +66% (230 m container ship) and +78% (320 m tanker).
- **Farkas et al. (2020a), 7 mm barnacles at 25% coverage:** +86% (container ship) and +117% (tanker).
- **Monty et al. (2016), tubeworm fouling on a 124 m frigate:** total resistance and effective power +23%.
- **Schultz (2004), 150 m flat plate:** frictional resistance +205% with 7 mm barnacles at 75% coverage.
- **Barnacle size × coverage matrix (Annex H, Demirel 2017b), 230 m container ship:**
  - 1.25 mm barnacles: 10% cover gives ΔPE +17%; 50% cover gives +45%.
  - 2.5 mm barnacles: 10% cover gives +32%; 50% cover gives +66%.
  - 5 mm barnacles: 10% cover gives +46%; 20% cover gives +66%.
- **Coverage effect:** the drag penalty is strongly non-linear in coverage. Reducing barnacle coverage from 75% to 5% cut the drag penalty by only about one third. [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)

**GloFouling 2022 headline synthesis**, which converts all results to ΔFC = ΔGHG and assumes fuel is proportional to power. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- Slime 0.5 mm thick covering up to 50% of the hull: +25–30% GHG.
- Light small calcareous fouling on an average-length container ship: up to +60%.
- Medium calcareous fouling: up to +90%.
- Figure 1 examples:
  - 175 m bulk carrier with 0.5 mm biofilm at 50% coverage: +25%;
  - 320 m tanker with 5 mm barnacles at only 1% coverage: +55%.
- The report concludes the impact "is likely to have been historically underestimated."
- An earlier preliminary release quoted "up to 55%" for container ships. The final report says up to 60% for light calcareous fouling. [Cyprus Shipping News 2022](https://cyprusshippingnews.com/2022/10/21/biofouling-management-fuel-efficiency-and-ghg-emissions/)

**Full-scale historical measurements** (GloFouling 2022 Table 3). [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Davis (1930):** destroyer shaft power at 28 kn +32% after 8 months; battleship +37% after 10 months.
- **Haslbeck (1992):** Knox-class frigate, delivered power +18% after 22 months (small calcareous fouling plus mature slime).
- **Hundley (1991):** 96 m destroyer, +115% shaft power at 17.4 kn after 795 days with fouled hull and propeller. Propeller cleaning alone brought this to +70%; hull and propeller cleaning brought it to +9%.
- **Lewthwaite (1985):** 23 m tender, local skin friction +25% after 240 days (thin slime) and +80% after 2 years (1 mm slime plus weed).
- **Denny (1951):** 58 m passenger vessel, frictional resistance +5% after 40 days moored.
- **Murrant et al. (2019):** 62 m patrol ship (FR 20, soft fouling), power −5% after hull cleaning at 13.5–16 kn.
- **Ballegooijen et al. (2016):** 13,000 TEU container ship, total resistance +9.2% after 1.5 years (6.4%/yr); propeller efficiency −3.7% (2.6%/yr).

**Propeller fouling** [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Song et al. (2020d):** open-water efficiency of a 7.9 m propeller −14% with 5 mm barnacles at 20% coverage. The 230 m container ship then needs +20% delivered power with a clean hull.
- **Farkas et al. (2021):** open-water efficiency of 6.2 m, 7.9 m and 9.9 m propellers −29%, −28% and −32% with 7 mm barnacles at 25% coverage.
- **Song et al. (2020c), self-propulsion, 230 m container ship, 5 mm barnacles at 20%:** delivered power +58% (fouled hull, clean propeller), +19% (clean hull, fouled propeller) and +82% (both fouled).
- Literature consensus: propeller fouling can be as damaging as hull fouling per unit area, but the remedy is much cheaper (ICCT 2011; Mosaad 1986; Townsin 1981).

### Inferences
- For an emission model, map severity class to a power multiplier at service speed. These central values for a merchant ship at 12–18 kn are my interpolation of the Schultz-scale results, not an official table:

  | Severity | Power multiplier |
  |---|---|
  | Rating 0 | 1.00–1.02 |
  | Rating 1 | about 1.09 |
  | Rating 2 | about 1.18–1.25 |
  | Rating 3 | about 1.30–1.40 |
  | Rating 4 | about 1.50 |
  | Rating 5 | about 1.80 |

- The relative penalty is larger for slow, long, full-form ships (tankers and bulkers), where friction is about 70–90% of resistance. It is smaller at high Froude numbers.
- Fuel penalty is not exactly equal to power penalty, because SFOC shifts with engine load and the propeller operating point moves. GloFouling assumes they are equal. That is acceptable for a screening model.

### Gaps
- I did not retrieve the Demirel et al. 2019 added-resistance diagrams as numeric tables. They would be the best source for a length × speed × k_s lookup.
- The impact of fouling in niche areas (sea chests, thrusters, rudders) is poorly quantified. GloFouling 2022 explicitly flags this.

---

## 2. Fleet-level share of shipping fuel and CO2 attributable to fouling

### Takeaway
No rigorous fleet-wide measurement exists. The most cited estimate is Swain et al. (2022): keeping all hulls smooth and fouling-free would cut about 198 Mt CO2e per year, roughly 19% of international shipping emissions. That figure comes from a back-of-envelope calculation on a 2009 hull-condition distribution. Inspection surveys confirm hard fouling is widespread.

### Cited Findings
- **Swain et al. (2022):** if all international ships stayed smooth and fouling-free, emissions would fall by at least 19% per year, or 198 Mt CO2e. The estimate is based only on IMO 4th GHG Study totals; including domestic fleets would increase it. [GloFouling 2022 p.13](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Swain's arithmetic:** 1,056 Mt CO2e/yr × 0.7 (frictional share of propulsion) × [(33% of ships at a 10% penalty) + (50% at 30%) + (17% at 50%)] = 198 Mt. The hull-condition distribution comes from Munk, Kane & Yebra (2009). Source: I-Tech/Selektope white paper, April 2025. **[VENDOR]** [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf)
- **GloFouling's own caveat:** a lack of public data and the variety of fleet types, operating profiles and hull conditions make it "very difficult to extrapolate these results to calculate the exact overall contribution of biofouling to GHG emissions from ships." [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Safinah Group (2020) survey, 249 ships in Northern Europe:**
  - 40% had more than 20% hard macrofouling on their flat bottoms;
  - about 10% had more than 40% of underwater area covered by hard macrofouling;
  - operating profile was not accounted for. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- Another sample of 249 ships found 95% had biofouling, and 44% had unacceptable hard fouling (more than 10% of the hull). [GloFouling 2022 p.21](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Safinah analysis for I-Tech (2025), 685 dry-dock hull inspections from 2015 to late 2024, mostly biocidal coatings, tankers over-represented, in-water cleaning not considered:**
  - nearly every vessel had some barnacle fouling;
  - more than one third had over 10% barnacle coverage;
  - more than one fifth had over 20%;
  - almost 90% of tankers had barnacles;
  - only 140 of 685 had below 0.1% coverage.
  - The paper also claims "more than 110 Mt excess CO2 from just 10% hard fouling coverage." **[VENDOR, commissioned study]** [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf)
- **Older or rougher figures:**
  - A 2020 article attributes to the Clean Shipping Coalition a fouling cost of about $30bn per year in extra fuel and "around 10 per cent of the world fleet's energy consumption." The same article contains a confusing "0.3 percent" GHG figure. Treat both as low-reliability.
  - [Maritime Executive, 18 Feb 2020](https://maritime-executive.com/corporate/proactive-measures-needed-to-improve-hull-performance)

### Inferences
- A defensible range for the fleet-average fouling-plus-roughness penalty against a clean hull is about 10–20% of propulsion fuel. The lower end is consistent with Jotun's ~6% average speed loss (≈18% power) and with the US Navy's typical FR-30 condition (+10.3% fuel). The upper end matches Swain's 19%.
- The penalty is not uniformly distributed. It is concentrated in slow-steaming, high-idle, warm-water ships with older or under-specified coatings.

### Gaps
- I found no peer-reviewed bottom-up fleet estimate built from AIS activity plus fouling-growth models. The IMO 4th GHG Study does not separate out fouling.
- The ICCT 2011 report was not retrieved directly. Its figures (hull cleaning 1–10%, propeller polishing 3–8%) are cited here via the [GloFouling GHG page](https://glofouling.imo.org/ghg-emissions).

---

## 3. Time dynamics: accumulation rate, idle time, temperature, region, speed

### Takeaway
Fouling accumulates mainly during idle and low-speed periods (below about 6 kn) in warm, coastal water.
- **Rate:** slime forms within days, macrofouling settles within weeks, and barnacle colonisation follows long idle periods.
- **Speed loss:** typically about 6% average speed loss (Jotun, ≈18% power).
- **Measured in-service degradation:** about 6%/yr resistance increase, ranging higher.
- **Modelled SPC hull in equatorial service without cleaning:** reaches a +20% power penalty around 1.5 years, +40% around 3 years, and more than +100% by year 5.

### Cited Findings
- **Growth sequence:**
  - biofilm forms within minutes to hours;
  - spores and macrofouling larvae arrive after about 1 week;
  - macrofouling colonies form over weeks to a year;
  - barnacle larvae settle mainly when a ship is stationary or below about 6 kn;
  - 75% of barnacle species live shallower than 100 m, so the risk is coastal and anchorage-driven;
  - fouling is "significantly faster in warm, tropical waters."
  - **[VENDOR]** [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf)
- **British Navy historical allowance:** frictional drag +0.25% per day in temperate waters and +0.50% per day in tropical waters. This implied +35–50% fuel after 6 months; it reflects pre-modern coatings. [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)
- **Idling trends, I-Tech/Marine Benchmark AIS study (2021):**
  - idling vessels roughly doubled from about 8,000 (2009) to more than 16,000 (2020);
  - "Fouling Idling" (idle 14 days or more in water of 15°C or more) rose from 25.4% of the fleet (2009) to a peak of 35.0% (May 2020);
  - 50–85% of idling happens in water above 15°C, depending on season;
  - idling increasingly occurs in hotspots above 25°C.
  - **[VENDOR]** [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf); [Offshore Energy](https://offshore-energy.biz/?p=491231); [I-Tech 2021 white paper (Safety4Sea)](https://safety4sea.com/wp-content/uploads/2021/10/Managing-biofouling-2021_10.pdf)
- **GloFouling 2022 time-based model:** 179 m, 40,000 dwt SPC-coated bulk carrier at 14 kn, 20.4 t/day clean, 556 idle days and 1,271 operating days over 5 years. [GloFouling 2022 §2.2.2](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
  - **Equatorial region (25°C):** heavy slime by the end of year 1; small calcareous fouling in year 2; growth accelerates after 4 years to medium, then heavy calcareous fouling.
  - **Mediterranean region (17°C):** heavy slime during year 2; small calcareous fouling after about 2 years, then a plateau.
  - **Equatorial power trigger points:** the 20% penalty is reached about 1.5 years after coating; the 40% penalty about 3 years after coating.
  - **No-cleaning power increase:** more than 100% by year 5.
  - **No-cleaning cumulative fuel:** over 51,000 t in 5 years, against 39,560 t for an always-clean hull. That is a +30% fuel penalty (Equatorial) and +22% (Mediterranean) relative to always clean.
- **Uzun, Demirel, Coraddu & Turan (2019), *Ocean Engineering* 191:106432:** a time-dependent growth model driven by cumulative idle time and sea surface temperature (SST).
  - Fouling rating: FR = a·exp[−((t−t0)/τ)²], where t is cumulative idle time. The parameters t0 and τ are coating performance parameters fitted to field panel tests in equatorial and Mediterranean waters.
  - Calcareous coverage follows a logistic curve in idle time.
  - Parameters are interpolated linearly in SST between test sites. SST is estimated from latitude using a NOAA regression.
  - Mapping to roughness: k_s = 0.007143·FR² + 13.36·FR + 30 (µm) for 0 < FR ≤ 70. For calcareous coverage SC above 5%, k_s = 2.4669·SC² − 24.84·SC + 1065.7 (5 < SC ≤ 50), or 80·SC + 2000 (SC > 50).
  - **Validation 1:** a 176 m handymax tanker gave +32% frictional resistance after 1 year, validated against onboard data. ΔCF jumped from about 5% to about 30% in January 2013 after about 15 idle days at 0–1.5° latitude plus 6 days at about 10° latitude. The ship was idle about 30% of the time in warm regions.
  - **Validation 2:** a 258 m crude carrier gave +25% effective power over 3 years from noon reports.
  - [Uzun et al. 2019 (Strathprints)](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)
- **Fleet speed loss:**
  - Jotun's Levantis (2020): "average yearly speed loss for all vessel types and trades, regardless of what anti-fouling is used, is about six percent," and "may exceed six per cent." Compensating needs up to 18% more power for a typical bulk carrier.
  - Jotun notes its data comes from owners committed to hull performance, so it may understate the true fleet average.
  - Other outlets report the 6% as over a 5-year docking interval rather than per year, so the framing is ambiguous.
  - **[VENDOR]** [Maritime Executive 2020](https://maritime-executive.com/corporate/proactive-measures-needed-to-improve-hull-performance)
- **Measured in-service rates:**
  - 13,000 TEU container ship: +6.4% resistance per year (Ballegooijen 2016). [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
  - Data-driven case study of one ship (JMSE 2024): 0.00344 kn/day degradation, 9.57% performance loss over 478 days. [JMSE 12(8):1263](https://www.mdpi.com/2077-1312/12/8/1263)
- **Coating behaviour under static exposure** (Schultz 2004, 287 days static): silicone foul-release fouled worst, with up to 75% barnacle cover. Copper SPC showed 65% slime and 4% barnacles. This shows foul-release coatings need activity to self-clean. [GloFouling 2022 §2.1.2](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- Foul-release coatings are "most suitable for use on vessels which reach higher speeds and have higher levels of activity." [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)

### Inferences
- Model drivers ranked by evidence:
  1. Cumulative idle days, weighted by SST (strongest; Uzun model; I-Tech AIS work).
  2. Time since last dry-dock or coating.
  3. Coating type × activity (SPC tolerates idle better; foul-release needs speed).
  4. Cleaning events.
- **Indicative defaults, my judgement synthesised from the above:**
  - **Temperate, active, well-coated:** about 2–4% power per year.
  - **Average fleet:** about 4–7% per year resistance, roughly consistent with Ballegooijen and with Jotun's ~6% speed loss over a period.
  - **Tropical, high-idle:** 10–20% or more per year, potentially non-linear after 2–3 years.

### Gaps
- Uzun et al. Table 2 (t0 and τ per region and fouling type) and Table 3 (logistic constants) were not extracted. They are needed to implement the model and are in the linked PDF.
- I found no independent, peer-reviewed fleet-wide speed-loss-per-year statistic by ship type and coating class.

---

## 4. Non-biological hull roughness and ISO 19030

### Takeaway
Non-biological roughness adds a smaller but persistent penalty. The sources are:
- **Paint roughness:** new-ship average hull roughness (AHR) is about 110–130 µm, and in-service deterioration has historically been about 20–40 µm per year.
- **As-applied ablative paint alone** adds about 1.4% fuel against a hydraulically smooth hull (Schultz 2011).

ISO 19030 (2016, three parts) is the standard for measuring changes in hull and propeller performance. It compares a ship with its own past performance.

### Cited Findings
- **Townsin (IMarEST paper):** average new-ship hull roughness fell only slightly over a decade, from about 129 µm to 113 µm. Average in-service deterioration fell from about 40 µm to about 20 µm per year. [IMarEST library record](https://library.imarest.org/record/2291/files/2318.pdf)
- Townsin is credited with first establishing the roughness–powering link in the 1980s, and his methodology is still used in industry. AkzoNobel has published newer AHR predictions. **[VENDOR context]** [Maritime Executive](https://maritime-executive.com/corporate/new-predictions-for-hull-roughness)
- **As-applied coating roughness:**
  - DDG-51 case: as-applied AF coating (Rt50 = 150 µm, unfouled) raises fuel 1.4%, about $0.15M per ship per year. [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf)
  - Schultz 2007 scale: "deteriorated coating" is grouped with light slime at k_s ≈ 100 µm and about 9–11% power. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Coating renewal:** a Transport Canada study (Vard Marine and Algoma Central, 2022) measured about 5% fuel reduction from hull coating renewal on a Great Lakes vessel. [Transport Canada 2022](https://publications.gc.ca/collections/collection_2023/tc/T89-19-2022-eng.pdf)
- **Dry-docking against in-water cleaning:** for eight identical Aframax tankers (2012–2016 noon reports), dry-docking gave larger, statistically different fuel reductions than underwater hull cleaning. This is consistent with dry-docking also restoring coating and steel roughness, not only removing fouling. [Adland et al. 2018, J. Cleaner Production 178:1–13 (SNF)](https://snf.no/en/publications/2018/the-energy-efficiency-effects-of-periodic-ship-hull-cleaning/)
- **ISO 19030 status:**
  - ISO 19030-1:2016 (general principles, performance indicators for maintenance, repair and retrofit), ISO 19030-2:2016 (default method, with accuracy guidance), ISO 19030-3:2016 (alternative methods; some less accurate but more widely applicable).
  - Scope is ships with conventional fixed-pitch propellers. Variable-pitch propellers are deferred to later revisions.
  - [Nimonik ISO 19030-1](https://standards.nimonik.com/products/iso/19030-1/); [SCC ISO 19030-3](https://scc-ccn.ca/standardsdb/standards/8161709); [iTeh ISO 19030-1](https://standards.iteh.ai/catalog/standards/iso/ab3bfa13-c590-4028-856b-c0d1ea2f2bf0/iso-19030-1-2016)
  - A catalogue lists ISO 19030-1:2016 as "confirmed" (reconfirmed), with completion 19 April 2025. I found no evidence of a new edition as of November 2026. [iTeh catalogue](https://standards.iteh.ai/catalog/standards/iso/ab3bfa13-c590-4028-856b-c0d1ea2f2bf0/iso-19030-1-2016)
  - Jotun's "Hull Performance Solutions" guarantee was built around ISO 19030 when the standard was being finalised (2016). **[VENDOR]** [PCI Magazine](https://www.pcimag.com/articles/102180-iso-hull-and-propeller-performance-standard-passes-final-hurdle-as-jotun-refines-hps-guarantee?v=preview)

### Inferences
- ISO 19030's core method compares measured speed against an expected speed-power reference at a given draft and trim, giving percentage speed loss. It is naturally suited to estimating fouling and roughness as primary data where high-frequency sensor data exist. My recollection is that its four performance indicators are dry-docking performance, in-service performance, maintenance trigger and maintenance effect, all expressed as percentage speed loss; this was not verified from the standard text in this session.

### Gaps
- I did not verify the ISO 19030-2 indicator definitions or its stated accuracy figures from primary text, because the standard is paywalled.
- I could not verify the commonly quoted rule of thumb of about 1% power per 10 µm of AHR.

---

## 5. Propeller fouling and polishing savings

### Takeaway
Propeller polishing is a cheap, high-return measure. Typical documented savings:
- 1–3% (in-service programmes);
- 3–8% (IMO/ICCT estimate range);
- up to about 10% (vendor claims).

A fouled propeller alone can raise delivered power by about 20% (CFD, 5 mm barnacles). Measured gains in field trials, however, are sometimes negligible.

### Cited Findings
- **IMO GloFouling page (citing ICCT 2011):** energy savings of about 3–8% for propeller polishing and 1–10% for hull cleaning, depending on ship type, size, speed and profile. Marginal abatement costs are negative: about −$225/t CO2 for polishing and −$170/t for hull cleaning. [GloFouling GHG page](https://glofouling.imo.org/ghg-emissions)
- **Sohio in-service polishing programme:** 1–3% expected savings from quarterly or semi-annual polishing. [TRID 432378](https://trid.trb.org/View/432378)
- **Transport Canada 2022:** polishing savings could not be quantified because of insufficient data. Numerical analysis suggested a "modest improvement" and judged polishing worthwhile because of its low cost. [Transport Canada 2022](https://publications.gc.ca/collections/collection_2023/tc/T89-19-2022-eng.pdf)
- **Murrant et al. (2019), 62 m patrol ship:** no additional power reduction after propeller cleaning, beyond the 5% from hull cleaning. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Taylor (1943):** ships with moderately good propellers can still lose about 10% power. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Hundley (1991), destroyer:** cleaning the propeller alone cut the penalty from +115% to +70% shaft power. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Hydrex [VENDOR]:** blade roughness and shape changes can raise bunker consumption by up to 10%; its regular buffing is credited with 5% or more savings. [Ship & Bunker](https://shipandbunker.com/news/world/402849-hydrex-nabs-energy-globe-award-for-bunker-saving-propeller-buffing-technique)
- **Rubert scale (manufacturer view):** Rubert B corresponds to a new or well-polished propeller; Rubert D–E corresponds to 1–2 years in service. [Motorship](https://www.motorship.com/?p=130064)
- **GloFouling 5-year bulk carrier model, Equatorial, savings against no cleaning:**
  - propeller cleaning alone at years 3 and 4: −1%;
  - ultrasonic system for propeller alone: −3%;
  - hull cleaning alone: −14%;
  - so hull fouling dominates in this scenario.
  - [GloFouling 2022 Table 15](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Aframax tanker case:** a combination of hull and propeller cleaning can deliver nearly 7% fuel savings (about $2M between dry-dockings). [Riviera](https://www.rivieramm.com/news-content-hub/how-to-achieve-a-lsquocleanrsquo-fuel-saving-of-us2m-between-dry-dockings-56269)

### Inferences
- For modelling, treat propeller condition as a separate efficiency degradation term. A reasonable default is about 1–3% per year of propulsive efficiency loss, reset at polishing. Ballegooijen measured −2.6%/yr propeller efficiency on a large container ship.

### Gaps
- I found no large-sample peer-reviewed study isolating propeller-polishing savings on merchant ships.

---

## 6. Mitigation: coatings, grooming and in-water cleaning, dry-dock intervals, ultrasonics

### Takeaway
- **Modelled savings over a 5-year docking cycle** (179 m bulk carrier, GloFouling): proactive hull and propeller grooming saves about 22% of fuel and GHG against no cleaning (Equatorial) and about 18% (Mediterranean). Reactive cleaning in years 3–4 saves about 11–15%.
- **Empirical in-water cleaning savings** (tanker and bulk data): about 2–7% per event.
- **Coating vendors** claim about 6–9% from premium foul-release coatings against SPC. These are unverified.

### Cited Findings
- **GloFouling 2022 scenario results, 5 years, Equatorial, fuel $572.5/t:**

  | Scenario | Fuel cost | CO2e | Saving vs no cleaning |
  |---|---|---|---|
  | No cleaning | $29.65M | 161,083 t | – |
  | Hull cleaning at years 3 and 4 | – | – | −14% |
  | Propeller cleaning only | – | – | −1% |
  | Hull and propeller cleaning | – | – | −14% |
  | Ultrasonic system for propeller | – | – | −3% |
  | Reactive hull cleaning plus propeller ultrasonics | $25.27M | – | −15% (−23,825 t) |
  | Proactive grooming at 1.5, 2, 2.5 … 4.5 years | $23.07M | – | −22% (−35,760 t CO2e, −$6.58M) |
  | Always clean (ideal) | $20.85M | 113,248 t | −30% |

  - **Mediterranean results:** no cleaning 145,043 t; hull cleaning −11%; proactive −18%; always clean −22%.
  - **Proactive cleaning triggers:** the first clean happens at a 20% power penalty, then every half year. Reactive cleaning triggers at a 40% penalty, then yearly.
  - **Propulsion efficiency loss:** under proactive cleaning, it falls 3% before the first clean, then stays within 2.5%.
  - [GloFouling 2022 §2.2.2 and Tables 2, 15–18](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Empirical noon-report studies:**
  - Adland et al. (2018), eight Aframax tankers: periodic hull cleaning significantly reduces daily fuel consumption, and dry-docking reduces it more. [SNF](https://snf.no/en/publications/2018/the-energy-efficiency-effects-of-periodic-ship-hull-cleaning/); [NHH](https://nhh.no/en/research-centres/shipping-and-logistics/news/2018/new-article-by-adland-and-jia/)
  - An NHH master's thesis found 2.1–3.2% fuel savings from an additional hull cleaning (noon reports; vessel type not confirmed). [NHH Open Access](https://openaccess.nhh.no/nhh-xmlui/handle/11250/2982783?show=full)
- **Coating technologies** (GloFouling 2022 §2.1.1):
  - **Self-polishing copolymers (SPC):** effective for up to about 5 years, so preferred for long dry-dock intervals.
  - **Hybrid SPC:** acrylic plus rosin; performance and price sit between controlled-depletion polymers and SPC.
  - **Foul-release coatings (FRC):** low surface energy; best for high-speed, high-activity vessels.
  - [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Coating fuel-saving claims [VENDOR]:**
  - **AkzoNobel Intersleek 900:** about 6% against SPC and about 2% against Intersleek 700, "depending on application and in service conditions." [International Marine](https://www.international-marine.com/en/news/New-Intersleek-900-offers-improved-fuel-efficiency-and-reduced-emissions)
  - **Intersleek 1100SR:** "up to 9%" against conventional antifouling coatings. [International Marine](https://www.international-marine.com/en/in-focus/foul-release-coatings)
  - **Hempel Hempaguard (silicone hydrogel):** 20% CII improvement against "average" coatings and 6% against "top tier" coatings (baseline undefined), from an IMO regional conference presentation. A fuel-savings guarantee appears in Hempel's January 2026 brochure. [Hempel IMO presentation](https://wwwcdn.imo.org/localresources/en/About/Events/Documents/Regional%20Conference%20in%20Asia%20and%20the%20Pacific/presentation%2014%20-%20Nic%20Lawrence%20HEMPEL%20-%20DANISH%20EMBASSY.pdf); [Hempel brochure Jan 2026](https://www.hempel.com/-/media/Hempel/Files/Brochures-and-Leaflets/Segments/Marine/Fouling-control-brochure-Jan2026-EN.pdf)
  - **Jotun SeaQuantum X200 with HPS, Gearbulk case:** 0.5% speed loss over 60 months, $1.5M fuel saved, 12,055 t CO2 avoided. [Maritime Executive 2020](https://maritime-executive.com/corporate/proactive-measures-needed-to-improve-hull-performance)
  - **Jotun HullKeeper:** no specific fuel figure found.
- **Grooming against reactive cleaning:**
  - Proactive grooming means frequent mild cleaning before hard growth settles. It is less damaging to the coating and lowers invasive-species risk.
  - Reactive cleaning of heavy fouling can remove antifouling coating thickness and shorten service life.
  - Barnacle base plates often remain after cleaning.
  - [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf); [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf)
- **Ultrasonic systems:** transducers inside the hull, effective mainly in niche areas (sea chests, box coolers) and on propellers in the GloFouling scenarios. Hull-wide efficacy data are lacking. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **In-water cleaning standards:**
  - ISO 20679:2025 (*Testing of ship biofouling in-water cleaning systems*, ISO/TC 8/SC 2, January 2025): independent performance testing of cleaning systems for biofilm and macrofouling, including debris capture. Pass/fail criteria are left to authorities. [ISO 20679](https://www.iso.org/standard/86393.html)
  - ISO 6319:2026 (in-water cleaning, published 11 March 2026). [iTeh blog](https://standards.iteh.ai/articles/blog/latest-news/marine-environment-iso-6319-mar-2026)
  - The BIMCO industry standard on in-water cleaning (2021) is referenced by GloFouling. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **Dry-dock interval:** the GloFouling model uses a 5-year period between dry-dockings, consistent with SPC service life of up to 5 years. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)

### Inferences
- In a clean-hull baseline model, a ship on a proactive-grooming regime should average about 2–5% above clean over the cycle. A no-cleaning ship in warm, high-idle trade may average 20–40% above clean in years 3–5.

### Gaps
- The usual commercial cycle (5-year special survey with an intermediate survey at about 2.5 years, sometimes in-water rather than dry-dock) was not sourced in this session. It is classification-society practice and needs a DNV or ABS citation.
- I found no independent, third-party, ISO 19030-based comparison of SPC against foul-release coatings across a fleet.

---

## 7. Regulation (status November 2026) and the link to CII

### Takeaway
IMO biofouling rules are still voluntary under the 2023 Guidelines (MEPC.378(80)). Progress toward binding rules:
- MEPC 83 (April 2025) agreed to develop a legally binding framework;
- PPR 13 (February 2026) recommended a standalone instrument;
- MEPC 84 (27 April – 1 May 2026) agreed to develop a standalone legally binding instrument and approved terms of reference;
- adoption is targeted for about 2029.

Regional mandatory regimes are in force in New Zealand, Australia, California, the US federal system and Brazil. Biofouling has no direct place in CII, but cleaning is a recognised lever for improving CII ratings.

### Cited Findings
- **2023 Guidelines (MEPC.378(80)):** non-mandatory but globally consistent.
  - They recommend a ship-specific Biofouling Management Plan (BFMP).
  - They define a new two-part Biofouling Record Book: Part I covers inspections, maintenance and cleaning; Part II covers monitoring of biofouling risk parameters. It is not backward-compatible with the 2011 MEPC.207(62) version.
  - [ABS](https://ww2.eagle.org/en/rules-and-resources/regulatory-updates/biofouling-guidelines.html); [Bahamas Maritime Authority IN008](https://bahamasmaritime.com/wp-content/uploads/2024/08/IN008-Control-and-Management-of-Ships-Biofouling.pdf)
  - The 0–5 fouling rating scale was proposed in PPR 9/7 during drafting. [GloFouling 2022 Table 1](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
- **MEPC 83 (April 2025):** agreed to develop a "legally binding global framework" through four stages: work programme, legal structure, technical content, ratification. Adoption targeted by 2029. [Evac, July 2025](https://evac.com/article/biofouling-regulation-after-mepc-83/); [WorldPorts](https://www.worldports.org/imo-update-a-legally-binding-instrument-on-biofouling-under-development)
- **PPR 13 (February 2026):** recommended a standalone instrument, with terms of reference for MEPC 84 to approve. The working group reports to PPR 14 (January 2027).
  - Options considered included amending the BWM Convention or MARPOL, and MARPOL Annex III or SOLAS.
  - ICS supports a standalone instrument and opposes merging it with the AFS Convention.
  - [Hellenic Shipping News](https://www.hellenicshippingnews.com/imo-takes-a-step-closer-to-a-standalone-legal-instrument-on-biofouling-management/); [BIMCO PPR 13](https://www.bimco.org/news-insights/bimco-news/2026/02/16-ppr/); [ICS PPR 13/5/16](https://www.ics-shipping.org/wp-content/uploads/2026/01/PPR-13-5-16-Comments-on-the-potential-form-of-the-legally-binding-framework-on-ships-biofouling-manag.-ICS.pdf); [DNV PPR 13](https://www.dnv.com/news/2026/03-statutory-imo-sub-committee-on-pollution-prevention-and-response-ppr13/)
- **MEPC 84 (27 April – 1 May 2026):** "agreed that a standalone legally binding instrument should be developed for the control and management of ships' biofouling to minimize the transfer of invasive aquatic species." It concurred with PPR and tasked PPR with the work.
  - Terms of reference for Output 7.16 appear as Annex 22 of the MEPC 84 report.
  - A 2029 target is cited by MaritimeCyprus; I found only that one source for it.
  - [LISCR MEPC 84 summary](https://www.liscr.com/marketing/liscr/media/liscr/online%20library/maritime/mepc-84-meeting-summary.pdf); [ABS MEPC 84 brief](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2026/ABS-MEPC-84-Brief.pdf); [MEPC 84/16/Add.3 (MPA)](https://www.mpa.gov.sg/api/media/da10f74a-c3c1-4f83-9ea8-5376d5abc1ec/MEPC-84-16-Add.3---Report-Of-The-Marine-Environment-Protection-Committee-On-Its-Eighty-Fourth-Session-(Secretariat).pdf); [MaritimeCyprus](https://maritimecyprus.com/2026/05/04/maritime-compliance-imo-mepc-84-summary-building-momentum-toward-net-zero-shipping/)
- **New Zealand CRMS – Biofouling:** mandatory since 15 May 2018 (issued 2014).
  - Long-stay vessels (21 days or more) may carry only a slime layer and goose barnacles on hull surfaces.
  - Short-stay vessels may also carry small amounts of other fouling.
  - Compliance routes: clean before arrival, clean within 24 hours of arrival, or an approved Craft Risk Management Plan. Non-compliant ships can be directed to clean or leave.
  - [MPI CRMS](https://www.mpi.govt.nz/dmsdocument/17296/direct); [MPI commercial vessel guidance](https://www.mpi.govt.nz/dmsdocument/27480/direct); [Hesketh Henry](https://www.heskethhenry.co.nz/insights-opinion/update-new-zealands-new-biofouling-standards/)
  - A 2025 article cites 11 cruise ships flagged in one season. [Evac](https://evac.com/article/biofouling-regulation-after-mepc-83/)
- **Australia:** mandatory biofouling reporting in the pre-arrival report since 15 June 2022, with an education-first period to 15 December 2023.
  - Accepted practices include an IMO-consistent BFMP and record book, or hull and niche cleaning within 30 days before arrival with a cleaning report.
  - Vessels without accepted practices face further questions or inspection.
  - New options for non-commercial vessels start 17 June 2026.
  - [Australian DAFF requirements](https://www.agriculture.gov.au/sites/default/files/documents/Australian-biofouling-management-requirements.pdf); [West P&I](https://www.westpandi.com/publications/news/february-2022/australia-new-mandatory-biofouling-management-requ); [Noonsite](https://www.noonsite.com/news/australia-new-biofouling-management-requirements-come-into-force/)
- **California State Lands Commission (Marine Invasive Species Program):** vessels of 300 GT or more. Since 2017 it requires a BFMP, a Biofouling Record Book and an Annual Vessel Reporting Form, with a 60-day grace period before a notice of violation. [Env. Sci. Europe table](https://enveurope.springeropen.com/articles/10.1186/s12302-025-01178-7/tables/1); [CSLC guidance](https://www.slc.ca.gov/wp-content/uploads/sites/355/2018/08/MISPGuidanceDoc.pdf)
- **US federal (VIDA, 40 CFR 139.5):** requires a biofouling management plan. [40 CFR 139.5](https://www.federal-regs.com/title/40/part-139/139.5/)
- **Brazil:** cleaning requirements in force 17 June 2025, penalties from 1 February 2026. A BFMP and record book are required for vessels over 24 m. [Hellenic Shipping News](https://www.hellenicshippingnews.com/new-biofouling-regulations-in-brazil/); [UK P&I](https://www.ukpandi.com/news-and-resources/news/article/ships-biofouling-compliance-regional-standards-and-global-alignment/)
- **Link to CII:**
  - GloFouling 2022 concludes biofouling management "may be used as a means of compliance with IMO carbon intensity requirements" in the short to medium term. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)
  - MEPC 84 adopted amendments to the CII Guidelines (G1) and the 2024 SEEMP Guidelines; no fouling-specific provision was reported. [Türk Loydu](https://www.turkloydu.org/en-us/publications/articles/imo-marine-environment-protection-committee-mepc-84-key-regulatory-outcomes/)
  - Hempel markets its coating as a 20% CII improvement. **[VENDOR]** [Hempel IMO presentation](https://wwwcdn.imo.org/localresources/en/About/Events/Documents/Regional%20Conference%20in%20Asia%20and%20the%20Pacific/presentation%2014%20-%20Nic%20Lawrence%20HEMPEL%20-%20DANISH%20EMBASSY.pdf)

### Inferences
- There is a tension: invasive-species rules can restrict in-water cleaning (debris capture, port permissions), while CII and fuel cost reward frequent cleaning. Cleaning availability by port is therefore a driver of fouling state.
- The IMO biofouling instrument is a biosecurity measure, not a GHG measure. Its GHG effect is indirect.

### Gaps
- I did not retrieve the full MEPC 84 Annex 22 terms of reference, so the confirmed target completion year is unverified beyond one source.
- I found no details on whether California's 2026 rules changed.

---

## 8. Can fouling be inferred for modelling?

### Takeaway
Yes, with moderate accuracy. Fouling can be estimated two ways:
- **Directly as primary data:** ISO 19030-style deviation from a clean-hull speed-power baseline, using sensor data or, less accurately, noon reports.
- **As a modelled covariate:** from time since dry-dock or cleaning, cumulative idle days weighted by SST (Uzun 2019), coating type and activity (from AIS).

Both are demonstrated in the literature. Noon-report noise is the main obstacle.

### Cited Findings
- **Uzun et al. (2019):**
  - **Inputs:** cumulative idle time, latitude-derived SST at each idle location, and SPC coating field-test parameters.
  - **Outputs:** fouling rating and calcareous coverage, then k_s, then ΔCF via Granville scaling.
  - **Validation:** onboard power data for a 176 m tanker (+32% ΔCF in 1 year) and noon reports for a 258 m VLCC-class carrier (+25% PE over 3 years). Agreement was good.
  - [Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf); [TU Delft record](https://research.tudelft.nl/en/publications/time-dependent-biofouling-growth-model-for-predicting-the-effects/)
- **Baseline-deviation method:** a fouling-free baseline model is fitted, and the deviation in measured fuel per nautical mile is used as the fouling signal.
  - Before fouling and after cleaning, the deviation was about 7%, which is the noise floor.
  - During fouling it exceeded 13%.
  - [Chinese Journal of Ship Research](https://english.ship-research.com/en/article/doi/10.19693/j.issn.1673-3185.04395)
- **Noon reports against sensor data:** noon reports are easier to use but less accurate, because they average over speed and weather changes. A 2025 study using transfer learning from sensor data to noon reports cut shaft-power prediction MAPE by 10.6% for sister vessels, 3.6% for a similar vessel and 5.3% for a different vessel. [arXiv 2510.03003](https://arxiv.org/html/2510.03003v1)
- **Data-driven digital twins:** used to separate causes of speed loss, including fouling against weather. [Strathclyde](https://pureportal.strath.ac.uk/en/publications/data-driven-ship-digital-twin-for-estimating-the-speed-loss-cause/)
- **Fouling from propulsion data:** machine learning for propulsion power prediction and analysis of fouling-related deterioration. [UCL (Anderlini)](https://discovery-pp.ucl.ac.uk/10130239/1/Anderlini_OE-S-20-03303_1.pdf)
- **Single-ship degradation rate:** 0.00344 kn/day from operational data. [JMSE 2024](https://www.mdpi.com/2077-1312/12/8/1263)
- **Empirical step changes:** noon-report fleet data (Adland 2018) can detect step changes at hull cleaning and dry-docking events. [SNF](https://snf.no/en/publications/2018/the-energy-efficiency-effects-of-periodic-ship-hull-cleaning/)
- **AIS idle-exposure metric:** idle 14 days or more in water of 15°C or more was computed fleet-wide from AIS by Marine Benchmark and I-Tech. This shows a fouling-exposure proxy is feasible from AIS alone. **[VENDOR]** [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf)
- **Vendor AIS case:** AIS-derived insight extended a coating maintenance window by 12 months and saved about $150k per year in fuel. **[VENDOR]** [JDS Monitor](https://ship.jds-monitor.com/solutions/vessel-performance-monitoring/how-a-leading-anti-fauling-service-provider-leveraged-ais-data-to-optimize-cleaning-schedules-hull-coatings-cut-maintenance-costs-and-reduce-emissions/)
- **GloFouling call for data:** GloFouling recommends future work on ships' operational data, without prediction methods, to establish fleet fouling levels and a "useful formulation" correlating resistance with fouling condition. [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)

### Inferences
These are recommendations for an ISO 14083 engine.
- **Where primary fuel data exist** (MRV, DCS or noon reports): fouling is already embedded in measured fuel. No adjustment should be applied, or it would be double-counted. ISO 14083 favours primary data.
- **Where fuel is modelled from AIS** (speed, draft, power curve): apply a hull-condition multiplier, P_actual = P_clean × (1 + φ).
  - φ can be parameterised as φ = φ0 + g(cumulative idle days × SST weight, time since dry-dock or cleaning, coating class, activity).
  - φ0 is about 0.02–0.05 for as-applied coating and propeller roughness.
- **Default when vessel history is unknown:** a fleet-average φ of about 0.10–0.15, with an uncertainty band of about 0.05–0.30. This is consistent with Schultz FR-30 (+10%), Jotun's ~6% speed loss (≈18% power) and Swain's 19% upper estimate.
- **Observable AIS signals:** dry-dock events (multi-day shipyard visits), anchorage idle duration and location (giving SST), slow-steaming share and port stays.
- **Uncertainty tiers:** document φ as a modelled parameter with explicit uncertainty. Noon-report deviation methods have a noise floor of about ±5–7%, so fouling below about 5% cannot be resolved from noon data.

### Gaps
- I found no published, validated AIS-only fouling estimator applied at fleet scale with peer review.
- Uzun model coefficient tables (t0, τ, logistic constants) need extraction from the paper before implementation.
- Coating-type identification is not observable from AIS. It would need owner data or a default assumption (most of the fleet uses biocidal SPC or hybrid coatings, per [I-Tech 2025](https://storage.mfn.se/40184a6e-4044-4de0-b071-59d8026bba7c/how-much-could-barnacle-biofouling-limit-shippings-decarbonisation-2025.pdf)).
