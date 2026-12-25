# Vessel Design Characteristics (Type/Class, Size/DWT, Age/Vintage) as Drivers of Ocean Freight GHG Intensity

Research notes compiled 2026-11-05 to feed an ISO 14083 / GLEC-aligned ocean freight emissions engine. Unit note: IMO metrics are per nautical mile; 1 nm = 1.852 km, so g/t-nm ÷ 1.852 = g/t-km. IMO EEOI/AER figures are **CO2 tank-to-wake (TTW)**. GLEC and Clean Cargo figures are **CO2e**, and some are well-to-wake (WTW). Do not mix the two without converting.

Data vintage summary:
- IMO Fourth GHG Study: activity years 2012–2018, published 2020/21. This is the newest public per-type, per-size-bin intensity table. A Fifth IMO GHG Study had not been located.
- GLEC v3.1: published Oct 2024. Its non-container defaults come from the IMO 4th Study (2018 data); its container defaults come from Clean Cargo 2023.
- Clean Cargo 2025 report: published May 2026, corrected Aug 2026, covering 2025 data. This is the most current source.
- CII/EEXI regulatory data: 2022–2025.

---

## 1. Emissions intensity by ship type (container, bulk, tankers, gas carriers, general cargo, ro-ro, PCTC, reefer, ro-pax)

### Takeaway
Ship type alone moves intensity by more than an order of magnitude. At comparable large sizes, ranked from lowest to highest intensity per tonne-km:
- large bulk carriers and VLCCs: about 2.5–3 g CO2/t-km TTW
- large container ships: about 4–7
- gas carriers: about 9–11
- PCTC/vehicle carriers: about 30–40
- reefers: about 34–58
- ro-pax: about 80–140

Container intensity is better expressed per TEU-km. The 2025 global average is about 64 g CO2e/TEU-km WTW (dry) on actual utilisation. Lanes range from about 37 (Asia–N. Europe) to about 280 (intra-North America).

### Cited Findings
**IMO Fourth GHG Study 2020, Table 61: 2018 carbon intensity by ship type and size bin (voyage-based, "Option 2").** Values are the median EEOI (g CO2/t-nm), with the median AER (g CO2/dwt-nm) in brackets. Source for all rows: [IMO 4th GHG Study full report, Table 61, pp.183–185](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf).
- **Bulk carrier** (by dwt):
  - 0–9,999: 36.6 [22.2]
  - 10–35k: 12.1 [7.3]
  - 35–60k: 8.9 [5.4]
  - 60–100k: 7.5 [4.1]
  - 100–200k: 5.3 [2.7]
  - 200k+: 4.7 [2.3]
- **Container** (by TEU):
  - 0–999: 35.0 [23.1]
  - 1,000–1,999: 26.8 [17.0]
  - 2,000–2,999: 19.4 [11.5]
  - 3,000–4,999: 16.9 [10.3]
  - 5,000–7,999: 16.2 [10.0]
  - 8,000–11,999: 13.4 [8.3]
  - 12,000–14,499: 10.5 [6.8]
  - 14,500–19,999: 8.3 [5.5]
  - 20,000+: 7.9 [5.1]
- **Oil tanker** (by dwt):
  - 0–4,999: 95.8 [59.8]
  - 5–10k: 58.6 [33.7]
  - 10–20k: 41.9 [22.0]
  - 20–60k: 21.9 [9.2]
  - 60–80k: 14.0 [6.4]
  - 80–120k: 11.0 [4.8]
  - 120–200k: 8.4 [4.0]
  - 200k+: 5.5 [2.6]
- **Chemical tanker** (by dwt):
  - 0–4,999: 55.1 [42.7]
  - 5–10k: 37.7 [27.8]
  - 10–20k: 24.9 [17.0]
  - 20–40k: 15.8 [10.9]
  - 40k+: 12.1 [7.5]
- **Liquefied gas tanker** (by cbm):
  - 0–50k: 56.2 [30.6]
  - 50–100k: 20.4 [9.2]
  - 100–200k: 16.3 [10.2]
  - 200k+: 16.9 [10.3]
- **General cargo** (by dwt):
  - 0–4,999: 34.5 [22.8]
  - 5–10k: 30.4 [18.8]
  - 10–20k: 26.7 [16.3]
  - 20k+: 13.7 [8.3]
- **Refrigerated bulk** (by dwt):
  - 0–1,999: 202.6 [161.8]
  - 2–6k: 107.5 [71.1]
  - 6–10k: 82.2 [47.7]
  - 10k+: 62.9 [36.5]
- **Ro-Ro** (by dwt):
  - 0–4,999: 221.5 [164.0]
  - 5–10k: 63.5 [44.2]
  - 10–15k: 53.4 [39.7]
  - 15k+: 27.1 [17.8]
- **Vehicle carrier / PCTC** (by GT):
  - 0–30k: 143.6 [49.3]
  - 30–50k: 70.4 [21.7]
  - 50k+: 57.3 [16.5]
- **Ferry-RoPax** (by GT):
  - 0–1,999: 730.2
  - 2–5k: 352.2
  - 5–10k: 262.9
  - 10–20k: 190.2
  - 20k+: 149.0
- **Cruise** (by GT): 150k+: 121.8

