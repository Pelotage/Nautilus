# Ocean Freight GHG Drivers: Fuel Type, Engine Technology and Non-CO2 Emissions (Well-to-Wake)

Research date: 5 November 2026. Scope: global, with EU rules noted. Unless a note says otherwise, "own calc." means the arithmetic is mine, done on the cited inputs.

Note on sources: several primary PDFs were downloaded and read in full text: Fourth IMO GHG Study 2020, GLEC Framework v3.1, the ABS MEPC 84 brief, and the MMMCZCS LCA explainer figures. Where these PDFs gave the numbers, the citation names the document and page/table. Some other figures come from search-engine summaries of secondary pages, and those are flagged.

---

## 1. Global fleet fuel mix (2024–2026) and the IMO 2020 shift

### Takeaway
Fossil oil fuels still dominate. In 2024 HFO plus gas/diesel oil were about 92.5% of fuel mass. LNG was about 6.7% of reported fuel (14.9 Mt, much of it LNG carriers burning cargo), biofuels about 1.2 Mt, and methanol about 0.3%. After IMO 2020, the oil pool split into VLSFO (0.50% S), HSFO burned with scrubbers, and MGO. HSFO's share is rising again: it was 38.7% of Singapore 2025 sales. For an estimation engine, the default ocean fuel should be VLSFO/HFO (residual), with LNG as the main alternative-fuel case.