**IMO aggregate figures.**
- International shipping as a whole improved from 15.16 to 10.70 g CO2/t-nm EEOI (−29.4%) between 2008 and 2018, voyage-based. AER went from 7.40 to 5.84 g CO2/dwt-nm (−21.0%) — [IMO 4th GHG Study Executive Summary, Table 2](https://www.maritimecyprus.com/wp-content/uploads/2021/03/4th-IMO-GHG-Study-2020.pdf)
- The lowest carbon intensity levels belong to bulk carriers and oil tankers, followed by container ships — [IMO 4th GHG Study Exec Summary](https://www.maritimecyprus.com/wp-content/uploads/2021/03/4th-IMO-GHG-Study-2020.pdf)

**GLEC Framework v3.1 (Oct 2024), Module 2, Table 13: non-container default intensities.**
- Values are g CO2e/t-km on HFO: TTW / WTW / WTW with the +15% distance adjustment factor (DAF). They are derived from the IMO 4th GHG Study median fuel consumption per size bin plus 10% (roughly the interquartile range), "to avoid a risk of underestimation". The non-container values include a +15% DAF — [GLEC Framework v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)
- **Bulk carrier** (dwt bins):
  - 0–10k: 26.5 / 31.2 / 35.9
  - 10–35k: 7.3 / 8.6 / 9.8
  - 35–60k: 5.3 / 6.3 / 7.2
  - 60–100k: 4.4 / 5.2 / 5.9
  - 100–200k: 3.0 / 3.5 / 4.0
  - 200k+: 2.7 / 3.1 / 3.6
- **Oil tanker** (dwt bins):
  - 0–5k: 73.0 / 86.1 / 99.0
  - 5–10k: 40.1 / 47.2 / 54.3
  - 10–20k: 31.4 / 37.0 / 42.5
  - 20–60k: 15.3 / 18.1 / 20.8
  - 60–80k: 8.8 / 10.3 / 11.9
  - 80–120k: 6.9 / 8.1 / 9.3
  - 120–200k: 5.1 / 6.0 / 6.9
  - 200k+: 3.1 / 3.7 / 4.2
- **Chemical tanker** (dwt bins):
  - 0–5k: 51.2 / 60.3 / 69.3
  - 5–10k: 22.7 / 26.7 / 30.7
  - 10–20k: 15.4 / 18.2 / 20.9
  - 20–40k: 9.4 / 11.1 / 12.8
  - 40k+: 7.2 / 8.5 / 9.8
- **General cargo** (dwt bins):
  - 0–5k: 22.4 / 26.4 / 30.4
  - 5–10k: 18.1 / 21.3 / 24.5
  - 10–20k: 16.1 / 18.9 / 21.8
  - 20k+: 8.3 / 9.8 / 11.3
- **Liquefied gas tanker** (cbm bins):
  - 0–50k: 40.2 / 47.4 / 54.5
  - 50–100k: 11.7 / 13.7 / 15.8
  - 100–200k: 9.2 / 10.8 / 12.5
  - 200k+: 9.7 / 11.5 / 13.2
- **Refrigerated bulk** (dwt bins):
  - 0–2k: 134.4 / 158.4 / 182.2
  - 2–6k: 65.1 / 76.8 / 88.3
  - 6–10k: 48.8 / 57.5 / 66.1
  - 10k+: 35.9 / 42.3 / 48.7
- **Ferry-RoPax** (GT bins):
  - 0–2k: 453.0 / 533.8 / 613.9
  - 2–5k: 218.8 / 257.9 / 296.6
  - 5–10k: 169.5 / 199.7 / 229.7
  - 10–20k: 108.3 / 127.7 / 146.8
  - 20k+: 81.8 / 96.4 / 110.9
- **Ro-Ro** (dwt bins; t-km here is the gross weight of truck plus cargo):
  - 0–5k: 172.2 / 202.9 / 233.4
  - 5–10k: 37.7 / 44.4 / 51.0
  - 10–15k: 31.3 / 36.9 / 42.5
  - 15k+: 16.5 / 19.5 / 22.4
- **Vehicle carrier** (GT bins):
  - 0–30k: 83.7 / 98.7 / 113.5
  - 30–50k: 39.9 / 47.1 / 54.1
  - 50k+: 32.5 / 38.3 / 44.0
- **Other liquids tankers**:
  - 0–999 dwt: 1038.3 TTW (an outlier)
  - 1000+ dwt: 27.8 TTW
- GLEC v3.1 does not tabulate VLSFO and MDO TTW separately in the excerpt above. They are close to the HFO values (for example, bulk 0–10k MDO is 25.6 TTW), and WTW is about 3% higher for VLSFO than HFO — [GLEC Framework v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)
- The table extraction was column-scrambled. The values above were reconstructed by column and checked for internal consistency: WTT + TTW = WTW, and WTW × 1.15 = DAF column.

**GLEC v3.1, Tables 14–15: container defaults.**
- They are derived from Clean Cargo reporting-year 2023 data: WTW CO2e, 70% load factor, with the +15% DAF in the "end user" values — [GLEC Framework v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)
- **Industry average**:
  - Dry: 63.7 g CO2e/TEU-km aggregate; end-user 72.7 (WTT 11.0 + TTW 61.7)
  - Reefer: 129.7 aggregate; 148.0 end-user
- **Major lane groups** (aggregate dry / reefer):
  - Trans-Suez: 41.0 / 104.7
  - Trans-Pacific: 55.7 / 117.6
  - Trans-Atlantic: 74.2 / 141.7
  - Panama: 80.4 / 148.8
  - Other Global: 77.4 / 143.6
- **Selected detailed lanes** (dry aggregate):
  - Asia–N. Europe: 38.7 (end-user 44.1)
  - Asia–Med: 42.1
  - Intra-NE Asia: 100.7
  - Intra-SE Asia: 116.1
  - Intra-Med: 137.5
  - Intra-N. Europe: 141.3

**GLEC v3.2 (reported Oct 2025).** A secondary source says v3.2 split the single container factor into size classes: 3,000–8,000 TEU about 9.1 g CO2e/tkm, and 8,000+ TEU about 7.6 g CO2e/tkm — [ecofreight.co blog](https://ecofreight.co/blog/glec-v3-2-explained). This is **unverified against the primary SFC document** and should be treated as provisional.

**Clean Cargo 2025 report** (covering 2025 data; published May 2026, corrected Aug 2026).
- Coverage and method:
  - 18 carriers reported, covering more than 85% of global container capacity, across 4,342–4,473 vessels per year.
  - Intensities are WTW CO2e.
  - From 2025, intensities use actual vessel-level TEU-km instead of the previous 70% utilisation assumption.
  - An industry correction factor of 1.20 converts 2025 actual-basis values to the old 70% basis.
  - Source: [Clean Cargo 2025 Global Ocean Container GHG Emission Intensities](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf). The copy read was the "Corrected version – August 2026". The link may host the original June 2026 version.
- 2025 all-lane average:
  - Dry: **63.8 g CO2e/TEU-km** (actual-basis), or 53.2 on the 70% basis
  - Reefer: **131.8** (actual-basis), or 109.8 on the 70% basis — [Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)
- 70%-basis global dry trend:
  - 2019: 66.2
  - 2020: 66.4
  - 2021: 74.35
  - 2022: 70.6
  - 2023: 63.66
  - 2024: 62.35
  - 2025: 53.16 (−14.7% vs 2024)
- 70%-basis global reefer trend:
  - 2019: 120.1
  - 2021: 138.31
  - 2023: 129.69
  - 2024: 123.7
  - 2025: 109.82 (−11.2%)
  - Source: [Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)
- 2025 dry lane values (actual-basis, g CO2e/TEU-km), deep-sea:
  - Asia–N. Europe: 37.3
  - Asia–Med: 44.7
  - Asia–NA East Coast/Gulf: 53.5
  - Asia–NA West Coast: 53.7
  - Asia–ME/India: 71.9
  - Asia–Africa: 78.2
  - Asia–Oceania: 87.4
  - Europe–Africa: 108.2
- 2025 dry lane values, regional and short-sea:
  - SE Asia–NE Asia: 96.1
  - N. Europe–Med: 101.0
  - Intra-SE Asia: 112.4
  - Intra-NE Asia: 120.5
  - Intra-ME/India: 131.3
  - Intra-S. America: 142.6
  - Intra-N. Europe: 151.9
  - Intra-Med: 174.9
  - Intra-Africa: 176.6
  - S. America–Africa: 210.6
  - Intra-N. America: 279.5
  - Source: [Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)
- Clean Cargo names the 2025 drivers of improvement as: operational adaptation to Cape rerouting, entry of new fuel-efficient tonnage, slow steaming and blank sailings under overcapacity, and uptake of LNG and methanol dual-fuel newbuilds — [Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)

**Older ICCT/UCL estimates (2011 data, superseded).**
- Container ships, calculated technical efficiency (g CO2/t-nm):
  - 0–1,000 TEU: 34.2
  - 1,000–2,000: 25.8
  - 2,000–3,000: 22.2
  - 3,000–5,000: 20.7
  - 5,000–8,000: 21.0
  - 8,000+: 16.2
- Pure car carriers:
  - Under 4,000 CEU: 57.2
  - 4,000+ CEU: 30.7
- Source: [UCL for ICCT 2013, Table 33](https://theicct.org/wp-content/uploads/2021/06/UCL_ship_efficiency_forICCT_2013.pdf)

### Inferences
- Converted to g CO2/t-km TTW, the 2018 IMO medians for large ships are:
  - Capesize bulk (100–200k dwt): about 2.9
  - VLOC/200k+ bulk: about 2.5
  - VLCC: about 3.0
  - Aframax (80–120k dwt): about 5.9
  - 14,500–20,000 TEU container: about 4.5
  - 20k+ TEU container: about 4.3 (on AIS-estimated cargo tonnes)
  - Large LNG carriers (100–200k cbm): about 8.8
  - Large PCTC: about 31
  - Large reefer: about 34
  - Large Ro-Ro: about 15
  - Large ro-pax: about 80
- GLEC TTW defaults run about 5–15% above these medians, because GLEC adds +10% to the median.
- Per-TEU-km and per-tonne-km values reconcile at roughly 10 t/TEU (the GLEC default). Example: Clean Cargo's 63.8 g CO2e/TEU-km WTW is about 6.4 g CO2e/t-km WTW, or about 5.3 TTW CO2.
- That is consistent with the IMO container fleet median being dominated by 3,000–12,000 TEU ships (8.7–7.2 g/t-km). Cargo tonnes per TEU actually vary from about 6 to 14.5 t (GLEC's lightweight and heavyweight alternatives).
- For an engine, a sensible hierarchy is:
  1. Vessel-specific primary data (actual fuel and TEU-km, per ISO 14083)
  2. Clean Cargo lane-specific factors for containers
  3. GLEC type × size-bin defaults for non-container vessels
  4. Type-only averages as a last resort

### Gaps
- No public Fifth IMO GHG Study with 2019–2024 per-size-bin intensities was found. The 2018 table remains the most recent comprehensive public dataset.
- The primary GLEC v3.2 sea tables (Oct 2025) could not be retrieved, so the container size-split values are unverified.
- Smart Freight Centre has reportedly published deep-sea ro-ro (PCTC) industry-average factors ([SFC news](https://smart-freight-centre-prod.herokuapp.com/en/about-sfc/news/smart-freight-centre-publishes-first-industry-average-emission-intensity-factors-for-deep-sea-ro-ro-shipping)), but the values were not retrieved.
- No public per-type EU MRV (THETIS) aggregate intensity table was retrieved for 2023–2025.

---

## 2. Economies of scale: intensity vs size bins

### Takeaway
Size is the single strongest design determinant of g/t-km within a type. IMO says inter-ship differences are "first of all determined by ship size, which is a general proxy of design efficiency".
- From the smallest to the largest bins, median intensity falls by a factor of:
  - about 8 for bulk carriers
  - about 17 for oil tankers
  - about 4.4 for container ships
- Across commercially relevant deep-sea ranges the effect is smaller:
  - Handysize to Capesize bulk: about 1.7×
  - MR to VLCC tanker: about 4×
  - 3–5k TEU to 20k+ TEU container: about 2.1×
- Gains flatten at the top end:
  - 14.5–20k TEU vs 20k+ TEU: about 5% apart
  - LNG carriers above 100k cbm show no further gain

### Cited Findings
- "Values of EEOI and AER of individual ships of a specific type generally decreased with ship size … the differences between operational carbon intensity of ships, no matter which metric has been applied, are first of all determined by ship size, which is a general proxy of design efficiency" — [IMO 4th GHG Study, §3, p.186](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- 2018 median EEOI (g CO2/t-nm) by size class — [IMO 4th GHG Study, Table 61](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf):
  - **Container**: 26.8 (1–2k TEU), 16.9 (3–5k), 13.4 (8–12k), 10.5 (12–14.5k), 8.3 (14.5–20k), 7.9 (20k+)
  - **Bulk**: 12.1 (Handysize 10–35k), 8.9 (35–60k, Supramax/Handymax), 7.5 (60–100k, Panamax/Kamsarmax), 5.3 (100–200k, Capesize), 4.7 (200k+, VLOC/Newcastlemax)
  - **Oil tanker**: 21.9 (20–60k, MR), 14.0 (60–80k, Panamax/LR1), 11.0 (80–120k, Aframax/LR2), 8.4 (120–200k, Suezmax), 5.5 (200k+, VLCC)
- The fleet average ship size grew between 2008 and 2018. "The increasing average ship size had taken a dominant role in carbon intensity reduction in all typical ship types when compared with 2008" — [IMO 4th GHG Study Exec Summary](https://www.maritimecyprus.com/wp-content/uploads/2021/03/4th-IMO-GHG-Study-2020.pdf)
- The study separates size-mix effects from like-for-like improvement (2008→2018), comparing overall vs individual-ship based reduction:
  - Bulk carriers: 38% overall vs 28% individual
  - Chemical tankers: 19% reduction overall vs a 4% *increase* individually
  - Oil tankers: 26% vs 8%
  - Container ships: 26% vs 20%
  - General cargo: 26% vs 21%
  - Interpretation: tanker and bulk gains were "largely led by increasing ship size", while container and general cargo gains came mainly from "individual design and operational improvement" — [IMO 4th GHG Study Exec Summary](https://www.maritimecyprus.com/wp-content/uploads/2021/03/4th-IMO-GHG-Study-2020.pdf)
- Design speed rose with ship size in older container designs, which "erodes the energy efficiency benefit achieved through scale". The 2011 data showed a break in the linear size trend at about 3,000 TEU — [UCL for ICCT 2013](https://theicct.org/wp-content/uploads/2021/06/UCL_ship_efficiency_forICCT_2013.pdf)
- MAN ES reports that "most vessels are delivered with a design speed around 22 knots", and the largest ULCVs show a tendency below 22 kn, "breaching the tendency of the past that the service speed would only increase with an increase in vessel size" — [MAN ES, Propulsion trends in container vessels](https://www.man-es.com/docs/default-source/marine/tools/propulsion-trends-in-container-vessels.pdf)
- Container lane intensity reflects deployed ship size. In 2025, Asia–N. Europe (ULCV-dominated) was 37.3 g CO2e/TEU-km, against 151.9 for intra-N. Europe and 279.5 for intra-N. America (feeder and short-sea) — [Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)
- The GLEC default ratios mirror these size effects (TTW HFO, g CO2e/t-km) — [GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf):
  - Bulk 200k+ dwt (2.7) vs 10–35k (7.3): 2.7×
  - Oil tanker 200k+ (3.1) vs 20–60k (15.3): 4.9×
- The EEDI reference lines themselves encode the scale effect as power laws of capacity:
  - Bulk: 961.79 × DWT^−0.477
  - Tankers: 1218.80 × DWT^−0.488
  - Containerships: 174.22 × DWT^−0.201 (the capacity definition for containerships in EEDI/EEXI was not checked; see Gaps in §5)
  - Sources: [ClassNK EEXI outline](https://www.classnk.or.jp/hp/pdf/activities/statutory/eexi/eexi_rev3e.pdf); [MEPC.231(65)](https://wwwcdn.imo.org/localresources/en/KnowledgeCentre/IndexofIMOResolutions/MEPCDocuments/MEPC.231(65).pdf)
  - The reference lines were derived from ships built 1999–2008 — [ClassNK notes via search](https://www.classnk.com/hp/pdf/tech_info/tech_img/T1048e.pdf)

### Inferences
- For parameterisation, intensity within a type can be modelled as I = a·Capacity^−c, using the EEDI reference-line exponents as a physically grounded prior (c ≈ 0.48 for bulk and tankers, c ≈ 0.20 for containers on DWT).
- Fitting the IMO 2018 medians gives steeper effective exponents for bulk and tankers across the full range:
  - Bulk 35k→150k dwt: about −0.36 effective
  - Tanker 40k→300k dwt: about −0.68 effective, partly because small tankers run partially laden and serve short-haul trades
  - Using the IMO size-bin medians directly is safer than a single curve.
- Diminishing returns at the top end (14.5–20k vs 20k+ TEU, about 5%; LNG 100–200k vs 200k+ cbm, no gain) suggest capping size credits for ULCVs and Q-Max/Q-Flex.
- Size-bin effects in operational data mix design scale with trade and route (short-haul, port-heavy small ships) and utilisation. An engine using size bins captures both, which is appropriate for default factors.

### Gaps
- No primary 2023–2025 per-TEU fuel-consumption comparison for 24,000 TEU ULCVs vs neo-Panamax, using actual Clean Cargo vessel-size breakdowns, was found. Clean Cargo publishes by lane, not by vessel size bin.
- The ITF/OECD mega-ships report (2015) was not retrievable (an HTML block page was returned).

---

## 3. Ship age / build vintage: design-efficiency trends and in-service degradation

### Takeaway
Build vintage affects intensity through three channels:
1. **Design efficiency** (hull form, design speed, engine generation). This was non-monotonic over time. It improved in the 1980s, peaked around 1990, and got worse through the 2000s, especially for container ships built for high speed. It then improved again post-2010 ("eco" designs, EEDI Phase 1–3, lower design speeds).
2. **Engine SFC generation**: about 10% better SFC per engine generation (pre-1983 → 1984–2000 → 2001+).
3. **In-service degradation**: hull fouling and roughness, typically +2% to +11% power, with an average of about 7–9%, rising between dry-dockings.

Empirical age effects on *operational* intensity are weaker and confounded by operations (speed, idle time). Smaller and older bulk segments do show higher shares of D/E CII ratings.

### Cited Findings
**Design efficiency over decades.**
- A CE Delft study for T&E and Seas at Risk (April 2015) analysed the design efficiency (EIV) of new ships over 50 years:
  - The average efficiency of new ships "deteriorated since 1990 by 10% on average"
  - Design efficiency improved 22–28% in the 1980s and reached an optimum in the 1990s; the 2000s deterioration wiped out much of that gain
  - Best-year vs 2013 designs: bulkers around 1990 were about 14% better, tankers around 1988 about 10% better, and container ships built in 1985 about 25% better than those built in 2013 (per TEU-nm design, excluding size effects)
  - Going back to 1990s designs could improve design efficiency by 5–15%
  - Source: [T&E Briefing: Historical trends in ship design efficiency](https://uploads.transportenvironment.org/production/files/2015040920Briefing20Historical20trends20study_FINAL.pdf?dm=1714392818)
- 2011 AIS-based analysis: within most size categories, container ship technical efficiency "has got worse (higher) with time (a trend not observed in the wet and dry bulk fleets). Only for ships built in the last (0-5 years) is the trend starting to reverse", attributed to rising design speeds — [UCL for ICCT 2013](https://theicct.org/wp-content/uploads/2021/06/UCL_ship_efficiency_forICCT_2013.pdf)
- The same study found older container ships kept operating speeds closer to design speed than newer ships. Bulk fleets showed no relationship between age and degree of slow steaming — [UCL for ICCT 2013](https://theicct.org/wp-content/uploads/2021/06/UCL_ship_efficiency_forICCT_2013.pdf)
- Since 2008, the design speed of Panamax and larger container ships fell from about 25–27 kn to about 20–22 kn. Many ships delivered in the last decade operate 3–4 kn below design speed — [MAN ES container propulsion trends](https://www.man-es.com/docs/default-source/marine/tools/propulsion-trends-in-container-vessels.pdf)
- 2008–2018: "large improvement in overall design efficiency has been observed in most segments, especially in oil tankers, bulk carriers and chemical tankers" — [IMO 4th GHG Study Exec Summary](https://www.maritimecyprus.com/wp-content/uploads/2021/03/4th-IMO-GHG-Study-2020.pdf)
- Like-for-like 2008→2018 changes by size bin (2008 aggregate EEOI, Op2, vs 2018 mean; indicative, since the statistics differ) — [IMO 4th GHG Study, Tables 59 & 61](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf):
  - Containers 3–5k TEU: 20.95 → 17.0 (about −19%)
  - Containers 8–12k TEU: 16.65 → 13.3 (about −20%)
  - Bulk 60–100k dwt: 11.82 → 7.6 (about −36%)
  - Bulk 200k+ dwt: 4.44 → 4.7 (about +6%)

**Engine generation (SFC baseline, g/kWh, HFO)**, by build period (before 1983 / 1984–2000 / 2001+) — [IMO 4th GHG Study, Table 19, p.70](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf):
- Slow-speed diesel (two-stroke): 205 / 185 / 175
- Medium-speed (four-stroke): 215 / 195 / 185
- High-speed: 225 / 205 / 195
- LNG Otto dual-fuel slow-speed (2001+): 148 g/kWh LNG + 0.8 MDO pilot
- LNG Diesel (ME-GI type): 135 LNG + 6.0 MDO
- Gas turbines: 305
- Steam turbines (legacy LNG carriers): 340 HFO
- IMO and engine makers state that "the age-related change in emissions is already captured in the SFCbase from the different engine generations" — [IMO 4th GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)

**In-service degradation (hull and engine).**
- The IMO 3rd and 4th GHG Studies apply a constant 9% resistance and fuel penalty for hull fouling (ηf = 0.917), plus a weather margin of +15% power for ocean-going ships and +10% for coastal ships (ηw = 0.867 and 0.909).
- Olmer et al. (2017), cited in the same study, model a variable fouling factor based on age, initial roughness, length and years since dry-dock. It increased main-engine power by **7% on average, ranging 2–11%**, depending on age and maintenance.
- Source: [IMO 4th GHG Study, §2, p.64](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- A 2025 scenario model of 52,636 vessels estimated that moderate fouling raises annual fuel and GHG by 20–30% on average. This is a modelled scenario, not measured — [Ocean Engineering/ScienceDirect 2025](https://www.sciencedirect.com/science/article/pii/S0141118725004559)
- An EU project reported about +40% fuel after 6 months for a ship with no antifouling protection. This is an extreme bound — [CORDIS project 650878](https://cordis.europa.eu/project/id/650878/reporting/es)
- A 2013 AIS study tested whether operational efficiency tracks age and found no evidence to support it — [UCL for ICCT 2013](https://theicct.org/wp-content/uploads/2021/06/UCL_ship_efficiency_forICCT_2013.pdf). Caveat: the search snippet was not verified in the full text.

**"Eco-ship" vintage effects** (industry claims, not independent):
- New-generation Capesize design: about 57–58 t/day vs 65 t/day for current designs (about −11–12%) — [LDA](https://www.lda.fr/?p=2958)
- Euronav argues that VLCC "eco" gains can largely be matched by retrofit; for example, a Mewis duct gives about 7–10% on VLCC and Suezmax — [Marine Log](https://www.marinelog.com/news/euronav-best-vlcc-eco-gains-from-retrofits-not-newbuilds/)
- Awilco claims its eco tankers save 30 t/day vs predecessors — [Jotun Insider](https://www.jotun.com/ww-en/industries/news-and-stories/jotun-insider/focus-on-efficiency-pays-dividends)

**Fleet age.**
- The average merchant fleet age is now above 22 years by number of ships (UNCTAD, reported by Splash247) — [Splash247](https://splash247.com/?p=194057)
- A secondary source attributes to UNCTAD:
  - 21.9 years by number and 11.5 years by capacity
  - Bulk carriers 11.1, container ships 13.7, tankers 19.7
  - The year of these figures is uncertain (possibly 2022) — see Gaps.

**Age and CII.**
- A 2025 study of tanker and bulk carrier secondhand prices found higher-rated (A/B) ships tend to be younger and command price premiums. The exception: E-rated Aframaxes were younger than D-rated ones — [Maritime Economics & Logistics 2025](https://link.springer.com/article/10.1057/s41278-025-00316-5) (abstract-level only; full text paywalled)
- ICS, MEPC 82/6/2 (2023 data): found "no correlation between good ship design and attained CII values". Operational profile "has a profound impact". A sister-ship tanker was rated D mainly because it spent about half the year at anchor — [ICS MEPC 82/6/2](https://www.ics-shipping.org/submission/mepc-82-6-2-key-drivers-of-the-cii-rating-system/) (summary via search; page returned 403)

### Inferences
- **Vintage modifier**: a defensible engine parameter is an SFC step by build era, applied to a size-bin baseline. Taking 2001+ as 1.00, SSD SFC implies about 1.06× for 1984–2000 and about 1.17× for pre-1983. Overlay a design-era hull/speed factor:
  - Container ships built about 2000–2010 for high design speeds were likely about 10–25% worse by design than post-2015 low-speed designs.
  - Bulk and tanker vintage effects are smaller, about 5–15%.
- Caution: operational slow steaming compresses the realised gap, because design-speed penalties matter less when all ships sail below design speed.
- **Degradation modifier**: a fleet-average fouling uplift of about 7–9% is already embedded in IMO-derived defaults (and hence GLEC). An engine should not add a separate fouling factor on top of GLEC defaults. When modelling from first principles (power curves), apply about +2–11% depending on time since dry-dock.
- No robust published "% per year of age" engine deterioration rate was found. Linear age-degradation factors should be treated as an assumption, not an evidence-based parameter.

### Gaps
- There is no authoritative, peer-reviewed estimate of annual efficiency degradation (% per year) attributable to age alone, separated from fouling cycles and retrofits.
- The full UNCTAD Review of Maritime Transport 2025 table of average age by ship type was not retrieved, so the type-level ages above are unverified for 2025.
- No public fleet-wide statistical analysis of build year vs CII rating (from IMO DCS 2023–2024) was located. Evidence is from class-society subsets and price studies.

---

## 4. Hull form, engine type, derating, propellers, energy-saving devices (ESDs), and wind/air-lubrication retrofits

### Takeaway
- Two-stroke slow-speed engines have about 5–6% lower SFC than four-stroke medium-speed engines of the same generation (175 vs 185 g/kWh HFO, 2001+ engines).
- Individual hydrodynamic ESDs typically deliver 2–8% each (sometimes claimed up to 10–12%).
- Air lubrication delivers about 3–13%.
- Rotor sails deliver about 1–12% per rotor, highly route- and wind-dependent.
- Savings are not additive when devices target the same flow (for example PBCF plus a rudder bulb).
- Most figures come from vendors or model tests. Independent sea-trial values are typically at the low end.

### Cited Findings
- Engine type: the SFC baseline for 2001+ engines, HFO — [IMO 4th GHG Study, Table 19](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf):
  - SSD (two-stroke): 175 g/kWh
  - MSD (four-stroke): 185
  - HSD: 195
  - Steam turbine: 340
- Two-stroke efficiency rises with the ratio of maximum firing to mean effective pressure, which derating exploits; and with stroke/bore ratio, as in ultra-long-stroke "G-type" designs. Derating lowers mep and SFOC — [MAN ES container propulsion trends](https://www.man-es.com/docs/default-source/marine/tools/propulsion-trends-in-container-vessels.pdf)
- EEDI Phase 3 is driving lower installed power (SMCR) and lower design speed. MAN shows the approximate SMCR needed for Phase 3 compliance — [MAN ES](https://www.man-es.com/docs/default-source/marine/tools/propulsion-trends-in-container-vessels.pdf)
- ICCT (2019) analysed real ships:
  - Rotor sails reduce route-level fuel and emissions by **1–12% per rotor**
  - Air lubrication reduces them by **about 3–13%**, depending on draught and speed
  - A sea trial of a single small rotor gave 6.1%
  - Literature values for kites (SkySails claims) are 10–15%
  - Source: [ICCT, "Rotors and bubbles"](https://theicct.org/wp-content/uploads/2021/06/Rotors_and_bubbles_2019_05_12.pdf)
- Pre-swirl ducts (sea-trial values in a research review):
  - Mewis duct: 7.5%
  - Schneekluth duct: 12%
  - Source: [MDPI J. Mar. Sci. Eng. 2022](https://www.mdpi.com/2077-1312/10/3/388)
  - Other estimates: Mewis 4–8%, pre-swirl stators 3–6% — [ShipCalculators wiki](https://shipcalculators.com/wiki/energy-saving-devices) (low authority)
  - Euronav: Mewis duct about 7–10% on VLCC and Suezmax — [Marine Log](https://www.marinelog.com/news/euronav-best-vlcc-eco-gains-from-retrofits-not-newbuilds/)
- PBCF (propeller boss cap fins):
  - The manufacturer claims about 5% average saving — [PBCF](https://www.pbcf.jp/en/pbcf-en/)
  - Tank tests under ship-wake conditions showed about 3–4%. PBCF combined with a rudder bulb gives less than the sum, because both target the hub vortex — [PBCF FAQ](https://www.pbcf.jp/en/faq-en/)
  - A lower estimate is 0.5–1.5% — [VICUSdt](https://vicusdt.com/en/propulsion-equipment/energy-saving-devices/) (vendor and low authority)
- ABS's Nov 2025 survey of energy-efficiency technologies tabulates typical energy savings per technology (for example 5–10% for hull-form optimisation), with TRL/CRL — [ABS, Energy Efficiency and Underwater Radiated Noise Technologies (Nov 2025)](https://ww2.eagle.org/content/dam/eagle/publications/Energy%20Efficiency%20and%20Underwater%20Noise%20Technologies.pdf). The table did not extract cleanly; values beyond hull optimisation were not verified.
- Optimising vessel design (hull) can cut consumption by more than 5% (Awilco) — [Jotun Insider](https://www.jotun.com/ww-en/industries/news-and-stories/jotun-insider/focus-on-efficiency-pays-dividends)

### Inferences
- For an engine, technology flags should be applied as multiplicative reductions with conservative central values. Suggested values are listed below; ranges are for sensitivity analysis.

| Technology | Central value | Range |
|---|---|---|
| Hydrodynamic duct or fins | 3% | 2–8% |
| PBCF | 2% | 1–5% |
| Air lubrication | 5% | 3–13% (lower on container ships at high speed or with variable draught) |
| Rotor sail | 3–5% per rotor on favourable routes | 1–12% |

- Only use these where vessel-specific fuel data is unavailable. If primary fuel data exists, ESD effects are already embedded.
- Engine type matters most for small vessels and ro-pax, which are four-stroke dominated, and for legacy steam-turbine LNG carriers. Steam turbine SFC (about 340 g/kWh) is roughly double a two-stroke's, a major driver of intra-segment LNG carrier spread.

### Gaps
- No independent, fleet-wide meta-analysis of measured (ISO 19030-style) ESD savings was retrieved.
- No quantitative MAN figure for SFOC savings from derating (g/kWh per % derating) was extracted.
- No DNV Maritime Forecast 2025 ESD cost/savings table was retrieved.

---

## 5. Regulatory metrics capturing design efficiency: EEDI, EEXI, CII

### Takeaway
- **EEDI** (new ships, from 2013) and **EEXI** (existing ships, from 2023) are design metrics: g CO2 per capacity-nm at reference speed and 75% MCR. Their required values are set by reduction factors below reference lines built from 1999–2008 ships.
- **CII** (from 2023) is an operational AER-type metric, rated A–E. The required reduction rises to 21.5% below 2019 by 2030.
- Class and industry analyses show CII ratings are dominated by operations (idle time, voyage length), not design. In 2022, 39% of 5,622 bulk carriers would have rated D/E, with smaller segments worst.

### Cited Findings
- **EEDI reference lines** (Reference = a × b^−c, where b = DWT) — [ClassNK EEXI outline](https://www.classnk.or.jp/hp/pdf/activities/statutory/eexi/eexi_rev3e.pdf); [MEPC.231(65)](https://wwwcdn.imo.org/localresources/en/KnowledgeCentre/IndexofIMOResolutions/MEPCDocuments/MEPC.231(65).pdf):
  - Bulk: a = 961.79, c = 0.477; for EEXI, DWT is capped at 279,000
  - Tanker: a = 1218.80, c = 0.488
  - Container: a = 174.22, c = 0.201
- The attained EEDI calculation method is set out in [MEPC.364(79) 2022 Guidelines](https://wwwcdn.imo.org/localresources/en/KnowledgeCentre/IndexofIMOResolutions/MEPCDocuments/MEPC.364(79).pdf)
- **EEDI phases.**
  - Bulk carriers ≥20,000 dwt: Phase 0/1/2/3 = 0/10/20/30% below the reference line — [IMO TTT Module 2](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Air%20pollution/M2%20Energy%20Efficiency%20Regulations%20-%20IMO%20TTT%20course%20presentation%20final1.pdf); [MAN ES bulk propulsion trends](https://man-es.com/docs/default-source/marine/tools/propulsion-trends-in-bulk-carriers.pdf)
  - Phase 3 was brought forward from 2025 to 2022 for container ships and some other types — [ICCT](https://theicct.org/turning-the-ship-slowly-progress-at-imo-on-new-ship-efficiency-and-black-carbon/)
  - Phase 3 containership reductions are tiered by size: 50% for ≥200k dwt, down to 30% for 15–40k dwt — [Safety4Sea MEPC 74 overview](https://safety4sea.com/overview-of-mepc-74-outcome/)
- **EEXI required reduction factors** (vs EEDI reference line; in force 2023) — [ABS EEXI Regulatory Debrief](https://ww2.eagle.org/content/dam/eagle/advisories-and-debriefs/regulatory-debrief-energy-efficiency-existing-ship-index.pdf):
  - Bulk: ≥200k dwt 15%; 20–200k 20%; 10–20k 0–20% (interpolated)
  - Tanker: ≥200k 15%; 20–200k 20%; 4–20k 0–20%
  - Gas carrier: ≥15k 30%; 10–15k 20%
  - Containership: ≥200k 50%; 120–200k 45%; 80–120k 35%; 40–80k 30%; 15–40k 20%; 10–15k 0–20%
  - General cargo: ≥15k 30%
  - Refrigerated cargo: ≥5k 15%
  - LNG carrier: ≥10k 30%
  - Ro-ro vehicle carrier: ≥10k 15%
  - Ro-ro cargo: ≥2k 5%
  - Ro-pax: ≥1k dwt 5%
  - Cruise (non-conventional propulsion): ≥85k GT 30%
- **EEDI performance of newbuilds.**
  - Of bulk carriers built 2013–2017, fewer than 1% met Phase III targets at the time (older data) — [T&E/CE Delft statistical analysis](https://uploads.transportenvironment.org/production/files/Statistical20analysis20of20the20energy20efficiency20performance20EEDI20of20new20ships.pdf)
  - A 2025 machine-learning forecast suggests container ships are on track to meet or exceed Phase 3, while bulkers and tankers may fall short without further improvements — [Ocean & Coastal Management 2025](https://www.sciencedirect.com/science/article/abs/pii/S0964569125003722)
  - Some LNG-fuelled ship types would not meet Phase 3, whereas methanol ships would just comply — [ICCT 2022 working paper](https://theicct.org/wp-content/uploads/2022/10/EEDI_wp_final.pdf)
- **CII.**
  - CII is the attained AER (g CO2/dwt-nm; GT-based for cruise and ro-pax), compared against reference lines in [MEPC.339(76)](https://wwwcdn.imo.org/localresources/en/KnowledgeCentre/IndexofIMOResolutions/MEPCDocuments/MEPC.339(76).pdf). Ratings follow [MEPC.354(78)](https://wwwcdn.imo.org/localresources/en/KnowledgeCentre/IndexofIMOResolutions/MEPCDocuments/MEPC.354(78).pdf).
  - Rating boundaries target a 15% A / 20% B / 30% C / 20% D / 15% E distribution — [MEPC 82/INF.46 (Liberia/ICS)](https://www.ics-shipping.org/wp-content/uploads/2024/08/MEPC-82-INF.46-Study-on-the-revised-CII-reference-lines-excluding-ships-emissions-at-idle-times-Liberia-and-ICS.pdf)
  - MEPC 83 (April 2025) adopted MEPC.400(83), setting reduction factors vs 2019 of 13.625% (2027), 16.25% (2028), 18.875% (2029) and 21.5% (2030), a linear 2.625%/yr — [DNV](https://www.dnv.com/news/2025/imo-mepc-83-ghg-requirements-approved-taking-effect-from-2028/); [Türk Loydu MEPC 83 summary](https://www.turkloydu.org/media/vjtjx0v5/mepc83.pdf)
  - Correction factors (port waiting, short voyages) were deferred to phase-2 review (2026–2028) — [Türk Loydu](https://www.turkloydu.org/media/vjtjx0v5/mepc83.pdf)
- **CII outcomes (bulk carriers, 2022 verified IMO DCS data)**: Intercargo with ABS, BV and DNV analysed 5,622 ships — [MEPC 82/6/27 (Intercargo)](https://www.intercargo.org/wp-content/uploads/2024/09/MEPC-82-6-27-Rev.pdf)
  - Share rated D/E, by segment:
    - Handysize (<50k dwt): 47.2%
    - Supramax/Ultramax (50–65k): 52.3%
    - Panamax/Kamsarmax (65–90k): 21.9%
    - Minicape/Capesize (90–190k): 41.8%
    - Newcastlemax (190–220k): 26.1%
    - VLOC (>220k): 32.7%
    - Total: 39.3%
  - Average idle days for D- and E-rated ships:
    - Handysize: 198 (D) / 216 (E)
    - Supramax/Ultramax: 190 / 212
    - Panamax/Kamsarmax: 160 / 187
    - Minicapes/Capes: 144 / 162
    - Newcastlemax: 135 / 145
    - VLOC: 120 / 122
- Clarksons Research estimated that about one-third of vessels would be D or E rated if operational behaviour continued (earlier estimate, date not stated) — [Clarksons](https://www.clarksons.com/home/green-transition/what-is-eexi-and-cii/)

### Inferences
- EEDI and EEXI attained values are the best publicly available *design* proxy per vessel. They are also already size-normalised against the reference line, so "% below reference line" is a portable design-efficiency score. An engine could ingest attained EEXI (where disclosed via class or charter data) as a modifier on size-bin defaults. Because operations dominate realised intensity, that modifier should be damped (for example, partially weighted).
- CII ratings mix design and operations and are distorted by idle time (AER counts emissions in port with zero distance). They are a poor proxy for per-tonne-km freight intensity and should not be used directly as a vessel-design modifier.
- AER (per dwt-nm) also ignores actual payload. EEOI-type or ISO 14083 transport-activity-based metrics are needed for freight allocation.

### Gaps
- Official IMO aggregate 2023 and 2024 CII rating distributions by ship type (from DCS annual reports) were not retrieved.
- The exact current containership EEDI Phase 3 adopted text (MEPC.324(75)) and the CII rating d-vectors per ship type were not verified in this pass. They are needed if the engine computes ratings.

---

## 6. Intra-segment spread (same type and size)

### Takeaway
Within a single type and size bin, the 2018 interquartile range of operational EEOI is typically ±10–25% around the median for large deep-sea bulk, tanker and container ships. That is roughly 1.3–1.4× between the 25th and 75th percentiles, rising to about 1.6× for MR tankers and to more than 2× for small tankers, ro-ro and ro-pax. Full min-max ranges in EU MRV data can be 4–5×. Ships' own year-on-year fluctuation is about ±10–20%. This spread is comparable to, or larger than, the vintage and ESD effects, which argues for vessel-specific primary data wherever possible.

### Cited Findings
- IMO defines the "spread scale" as interquartile range ÷ median — [IMO 4th GHG Study, Table 61](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf):
  - 2018 EEOI spread scales:
    - Container ships: 0.21–0.33 for bins of 2,000 TEU and above
    - Bulk carriers: 0.25–0.31 for 35k+ dwt
    - Oil tankers: 0.33–0.53 for 20k+ dwt, and 1.2–2.0 below 20k dwt
    - Ro-pax: 0.7–1.8
    - Vehicle carriers: 0.30–0.64
  - Interquartile ranges (EEOI g/t-nm):
    - Container 8–12k TEU: 11.8–15.1
    - Bulk 60–100k dwt: 6.6–8.8
    - VLCC: 4.8–6.6
    - MR tanker (20–60k): 17.7–29.2
- "Spread scales in all metrics are generally larger for smaller ships whilst smaller for larger ships." The largest EEOI spreads are in oil tankers (0.4–2.0), followed by general cargo, bulk, gas and chemical tankers (about 0.3–0.8). AER spreads are smaller because AER is unaffected by payload variation — [IMO 4th GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Individual ships' annual EEOI fluctuation (interquartile) was about ±20% for oil tankers, ±15% for bulk carriers and ±10% for container ships (2013–2018). This is "possibly more scattered than estimated", because the model assumed static fouling and weather and relied on AIS draughts. The container figure may understate true variability — [IMO 4th GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- EU MRV data: "for an 80,000 DWT ship, the AER varies between 1.5 and 8.2 gCO2/tm against a range of 2.6 to 14.1 gCO2/tm for the EEOI". The range is "too wide to convey any meaningful message regarding energy efficiency" — [MDPI J. Mar. Sci. Eng. 2025, 13(8):1437](https://www.mdpi.com/2077-1312/13/8/1437)
- EU MRV sister ships: four Handymax sister ships of about 36,800 dwt under one operator (2018) showed annual variation of 22.3% of mean EEOI and 28.5% of mean ISPI — [MDPI Sustainability 2019, 11(18):5133](https://doi.org/10.3390/su11185133)
- ICS, MEPC 82/6/2: no correlation between good design and attained CII; operational profile dominant — [ICS](https://www.ics-shipping.org/submission/mepc-82-6-2-key-drivers-of-the-cii-rating-system/)
- MRV vs IMO DCS consistency: MRV values average about 1.4% lower in AER and fuel intensity; the differences are negligible (Cohen's d < 0.025) — [MDPI Applied Sciences 2026, 16(6):2911](https://www.mdpi.com/2076-3417/16/6/2911)
- 2011 data: the container fleet "shows a significant level of heterogeneity in its technical energy efficiency" within size and age categories — [UCL for ICCT 2013](https://theicct.org/wp-content/uploads/2021/06/UCL_ship_efficiency_forICCT_2013.pdf)
- **Poseidon Principles 2025** (6th edition, Dec 2025; uses AER per vessel vs IMO trajectories) — [Global Maritime Forum press release](https://globalmaritimeforum.org/press/global-shipping-finance-transparency-initiative-reveals-closer-alignment/); [Report PDF](https://www.poseidonprinciples.org/finance/wp-content/uploads/2025/11/Poseidon-Principles-Annual-Disclosure-Report-2025.pdf):
  - Average misalignment against the minimum trajectory narrowed from just over 19% to just under 12%
  - Against the striving trajectory, from 25% to just over 18%
  - Gains were attributed to efficiency improvements, retrofits, lower-emission fuels and newer dual-fuel ships

### Inferences
- For uncertainty quantification under ISO 14083, a size-bin default carries roughly ±15–25% (1σ-like) intra-segment uncertainty for large deep-sea bulk, tanker and container ships, and ±50% or more for small tankers, ro-ro and ro-pax. This can be derived from IMO quartiles: (UQ − LQ)/median ≈ 0.2–0.5.
- GLEC's +10% uplift on IMO medians places defaults near the upper-middle of the distribution. That is conservative by design, consistent with its "avoid underestimation" rationale.
- Because year-to-year variation for the *same* ship (±10–20%) is as large as many design effects, design attributes (vintage, ESDs) should only modify defaults by modest, evidence-backed amounts. Operational data (speed, utilisation, idle time) should take precedence when available.

### Gaps
- No ICCT (or other primary) study published 2023–2026 that quantifies intra-segment spread using the full EU MRV/THETIS dataset by type and size bin was found.
- The Poseidon Principles 2025 per-ship-type alignment figures could not be extracted (PDF text garbled in search snippets).
- No DNV, LR or ABS published distribution of attained EEXI relative to required EEXI by segment (that is, the design-efficiency spread of the existing fleet) was located.