### Cited Findings
- IMO DCS 2024: ships ≥5,000 GT reported **223 million t of fuel** (211 Mt in 2023), from 29,690 ships. Fuel use was 5.7% higher than in 2023. — [IMO MEPC 84/6/1 (Secretariat report on DCS 2024)](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/MEPC%2084-6-1%20-%20Report%20of%20fuel%20oil%20consumption%20data%20submitted%20to%20the%20IMO%20Ship%20Fuel%20Oil%20Consumption%20Databas...%20(Secretariat)%5B1%5D.pdf) (figures via search summary)
- **LNG used in 2024: 14.9 Mt** (12.9 Mt in 2023), or **6.7%** of reported fuel. **Biofuels: 1.2 Mt** in 2024 (≈0.39 Mt in 2023), reported under "other". — [IMO Secretariat, Future Fuels & Technology seminar presentation, May 2026](https://futurefuels.imo.org/wp-content/uploads/2026/05/Low-res-01.-Secretariat-FFT-methane-based-fuels-Seminar-presentation.pdf) (via search summary)
- HFO plus gas/diesel oil ≈ **92.5% of fuel mass in 2024**, down from 95% in 2019. Methanol's share rose from 0.11% (2019) to **0.34% (2024)**. "Alternative fuels" totalled ~16.7 Mt, or 8.7% of energy demand (this figure includes LNG). — [Drewry, "IMO DCS 2024: A reality check for shipping"](https://www.drewry.co.uk/maritime-research-opinion-browser/imo-dcs-2024-a-reality-check-for-shipping) (secondary analysis; no official HFO/VLSFO/MGO split found)
- Singapore, the largest bunker port, set a record of **56.2 Mt in 2025**. **HSFO was 21.73 Mt (38.7% of sales, up from 37% in 2024)**, and VLSFO fell year on year. Bio-blends were ~969 kt of VLSFO-bio (typically B24) plus ~374 kt of HSFO-bio, ~1.38 Mt of biofuel bunkers in total, and B100 only ~26 kt. LNG was 571.4 kt (+23.1%) and methanol 3,013 t. — [Ship & Bunker, Singapore 2025 annual sales](https://shipandbunker.com/news/apac/456201-analysis-singapore-annual-bunker-sales-reach-new-record-high-in-2025); [ENGINE, Singapore bio/LNG records 2025](https://engine.online/news/singapores-bio-bunker-and-lng-sales-hit-record-highs-in-2025-7630)
- Ship & Bunker's coverage in mid-2026 says Singapore has reported no methanol bunker sales since February 2026. — [Ship & Bunker (June 2026 coverage)](https://shipandbunker.com/news/apac/241396-analysis-singapore-june-bunker-sales-up-17-on-year-as-hsfo-sales-jump)
- Orderbook (DNV AFI), full year 2025: there were **188 LNG-fuelled ship orders**, and methanol orders fell to **61, from 149 in 2024**. Alternative-fuel ships kept a **38% share of ordered gross tonnage**, while total newbuild orders fell to 2,403 from 4,405. — [gCaptain on DNV AFI 2025](https://gcaptain.com/alternative-fuel-vessel-orders-slow-in-2025-despite-strong-lng-demand/). In January–November 2025, LNG was ~67% of alternative-fuel orders and methanol ~20% (32% in 2024). — [Shipping Telegraph on DNV AFI](https://shippingtelegraph.com/lng-amp-amp-lpg-news/alternative-fuel-vessel-orders-saw-a-decline-in-first-11-months-of-2025/)
- One report counts **1,421 confirmed LNG-powered ships** and **437 methanol-fuelled vessels**, operating plus on order. — [Marine Link](https://www.marinelink.com/news/alternative-fuel-vessels-orders-continue-527506) (secondary; date basis unclear)
- Arctic: an HFO ban already applies under MARPOL Annex VI. MEPC 84 discussed "polar fuels" for black carbon in the context of the "existing ... Arctic HFO ban". — [ABS MEPC 84 Brief, 1 May 2026](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2026/ABS-MEPC-84-Brief.pdf)

### Inferences
- Treat "HFO" in emission factor tables as two products: VLSFO (≤0.50% S, used in most ships without scrubbers) and HSFO (scrubber ships). GLEC v3.1 gives them different WTT values (see §2).
- LNG's 6.7% share is overstated for container and bulk freight. A large part is LNG carriers burning boil-off cargo, so LNG for liner and bulk trades is a smaller but fast-growing slice. Inference from the gap between the IMO figure (14.9 Mt) and an industry estimate of ~2.7 Mt excluding LNG carriers, which appeared in search results without a verifiable primary source.
- The VLSFO bio-blend volumes (B24, B30) matter for the engine. Blends should be modelled as mass-weighted mixes of fossil and bio factors, not as a single fuel.

### Gaps
- No official 2024/2025 tonnage split of HFO vs VLSFO vs MGO in the IMO DCS. The DCS reports by ISO 8217 class (HFO, LFO, MDO/MGO), not by sulphur content.
- I did not verify the share of the fleet with scrubbers (commonly cited at ~5,000+ ships) against a primary source in this session.
- DNV Maritime Forecast to 2050 (2025 edition): I could not retrieve its fuel-mix projections.

---

## 2. Tank-to-wake carbon factors (Cf), WTT factors and WtW CO2e by fuel

### Takeaway
The CO2 conversion factors are the same across IMO, FuelEU and GLEC: HFO 3.114, LFO 3.151, MDO/MGO 3.206, LNG 2.750, methanol 1.375 t CO2/t fuel. WtW totals differ mainly because of three choices:
- the WTT value (FuelEU uses 13.5 g/MJ for HFO, IMO 2024 LCA 16.8);
- the GWP set (FuelEU AR4, IMO AR5, GLEC v3.1 AR6);
- the methane-slip value for LNG.

Fossil residual oil lands at about **91–96 gCO2e/MJ WtW** (≈3.7–3.9 kgCO2e/kg).

### Cited Findings
**IMO / MMMCZCS (2024 IMO LCA Guidelines, MEPC.391(81), Appendix 2):**
- HFO (0.10 < S ≤ 0.50%, i.e. VLSFO): LCV **0.0402 MJ/g**, WTT **16.8 gCO2e/MJ**, Cf CO2 **3.114**, Cf CH4 **0.00005**, Cf N2O **0.00018** g/g fuel. GWP100 (AR5): CO2 1, CH4 28, N2O 265. Result: TtW = 3.16 gCO2e/g fuel = **78.68 gCO2e/MJ**, and WtW = **95.48 gCO2e/MJ**. — [MMMCZCS Countdown NZF #3 LCA figures (Oct 2025)](https://www.zerocarbonshipping.com/files/countdown-nzf-3_lca-guidelines_figures.pdf)
- The TtW formula in the LCA Guidelines is: GHG_TtW = (1 − (Cslip + Cfug)/100) × (GWP_CO2·Cf_CO2 + GWP_CH4·Cf_CH4 + GWP_N2O·Cf_N2O) + (Cslip + Cfug)/100 × Csfx × GWP_fuel − (carbon-capture terms). — [MMMCZCS figures](https://www.zerocarbonshipping.com/files/countdown-nzf-3_lca-guidelines_figures.pdf)
- GWP basis: the LCA Guidelines use AR5 GWP100. A GWP20 calculation "may be provided for comparison". — [ICS submission ISWG-GHG 20/3/3](https://www.ics-shipping.org/wp-content/uploads/2025/09/ISWG-GHG-20-3-3-Amendments-to-the-2024-LCA-Guidelines-and-implementation-of-the-IMO-Net-Zero-Framework-pro.-ICS-SIGTTO-CLIA-IHMA-a.pdf) (via search summary)
- Status: the Committee agreed that the Appendix 2 default values "should not be considered as formally approved", because the sources and methodology were not transparent. The 2024 Guidelines take the upper value among candidate values as the default. — [ICS et al., ISWG-GHG 20/3/3](https://www.ics-shipping.org/wp-content/uploads/2025/09/ISWG-GHG-20-3-3-Amendments-to-the-2024-LCA-Guidelines-and-implementation-of-the-IMO-Net-Zero-Framework-pro.-ICS-SIGTTO-CLIA-IHMA-a.pdf) (via search summary)
- MEPC 84 (27 April–1 May 2026) did **not** finalize default WTT factors. It endorsed definitions of "representativeness" and "conservativeness", and asked GESAMP-LCA WG to develop default WTT factors for fossil pathways and report to **MEPC 85**. Avoided emissions, actual fossil WTT values and methane-slip corrections were left for further work. It also agreed to add new fuel pathway codes to Appendix 1 of the draft revised LCA Guidelines. — [ABS MEPC 84 Brief](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2026/ABS-MEPC-84-Brief.pdf)
- Planned default-factor approval sets: MEPC 84 → MEPC 85 (Nov/Dec 2026) → MEPC 86 → MEPC 87 → MEPC 88 (2028), as five successive sets. — [MMMCZCS figures, Fig. 3 (adapted from MEPC ES 2/3)](https://www.zerocarbonshipping.com/files/countdown-nzf-3_lca-guidelines_figures.pdf)

**EU FuelEU Maritime (Reg. (EU) 2023/1805, Annex II) defaults:**

| Fuel | Cf CO2 | Cf CH4 | Cf N2O | LCV (MJ/g) | WTT (gCO2e/MJ) | TtW CO2e (g/g, AR4) |
|---|---|---|---|---|---|---|
| HFO | 3.114 | 0.00005 | 0.00018 | 0.0405 | 13.5 | 3.1689 |
| LFO | 3.151 | 0.00005 | 0.00018 | 0.041 | 13.2 | 3.2059 |
| MDO/MGO | 3.206 | 0.00005 | 0.00018 | 0.0427 | 14.4 | 3.2609 |
| LNG | 2.750 | 0 (+ slip) | 0.00011 | 0.0491 | 18.5 | 2.7828 (excl. slip) |

— [Veson IMOS FuelEU calculator (reproduces Annex II)](https://help.veson.com/imos/imos-fueleu-maritime-calculator); HFO WTT 13.5, LCV 0.0405 also in [Commission annex to COM(2021)562](https://eumonitor.eu/9353000/1/j4nvirkkkr58fyw_j9vvik7m1c3gyxp/vlkimqggznzr)
- The FuelEU TtW CO2e values above use AR4 GWPs (CH4 25, N2O 298). Check: 3.114 + 0.00005×25 + 0.00018×298 = 3.1689 (own calc.). — [Veson](https://help.veson.com/imos/imos-fueleu-maritime-calculator)

**GLEC Framework v3.1 (Module 1, Table "Marine Fuel Emission Factors", pp. 84–85; AR6 GWP100; source mostly "IMO MEPC 81" plus FuelEU/RED II/ifeu 2024):**

| Energy carrier | LCV MJ/kg | TTW gCO2e/MJ | WTW gCO2e/MJ | TTW kgCO2e/kg | WTW kgCO2e/kg |
|---|---|---|---|---|---|
| HFO (VLSFO) | 40.2 | 78.7 | 95.5 | 3.16 | 3.84 |
| HFO (HSHFO) | 40.2 | 78.7 | 92.8 | 3.16 | 3.73 |
| LFO (ULSFO / VLSFO) | 41.2 | 77.7 | 90.9 | 3.20 | 3.75 |
| MDO/MGO (ULSFO) | 42.7 | 76.3 | 94.0 | 3.26 | 4.01 |
| MDO/MGO (VLSFO) | 42.7 | 76.3 | 90.7 | 3.26 | 3.87 |
| LPG propane / butane | 46.3 | 65.9 / 66.5 | 73.7 / 74.3 | 3.05 / 3.08 | 3.41 / 3.44 |
| LNG – Otto DF medium speed | 48.0 | 77.6 | 96.1 | 3.73 | 4.61 |
| LNG – Otto DF slow speed | 48.0 | 67.5 | 86.0 | 3.24 | 4.13 |
| LNG – Diesel (HPDF) | 48.0 | 58.8 | 77.3 | 2.82 | 3.71 |
| LNG – LBSI | 48.0 | 72.6 | 91.1 | 3.48 | 4.37 |
| LNG – steam turbine/boiler | 48.0 | 58.0 | 76.5 | 2.78 | 3.67 |
| Bio-LNG (Otto MS / Otto SS / Diesel / LBSI / steam) | 50.0 | 19.6 / 9.8 / 1.4 / 14.7 / 0.7 | 48.5 / 38.7 / 30.3 / 43.6 / 29.6 | — | 2.43 / 1.94 / 1.52 / 2.18 / 1.48 |
| Biodiesel (FAME) | 37.2 | 1.4 | 22.2 | 0.05 | 0.82 |
| HVO | 44.0 | 1.2 | 16.1 | 0.05 | 0.71 |
| Hydrogen (from natural gas) | 120 | 0.0 | 132.0 | 0.00 | 15.84 |
| Ammonia (from natural gas) | 18.6 | 0.0 | 121.0 | 0.00 | 2.25 |
| Methanol (from natural gas) | 19.9 | 68.3 | 100.6 | 1.36 | 2.00 |
| Bio-methanol | 19.9 | 0.2 | 16.4 | 0.00 | 0.33 |
| Bio-ethanol | 26.8 | 0.1 | 48.0 | 0.00 | 1.29 |

Non-CO2 TTW (gCO2e/MJ): oil fuels 1.19–1.26; LNG Otto MS 20.33, Otto SS 10.20, Diesel 1.47, LBSI 15.26, steam 0.68. — [GLEC Framework v3.1, Smart Freight Centre](https://www.smartfreightcentre.org/en/our-programs/emissions-accounting/global-logistics-emissions-council/) (values read from the v3.1 PDF, Module 1 pp. 84–85). The VLSFO WtW of 3.84 kgCO2e/kg and WTT of 0.68 kgCO2e/kg are corroborated by [Climatiq GLEC v3.1 listing](https://www.climatiq.io/data/emission-factor/b59d15e4-943b-4ed4-9c5c-8ea20a7d8334).

- GLEC v3.1 notes on that table:
  - It uses **AR6 GWP100**. ISO 14083 Annex K is based on **AR5**.
  - WTT values from ecoinvent 3.9.1 are "significantly higher, in some cases up to 50%" for fossil fuels, because of newly identified methane venting upstream.
  - LNG and bio-LNG values for medium-speed Otto engines are higher than in FuelEU, "as the latest IMO value is higher".
  - IMO and FuelEU lack complete factors for non-fossil H2 and ammonia.
  
  — [GLEC Framework v3.1](https://www.smartfreightcentre.org/en/our-programs/emissions-accounting/global-logistics-emissions-council/)
- Conflict: a GLEC **v3.2 (2025)** listing gives MDO/MGO/VLSFO WTT **0.61 kgCO2e/kg**, versus 0.68 in v3.1. It also lists TTW for MDO/MGO/VLSFO as 0.0763 kgCO2e/MJ. — [Climatiq GLEC v3.2 listing](https://www.climatiq.io/data/emission-factor/ef137b3f-d626-402b-93b5-a50acfb3c2e0) (secondary)
- ICCT estimated the WTT of VLSFO as an **80/20 blend of MGO and HFO**. — [IMO MEPC 78/INF.25 WtW CO2e calculation](https://www.inuitcircumpolar.com/wp-content/uploads/MEPC-78-INF.25-Calculating-Well-to-Wake-carbon-dioxide-equivalent-emissions.pdf) (via search summary)

### Inferences
- Implied WTT values in GLEC v3.1 (own calc., WTW minus TTW):
  - VLSFO 16.8 g/MJ, which matches the IMO 2024 LCA default exactly;
  - HSHFO 14.1;
  - MGO (ULSFO) 17.7, MGO (VLSFO) 14.4;
  - LNG 18.5, which matches FuelEU.
- FuelEU HFO WtW (own calc., AR4): 3.1689/0.0405 = 78.2 TtW + 13.5 WTT = **≈91.7 gCO2e/MJ**. IMO 2024 LCA (AR5) gives 95.5. That is a spread of ~4% for the same fuel, set only by which framework is chosen. The engine should store the framework/version and the GWP set with every factor.
- For an ISO 14083 engine, GLEC v3.1 is the most complete single table that splits WTT and TTW per kg and per MJ by engine type. FuelEU Annex II is the legal reference for EU-scope reporting.

### Gaps
- I did not access the ISO 14083:2023 Annex K table of default values (paywalled). I could not confirm its exact values; it is AR5-based per GLEC.
- MEPC.376(80), the 2023 LCA Guidelines, was superseded by MEPC.391(81) in 2024. I did not retrieve the full Appendix 2 table, which also covers methanol, ammonia and H2 pathways.
- I did not access the official text of FuelEU Annex II for methanol, ammonia, H2 or LPG rows. GLEC v3.1 cites "Fuel.EU Maritime amended" for grey ammonia 121 and grey H2 132 gCO2e/MJ.

---

## 3. Methane slip by LNG engine type; GWP100 vs GWP20

### Takeaway
Engine technology is the biggest single choice in LNG's footprint. Methane slip varies more than tenfold:
- high-pressure Diesel-cycle 2-stroke (e.g. MAN ME-GI): ~0.15–0.2% of fuel;
- low-pressure Otto 2-stroke (e.g. WinGD X-DF): 1.7% default;
- low-pressure Otto 4-stroke: 3.1–3.5% default, but **6.4% measured in real-world plumes** (ICCT FUMES 2024).

Under GWP100, LNG in an LPDF 4-stroke is roughly equal to or worse than VLSFO on a WtW basis. Under GWP20, LNG is worse than oil for every Otto engine.

### Cited Findings
- **FuelEU Annex II default Cslip (% of fuel mass):**
  - LNG Otto DF medium speed **3.1%**
  - LNG Otto DF slow speed **1.7%**
  - LNG Diesel DF slow speed **0.2%**
  - LBSI **2.6%**
  
  — [ABS regulatory news, EC guidelines on actual methane slip factors (Dec 2025)](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2025/RN%20-%20European%20Commission%20Guidelines%20-%20Actual%20Methane%20Slip%20Factors%20-%2019Dec.pdf); [ShipUniverse](https://www.shipuniverse.com/tech/fueleu-methane-slip-measurement-roi-when-actual-engine-data-beats-default-factors/)
- **IMO 2024 LCA Guidelines default Cslip:**
  - LNG Otto DF medium speed **3.5%**
  - LNG Otto DF slow speed **1.7%**
  - LNG Diesel DF slow speed **0.15%**
  
  ABS notes defaults "may significantly overstate emissions" for some LP engine technologies. — [ABS, CH4 and N2O emissions measurement and reporting](https://ww2.eagle.org/en/rules-and-resources/regulatory-updates/ch4-and-n2o-emissions-measurement-and-reporting.html) (via search summary)
- **Fourth IMO GHG Study CH4 energy-based factors** (from Pavlenko et al. 2020, E2/E3 cycle):
  - LNG-Otto SS **2.5 g/kWh**
  - LNG-Otto MS **5.5 g/kWh**
  - LBSI **4.1 g/kWh**
  - LNG-Diesel **0.20 g/kWh**
  - steam turbine 0.002 g/kWh
  
  A low-load adjustment applies below 20% MCR. — [Fourth IMO GHG Study 2020, §2.2 (p. 76) and p. 110](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Methane emissions from international shipping rose **151–155%** between 2012 and 2018, while LNG use grew only 28–30%. The cause was the shift from steam turbines to dual-fuel engines, mainly low-pressure Otto. — [Fourth IMO GHG Study 2020, p. 110](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **ICCT FUMES (Jan 2024)**:
  - 45 plumes from 34 ships in Europe and Australia were measured.
  - **18 ships with LPDF 4-stroke engines averaged 6.4% slip**, against EU 3.1% and IMO 3.5%.
  - The authors recommend raising the LPDF 4-stroke assumption to **at least 6%**.
  - Onboard tests on the ferry *Aurora Botnia* (modern LPDF 4-stroke) found slip **below** the defaults, but substantial at low load.
  - LNG carriers emit **24–40 kg/h of fugitive methane** during unloading, including ~8 kg/h of engine slip.
  
  — [ICCT press release (Jan 2024)](https://theicct.org/pr-real-world-methane-emissions-from-lng-fueled-ships-are-higher-than-current-regulations-assume-new-study-finds-jan24/); [FUMES report (NABU mirror)](https://www.nabu.de/imperia/md/content/nabude/verkehr/240124-icct-fumes-report.pdf); [TNO](https://www.tno.nl/en/newsroom/2024/01/real-world-methane-emissions-ships-lng/) (via search summaries; the ICCT PDF returned 403)
- FUMES 2-stroke plume data:
  - LPDF 2-stroke main engines with LPDF 4-stroke auxiliaries averaged **2.50% slip across all loads**, and **1.58% above 10% load**.
  - HPDF 2-stroke reached **2.69% at 36% load**, from very few readings (low robustness).
  
  — [Seatrade Maritime](https://www.seatrade-maritime.com/alternative-fuels/climate-ngos-call-for-regulators-to-rethink-lng-emissions-rules) (secondary; flagged as less robust)
- FUMES 2 (ongoing) will measure onboard slip on at least 5 engines, focusing on 2-strokes, plus fugitive emissions over 5 voyages and 20+ cargo operations by drone. — [Infomarine](https://infomarine.net/insight/53-ship-management/1452-international-research-consortium-launches-fumes-2-to-further-quantify-methane-emissions-from-lng-shipping.html). I found no published FUMES 2 results.
- Measured values below the defaults:
  - DNV cites slow-speed LNG Otto engines at **≈0.7%**, versus the 1.7% default.
  - The GREEN RAY project measured a medium-speed engine at **1.1%**, and <1.4% at all load points, versus the 3.1% default.
  
  — [DNV, EU guideline on actual methane slip (2025)](https://www.dnv.com/news/2025/eu-guideline-for-reporting-and-verifying-actual-methane-slip-for-fueleu-and-eu-mrvets/); [CORDIS GREEN RAY](https://cordis.europa.eu/project/id/101056642/reporting/fr)
- The European Commission's interim guideline lets companies use certified actual Cslip values instead of defaults for FuelEU and EU MRV/ETS. — [DNV](https://www.dnv.com/news/2025/eu-guideline-for-reporting-and-verifying-actual-methane-slip-for-fueleu-and-eu-mrvets/); [ABS](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2025/RN%20-%20European%20Commission%20Guidelines%20-%20Actual%20Methane%20Slip%20Factors%20-%2019Dec.pdf)
- MEPC 84 IMO actions on actual CH4 and N2O values:
  - Adopted **MEPC.415(84)**, the Engine Load Monitoring Guidelines, and **MEPC.416(84)**, the CEMS Guidelines.
  - Amended the test-bed and onboard measurement guidelines, MEPC.402(83), aligning them with ISO 8178-4:2020.
  - Clarified that crankcase emissions should be included where Cslip is reported.
  - Requires Cslip-CH4 to be corrected for fuel gas composition.
  - Allows actual TtW CH4 and N2O values on a **voluntary** basis.
  
  — [ABS MEPC 84 Brief](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2026/ABS-MEPC-84-Brief.pdf)

### Inferences
- **Worked LNG examples** (own calc., FuelEU inputs: Cf 2.750, N2O 0.00011, LCV 0.0491 MJ/g, WTT 18.5; CH4 GWP100 = 28 (AR5), N2O 265; formula from §2). Each result is TtW + WTT = WtW in gCO2e/MJ:
  - HPDF 2-stroke, 0.2% slip: 2.83 g/g → 57.6 + 18.5 = **≈76 gCO2e/MJ** (−17% vs FuelEU HFO ≈91.7). Pilot fuel is excluded and would add a little.
  - LPDF 2-stroke, 1.7% slip: 3.21 g/g → 65.3 + 18.5 = **≈84**.
  - LPDF 4-stroke, 3.1% slip: 3.56 g/g → 72.6 + 18.5 = **≈91** (about the same as HFO).
  - LPDF 4-stroke, 6.4% slip (FUMES): 4.40 g/g → 89.5 + 18.5 = **≈108** (+18% vs HFO).
- **GWP20 sensitivity** (own calc., CH4 GWP20 ≈ 84 under AR5, TtW only; WTT methane would also rise): 3.1% slip gives ≈108 g/MJ TtW, and 6.4% gives ≈163 g/MJ TtW, versus ~78 for HFO. ISO 14083, GLEC, IMO and FuelEU all report GWP100. The engine could offer a GWP20 sensitivity flag, but the default should be GWP100.
- Engine design implication: default LNG factors should be keyed by engine family:
  - MAN ME-GI / ME-GA → HPDF vs LP Otto 2-stroke;
  - WinGD X-DF → LP Otto 2-stroke;
  - Wärtsilä/MAN 4-stroke DF → LP Otto medium speed;
  - LNG carrier steam turbines.
  
  Most large container ships ordered since ~2020 with LNG use 2-stroke main engines, either ME-GI or X-DF. Inference; I did not quantify the fleet split.
- GLEC v3.1 LNG TTW values are 77.6 (Otto MS), 67.5 (Otto SS), 58.8 (Diesel) gCO2e/MJ. These are close to the FuelEU-based calculations above with AR6 GWP, so GLEC v3.1 can be used directly as the default table.

### Gaps
- No published FUMES 2 two-stroke results were found as of November 2026.
- I could not open the ICCT FUMES report directly (HTTP 403). The 6.4% figure is consistent across ICCT, TNO and trade press.
- I found no source for engine-level slip as a function of load beyond qualitative statements ("substantial at low load").

---

## 4. N2O and black carbon: magnitudes, fuel and scrubber effects, Arctic, and treatment in ISO 14083/GLEC

### Takeaway
- **N2O** is about 1.4–1.5% of shipping CO2e from oil fuels. It is included in all WtW frameworks.
- **Black carbon (BC)** is not a Kyoto GHG. If converted at GWP100 = 900, it adds about **7% to shipping's CO2e** (about 100 kt BC in 2018).
- ISO 14083 includes BC only in an optional, informative annex, through the GLEC/CCAC Black Carbon Methodology. Distillate fuels cut BC by roughly half compared with residual fuels. The effect of VLSFO is disputed.

### Cited Findings
- 2018 voyage-based international shipping CO2e shares were CO2 **98.03%**, CH4 **0.52%**, N2O **1.45%**. Including BC at GWP100 = 900, the shares become CO2 91.32%, CH4 0.48%, N2O 1.35%, **BC 6.84%**; vessel-based gives BC 7.08%. Total BC rose from 89 kt (2012) to **100 kt (2018)**, +11.6%. — [Fourth IMO GHG Study 2020, p. 111](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Total shipping GHG was **1,076 Mt CO2e in 2018**, of which 1,056 Mt was CO2, or 2.89% of global anthropogenic emissions. — [Fourth IMO GHG Study 2020, Executive summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Fourth IMO GHG Study N2O factors:
  - MDO, diesel-cycle engines: **0.03 g/kWh**; turbines and boilers 0.04 g/kWh.
  - LNG Otto/LBSI/auxiliaries/turbines: **0.02 g/kWh**; LNG-Diesel 0.03 g/kWh.
  - Methanol: 10% of the oil value.
  
  BC fuel-based factors (ICCT; Comer et al. 2017, Olmer et al. 2017) vary by residual vs distillate fuel, 2-stroke vs 4-stroke, and engine load, and include loads below 20% MCR. — [Fourth IMO GHG Study 2020, pp. 76–77](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Default N2O factor for oil fuels (IMO/FuelEU): **0.00018 g N2O/g fuel**; for LNG 0.00011. — [MMMCZCS figures](https://www.zerocarbonshipping.com/files/countdown-nzf-3_lca-guidelines_figures.pdf); [Veson/FuelEU](https://help.veson.com/imos/imos-fueleu-maritime-calculator)
- A field-measured BC emission factor across 71 vessels (135 plumes) gave a geometric mean of **0.31 ± 0.31 g BC/kg fuel**. — [ACP 14, 1881 (2014)](https://opac.geologie.ac.at/ais312/dokumente/copernicus.org/acp-14-1881-2014.pdf). TNO found MGO "approx. half" the BC of HFO/MDO, with fuel quality mattering more than sulphur content. It also cited 0.35 g/kg fuel (2014 Polar study), and found slow-speed engines emit less BC than medium-speed and older engines more. — [TNO/ICCT workshop, Hulskotte](https://theicct.org/wp-content/uploads/2016/09/15-Evolution-of-Black-Carbon-Emissions-in-European-Seas-Jan-Hulskotte-TNO-Netherlands.pdf)
- Effect of VLSFO on BC is contested:
  - A German/Finnish-funded study with participation from DNV GL and MAN suggested that switching from HFO to blended VLSFO could raise BC by **up to 85%**.
  - Industry argued VLSFO is more paraffinic.
  
  — [Arctic Today / Nunatsiaq](https://nunatsiaq.com/stories/article/a-new-study-finds-imos-low-sulphur-fuel-mandate-actually-boosts-dangerous-black-carbon-emissions-in-the-arctic/); [VPS on the VLSFO BC debate](https://www.vpsveritas.com/knowledgecentre/articles/vlsfos-black-carbon-debate) (industry view)
- Distillate switch: ICCT says switching from residual fuel (HSFO or VLSFO) to distillate (e.g. LSMGO) can cut BC by **50–80%**. Scrubbers on residual-fuel ships were reported to cut BC by about **30%**. — [ICCT, "IMO agrees that we can control black carbon"](https://theicct.org/imo-agrees-that-we-can-control-black-carbon-emissions-from-ships-but-will-we/) (via search summary; I could not tie the scrubber 30% figure firmly to a primary source)
- Arctic: in 2015, ships in the IMO Polar Code Arctic used 436 kt of fuel and emitted 193 t of BC. — [ICCT HFO in the Arctic (2017)](https://theicct.org/wp-content/uploads/2021/06/HFO-Arctic_ICCT_Report_01052017_vF.pdf)
- MEPC 84 extended Arctic BC work to **2027** and referred "polar fuels" to PPR 14. Member states disagree on whether a mandatory polar fuel standard should be developed. — [ABS MEPC 84 Brief](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2026/ABS-MEPC-84-Brief.pdf)
- **ISO 14083/GLEC treatment:** BC is covered by the separate "Black Carbon Methodology for the Logistics Sector" (SFC, CCAC, ICCT, US EPA SmartWay). It is "an optional ('informative') Annex to ISO 14083". The GHG list itself is aligned with ISO 14083, the GHG Protocol, SBTi and IPCC (Kyoto gases, CO2e). — [GLEC Framework v3.1, Introduction](https://www.smartfreightcentre.org/en/our-programs/emissions-accounting/global-logistics-emissions-council/)
- Ammonia: in WinGD X-DF-A single-cylinder full-load tests (2025), **ammonia slip was <10 ppm and N2O <3 ppm** without after-treatment, with pilot fuel ~5% at full load. MAN reports >90% CO2e reduction including pilot fuel. These are manufacturer data, not independently verified. — [WinGD press release](https://wingd.com/news-media/news/wingd-delivers-exceptional-results-in-full-load-x-df-a-ammonia-engine-test); [Ammonia Energy Association](https://ammoniaenergy.org/articles/emission-performance-of-ammonia-fueled-two-stroke-marine-engines)

### Inferences
- Cross-check (own calc.): the default N2O factor 0.00018 × 265 = 0.048 gCO2e/g fuel, or **1.5% of HFO TtW CO2e**. This matches the IMO inventory share of 1.45%. N2O is therefore small but not negligible, and should always be included.
- For ammonia, N2O is the key non-CO2 risk. One N2O molecule at GWP 265–273 per unit of fuel can cancel much of the benefit. The engine should hold an explicit N2O parameter for ammonia rather than assume zero TtW.
- Recommendation: report BC separately as an optional, non-additive output (g BC and optionally CO2e at GWP100 = 900), not inside the ISO 14083 CO2e total.

### Gaps
- I found no robust, peer-reviewed g/kg BC factor specific to VLSFO, or measured scrubber BC reduction values, in this session.
- I found no independent g/kWh N2O data for ammonia engines in service. The first ammonia-fuelled deep-sea vessels were due from mid-2025, but I did not confirm their delivery or measured data.

---

## 5. SFOC by engine type, load and age

### Takeaway
Base SFOC ranges from 175 g/kWh (modern slow-speed 2-stroke on HFO) to 195 g/kWh (high-speed), and is 20–30 g/kWh higher for engines built before 1983. The SFOC curve is roughly parabolic, with the minimum near ~80% MCR. At very low loads (slow steaming) SFOC rises by ~15–20%. That partly offsets the cubic power saving from going slower.

### Cited Findings
- **Fourth IMO GHG Study Table 19, SFCbase (g/kWh) by build year (≤1983 / 1984–2000 / 2001+):**
  - SSD: HFO 205 / 185 / **175**; MDO 190 / 175 / **165**; MeOH –/–/350
  - MSD: HFO 215 / 195 / **185**; MDO 200 / 185 / 175; MeOH –/–/370
  - HSD: HFO 225 / 205 / **195**; MDO 210 / 190 / 185
  - LNG-Otto DF medium speed: –/173/**156**
  - LNG-Otto DF slow speed: **148 LNG + 0.8 MDO pilot** (2001+)
  - LNG-Diesel DF: **135 LNG + 6.0 MDO pilot**
  - LBSI: 156
  - Gas turbines: HFO 305, MDO 300, LNG 203
  - Steam turbines/boilers: HFO 340, MDO 320, LNG 285
  - Auxiliary engines: HFO 225 / 205 / 195; MDO 210 / 190 / 185; LNG –/173/156
  - Energy densities used: HFO 40,200 kJ/kg, MDO 42,700, LNG 48,000, methanol 19,900.
  
  — [Fourth IMO GHG Study 2020, Table 19, pp. 70–71](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- The main-engine SFC varies "parabolically" with load. The empirical equation from the Third IMO GHG Study gives the most efficient point "at around 80% MCR". Electronically controlled engines tuned for slow steaming may have their optimum below 80%, but how common this is across the fleet is unknown. Gas and steam turbines, auxiliary engines and boilers are treated as load-independent. — [Fourth IMO GHG Study 2020, p. 71](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Engine generation effect: SFCbase for an SSD built after 2001 is 175 g/kWh, compared with 195 g/kWh in the older Cooper & Gustafsson test data, a ~10% generational improvement. — [Fourth IMO GHG Study 2020, p. 72](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- The UK DfT Maritime Emissions Model:
  - fits SFC as a function of rated engine speed, because efficiency "varies by as much as 10%" within a speed class;
  - treats part-load effects as "less significant within normal operating ranges";
  - assumes no future efficiency gain for HFO/MDO engines;
  - sets SFC for alternative-fuel engines built in 2023 at 30% above their 2060 SFC.
  
  — [UK DfT Maritime Emissions Model framework (Mar 2025)](https://assets.publishing.service.gov.uk/media/67e184a470323a45fe6a7030/dft-maritime-emissions-model-framework.pdf)

### Inferences
- The quadratic load-correction factor widely used from the Third IMO GHG Study is CF_L = 0.455·L² − 0.710·L + 1.280. It gives a minimum of ≈1.003 at L ≈ 0.78, ≈1.16 at 20% load and ≈1.21 at 10% load. These coefficients come from my own knowledge of the Third Study and fit the cited "≈80% MCR optimum". The equation was an image in the PDF and could not be extracted, so verify the coefficients against the Fourth Study's Equation (10) before coding them.
- Energy-equivalent check (own calc.):
  - LNG-Diesel: 135 g LNG × 48 MJ/kg + 6 g MDO × 42.7 MJ/kg ≈ 6.74 MJ/kWh.
  - SSD HFO: 175 × 40.2 ≈ 7.04 MJ/kWh.
  - So the HPDF engine is ~4% more energy-efficient.
  - LNG-Otto MS (156 × 48 = 7.49 MJ/kWh) is about 6% less efficient than SSD HFO.

### Gaps
- I did not retrieve current manufacturer SFOC data (MAN ME-C, WinGD X/X-DF, Wärtsilä 31/46DF). Modern 2-strokes are commonly quoted at ~155–170 g/kWh at ISO conditions, but this is unverified here.
- There is no quantitative source for in-service SFOC degradation (fouling, ageing) beyond build-year bands.

---

## 6. Scrubbers: CO2 penalty

### Takeaway
Running an exhaust gas cleaning system (EGCS) raises fuel use and CO2 by about **1–4%**, depending on the source. Most estimates sit around 1.5–3%, with open-loop systems at the lower end. Industry-commissioned LCAs argue that this is smaller than the extra refinery CO2 needed to make VLSFO, which is why GLEC gives HSHFO a lower WTT than VLSFO.

### Cited Findings
- CE Delft (commissioned by scrubber makers) puts the CO2 associated with EGCS operation at **1.5–3%**, including power consumption and manufacture. The same work says producing compliant low-sulphur fuel raises refinery CO2 by **1–25%**. — [Hydrocarbon Engineering on CE Delft study](https://www.hydrocarbonengineering.com/clean-fuels/13082019/use-of-heavy-fuel-oil-with-scrubbers-will-have-positive-effect-on-global-co2-emissions); [Alfa Laval blog](https://alfalaval.com/industries/marine-transportation/marine/marine-blog/study-shows-the-well-to-wake-co2-impact-of-sox-scrubbers-is-less-than-that-of-compliant-fuels/)
- The industry association EGCSA cites **≈1–2%** extra fuel/CO2. — [EGCSA](https://www.egcsa.com/the-facts-about-the-environmental-impact-of-exhaust-gas-cleaning-systems/)
- Carnival cites a published estimate of **≈3–4%** extra load, "typically higher for open-loop" systems. — [Maritime Executive on Carnival scrubber study](https://maritime-executive.com/article/carnival-scrubber-washwater-is-safe-for-the-environment)
- GLEC v3.1 WTW: HSHFO **92.8** vs VLSFO **95.5** gCO2e/MJ, with the same TTW of 78.7. — [GLEC v3.1](https://www.smartfreightcentre.org/en/our-programs/emissions-accounting/global-logistics-emissions-council/)

### Inferences
- Own calc.: a 2% scrubber fuel penalty on HSHFO gives 92.8 + 0.02 × 78.7 ≈ 94.4 gCO2e/MJ-equivalent, still slightly below VLSFO at 95.5. In WtW terms, the scrubber effect is roughly neutral (±2%).
- Suggested engine treatment: a "scrubber-fitted" flag that switches the fuel to HSHFO and applies a +1.5–3% fuel multiplier, default 2%.
- The sources disagree slightly, and the Alfa Laval write-up can be read as contradicting the 1.5–3% framing. Note that the evidence base is mostly industry-funded.

### Gaps
- I found no independent, peer-reviewed measurement of scrubber energy penalty by system type (open, closed, hybrid).

---

## 7. Alternative fuels: WtW intensity ranges and regulatory status (IMO NZF, EU ETS, FuelEU)

### Takeaway
Alternative fuels span a very wide range:
- **fossil-based methanol, ammonia and H2: worse than VLSFO** (100–132 gCO2e/MJ);
- **bio-methanol, HVO, FAME: about 16–22 gCO2e/MJ** (−75 to −85%);
- **bio-LNG: 30–49 gCO2e/MJ**, depending on engine slip;
- e-fuels: −85 to −90% with renewable power.

On regulation: as of November 2026 the **IMO Net-Zero Framework is still not adopted**. ES.2 is scheduled to resume on **4 December 2026**, right after MEPC 85 (30 Nov–3 Dec 2026). **EU ETS** covers CH4 and N2O from 2026, at 100% surrender from 2027. **FuelEU** has applied since 1 January 2025, with a 2% reduction target.

### Cited Findings
**WtW intensity ranges:**
- GLEC v3.1, gCO2e/MJ WtW:
  - fossil methanol 100.6; grey ammonia 121.0; grey H2 132.0;
  - bio-methanol 16.4; FAME 22.2; HVO 16.1; bio-ethanol 48.0;
  - bio-LNG 29.6–48.5 by engine type.
  
  For comparison, VLSFO is 95.5. — [GLEC v3.1, pp. 84–85](https://www.smartfreightcentre.org/en/our-programs/emissions-accounting/global-logistics-emissions-council/)
- GLEC states that its renewable-fuel values "tend to be conservative (i.e., at the higher end of the possible range)". It encourages certified, pathway-specific factors from RSB/ISCC following ISO 14083 Annex J. — [GLEC v3.1](https://www.smartfreightcentre.org/en/our-programs/emissions-accounting/global-logistics-emissions-council/)
- IFPEN (for CMA CGM, 2025): bio-methanol from waste or cultivated wood achieves **−80% WtW on average (range −75 to −85%)** versus VLSFO, provided sustainable biomass is used. The study also covers e-methanol and grey, blue and e-ammonia. — [IFPEN/CMA CGM study (Mar 2025)](https://www.ifpenergiesnouvelles.fr/sites/ifpen.fr/files/inline-images/20250310_IFPEN_CMACGM_ok.pdf)
- Reported reductions: **e-methanol −88.2%**, **e-ammonia −86.6%**, biomass FT-diesel −92%. — [MDPI Sustainability 16(5) 2114 (2024)](https://mdpi.com/2071-1050/16/5/2114)
- Fossil-based methanol and ammonia give no WtW benefit over MGO, and ammonia's result depends heavily on N2O abatement. — [J. Mar. Sci. Eng. (2022), via DOAJ](https://doaj.org/article/a487f291f4c44db5b8daf3b7f26f7df6). Electrolytic H2 or methanol made with grid-average power can reach about twice the emissions of conventional fuel. — [ICCT marine fuels LCA (2023)](https://theicct.org/wp-content/uploads/2023/04/Marine-fuels-LCA_final.pdf) (via search summary)

**IMO Net-Zero Framework (NZF), status as of 5 Nov 2026:**
- MEPC 83 approved the NZF in April 2025. At MEPC/ES.2 on **17 October 2025**, a Saudi Arabian motion to adjourn for one year passed by **57 to 49** (21 abstentions, 8 absent). — [Global Maritime Forum](https://globalmaritimeforum.org/press/negotiations-at-IMO-adjourn-without-a-decision-on-NZF/); [DieselNet](https://dieselnet.com/news/2025/10imo.php); [Maritime Executive](https://maritime-executive.com/article/imo-fails-to-adopt-and-adjourns-for-one-year-the-net-zero-framework)
- NZF design:
  - GHG Fuel Intensity (GFI) on a **WtW** basis using the LCA Guidelines;
  - Base target −4% (2028) to −30% (2035); Direct Compliance target −17% to −43%;
  - Tier 2 remedial units **US$380/t CO2e**, Tier 1 **US$100/t**;
  - an expected fund of US$10–15 bn per year.
  
  — [Carbon Brief Q&A (5 May 2026)](https://www.carbonbrief.org/qa-how-countries-got-the-global-net-zero-shipping-deal-back-on-track); [MMMCZCS figures](https://www.zerocarbonshipping.com/files/countdown-nzf-3_lca-guidelines_figures.pdf)
- **MEPC 84 (27 April–1 May 2026):**
  - No agreement on the NZF.
  - Counter-proposals failed to win a majority: Liberia, Panama and Argentina proposed removing carbon pricing; Japan proposed options including dropping the fund.
  - The original framework is still the basis for further work.
  
  — [Carbon Brief](https://www.carbonbrief.org/qa-how-countries-got-the-global-net-zero-shipping-deal-back-on-track)
  - Intersessionals: **ISWG-GHG 22 on 1–4 Sep 2026** and **ISWG-GHG 23 on 23–27 Nov 2026**.
  - **MEPC 85: 30 Nov–3 Dec 2026**, with **ES.2 provisionally resuming 4 Dec 2026**, subject to an MEPC 85 decision.
  - ISWG-GHG 20 and 21 prepared draft GFI calculation guidelines (WtW method, shore power, zero-emission energy, provisional onboard carbon capture and ice-class handling) and guidelines for recognising sustainable fuel certification schemes.
  
  — [ABS MEPC 84 Brief](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2026/ABS-MEPC-84-Brief.pdf)
- Carbon Brief says MEPC 85 in December 2026 is "when the committee will try to adopt the framework", while some earlier sources said "October 2026". The ABS brief's December dates are authoritative. — [Carbon Brief](https://www.carbonbrief.org/qa-how-countries-got-the-global-net-zero-shipping-deal-back-on-track); [Wotton Kearney](https://www.wottonkearney.com/imos-net-zero-framework-negotiations-adjourned-talks-to-resume-late-2026/)

**EU ETS (shipping):**
- Covers ships ≥5,000 GT calling at EU ports, regardless of flag. It covers 100% of intra-EU voyages and in-port emissions, and **50% of extra-EU voyages**.
- Surrender phase-in: **40% of 2024 emissions** (surrendered 2025) → **70% of 2025** (surrendered 2026) → **100% from 2026 emissions onward** (surrendered 2027+).
- **CH4 and N2O are included from 2026.**

— [European Commission, Reducing emissions from the shipping sector](https://climate.ec.europa.eu/eu-action/transport-decarbonisation/reducing-emissions-shipping-sector_en)
- On **17 July 2026** the Commission proposed a targeted ETS revision, COM(2026) 616, plus an MRV/FuelEU revision, COM(2026) 620:
  - expanded maritime scope, reportedly including offshore vessels of 400–5,000 GT from 2031 per a law-firm analysis;
  - consolidated reporting;
  - a reward mechanism for sustainable fuels.
  
  These are **proposals only**: agreement is expected in 2027, with entry into force in 2028–29. — [Bureau Veritas](https://marine-offshore.bureauveritas.com/newsroom/ets-mrv-and-fuel-eu-maritime-revision-proposal-july-2026); [WFW](https://www.wfw.com/articles/reform-of-maritime-eu-ets-mrv-and-fueleu-what-to-expect/)
- Ice-class ships may surrender 5% fewer allowances until end-2030. — [HFW ETS factsheet](https://www.hfw.com/downloads/004998-HFW-ETS-Factsheet.pdf)

**FuelEU Maritime (Reg. (EU) 2023/1805, applies from 1 Jan 2025):**
- WtW GHG-intensity reduction targets versus the 2020 reference: **2% (2025), 6% (2030), 14.5% (2035), 31% (2040), 62% (2045), 80% (2050)**. The 2025–2029 limit is **89.3368 gCO2e/MJ**. — [Veson IMOS FuelEU calculator](https://help.veson.com/imos/imos-fueleu-maritime-calculator)

### Inferences
- The implied FuelEU reference value is 89.3368 / 0.98 = **91.16 gCO2e/MJ** (own calc.). This matches the widely cited reference.
- Under EU ETS from 2026, LNG methane slip is priced. The engine's LNG CH4 parameter therefore has direct cost relevance for EU lanes, not only for footprint reporting.
- For ISO 14083 outputs: biofuels and e-fuels should take WTT from certified values where available. The TTW CO2 is biogenic, reported as zero, with the biogenic CO2 disclosed separately (GLEC gives 2.83–3.12 gCO2/g for FAME/HVO). Non-CO2 TTW (CH4, N2O) is still counted.
- Bio-LNG in an LPDF 4-stroke (48.5 g/MJ) is three times as emitting as the same bio-LNG in an HPDF engine (30.3). Engine choice still matters with renewable methane.

### Gaps
- I found no FuelEU Annex II text for RFNBO sub-target values (1% from 2031 or 2% from 2034, conditional) or the €2,400/t VLSFO-equivalent penalty. The official EC FuelEU page returned 404, so these are from memory and unverified here.
- The outcome of ISWG-GHG 23 (23–27 Nov 2026) and of MEPC 85 / ES.2 (Dec 2026) is in the future relative to this research date.
- No authoritative WtW range was found for blue ammonia or e-LNG.

---

## 8. Refrigerant leakage (HFCs) from reefers and ship systems

### Takeaway
Refrigerant leakage from ships and reefer containers was about **18.2 Mt CO2e in 2018**, equal to ~1.7% of shipping's 1,076 Mt CO2+CH4+N2O. About 4 Mt of that is from reefer containers, roughly 1.6 t CO2e per reefer per year. This is immaterial for dry cargo but **material for reefer shipments**. ISO 14083/GLEC require including refrigerant leakage, and attribute reefer refills to the transport operation, not the hub.

### Cited Findings
- **Fourth IMO GHG Study inventory method:**
  - Assumed loss rates: **30% per year** for all ship types except passenger ships (20%), within a reported range of 20–40%.
  - Refrigerants: R-22 on ships built before 2000; R134a (air conditioning) and R404a (provision cooling) on newer ships.
  - Total vessel refrigerant loss in 2018: **8,028 t**, excluding reefer containers.
  - Reefer containers: 6 kg charge each (80% R134a, 20% R404a) with **15% lost per year**. There were **2.49 million reefer containers in 2018**, losing 1,793 t of R134a and 448 t of R404a.
  - Total: **18.2 Mt CO2e (2018)**, up from 15.7 Mt in 2012.
  - GWP100 values used: R-22 1,810, R134a 1,430, R404a 3,260.
  
  — [Fourth IMO GHG Study 2020, §2.4.1, Tables 28–31, pp. 84–86](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Direct reefer emissions are about **4 Mt CO2e (2018)**, or **4.86 Mt** with AR6 GWPs. — [Green Cooling Initiative / Greener Reefers, COP28](https://www.green-cooling-initiative.org/fileadmin/user_upload/2023-12-10_FINAL_COP_28_Greener_Reefers_all_in.pdf)
- R134a GWP 1,530 and R404A GWP 4,728 (AR6 values). — [Green Cooling Initiative factsheet](https://www.green-cooling-initiative.org/fileadmin/user_upload/Presentations_Factsheets/Factsheet_GreenerReefers_202304_EN.pdf)
- Older reefer systems averaged **25% annual leakage**. — [CARB study 09-303](https://ww2.arb.ca.gov/sites/default/files/classic/research/apr/past/09-303.pdf)
- GLEC v3.1:
  - Scope includes "leakage of refrigerants used by vehicles and hubs".
  - "Refrigerant refills at vehicle or load unit level (e.g. reefer containers) are not part of hub emissions". They count as GHG activity of the transport operation (TOC).
  - "GHG impact linked to refrigerant leakage that is then replenished during a port call needs to be included in the calculation of the sea transport's GHG emissions."
  - Refrigerant emission factors are given in Module 4.
  
  — [GLEC Framework v3.1](https://www.smartfreightcentre.org/en/our-programs/emissions-accounting/global-logistics-emissions-council/)

### Inferences
- Own calc. from IMO inputs:
  - Per reefer per year: 6 kg × 15% = 0.9 kg leaked, made up of 0.72 kg R134a × 1,430 + 0.18 kg R404a × 3,260 ≈ **1.6 t CO2e/reefer-year**.
  - For comparison: a reefer's electrical load is commonly several kW (not sourced here). Leakage plausibly adds a double-digit percentage on top of reefer power-related emissions. Verify before stating.
- Of the 18.2 Mt, about 8.0 Mt is R-22, an HCFC. R-22 is a Montreal Protocol substance, not a Kyoto/UNFCCC GHG. ISO 14083-aligned totals covering Kyoto gases might therefore exclude it, which would give ~10.2 Mt for HFCs (own calc.).
- Suggested engine treatment: an optional reefer adder (kg CO2e per reefer-day), with refrigerant type (R134a, R404A, R513A, R1234yf, CO2/R744) and leakage rate as parameters. Default to the IMO 15%/yr assumption.

### Gaps
- No post-2018 inventory update was found, and no data on the shift to low-GWP refrigerants (R513A, R744/CO2 reefers) in the reefer fleet.
- The GLEC v3.1 Module 4 refrigerant emission factor values were not extracted in this session.
