# Operational Drivers of Ocean Freight GHG Emissions: Speed, Load, Draft/Trim, Ballast, Port Time, Auxiliary Energy

Research date: 2026-11-05. Scope: global. Notes compiled for an ISO 14083 / GLEC-aligned estimation engine.
Method caveat: several primary PDFs (IMO Fourth GHG Study full report, MAN "Basic Principles of Ship Propulsion", ICCT shore-power papers, Psaraftis & Lagouvardou 2023) could not be text-extracted or returned HTTP 403 in this session. Where a widely used formula could not be verified against a readable primary text, it is listed under **Gaps** with an "unverified" flag rather than presented as a cited finding.

---

## 1. Speed: propeller/admiralty law, where it breaks down, slow steaming evidence, JIT / virtual arrival

### Takeaway
Near design speed, propulsion power scales roughly with speed cubed (so fuel per nautical mile scales roughly with speed squared). In practice: a 10% speed cut lowers hourly fuel use by almost 30%, and a 1% speed increase raises fuel/emissions on a fixed route by about 2.2%. Since 2008, slow steaming has been the biggest single source of shipping efficiency gains, about two-thirds of the improvement. The cube law is only valid near design speed: regressions on real operating data often find much lower exponents. A model should use a physically based power curve with displacement and weather terms, not a single fixed exponent. Just-in-time (JIT) arrival cuts voyage fuel by about 14% for containerships when speed is optimized over the whole voyage.

### Cited Findings
**Physics / rule of thumb**
- Rule of thumb: fuel consumption is proportional to speed cubed at design speed — [MDPI JMSE 10(5):703, 2022](https://www.mdpi.com/2077-1312/10/5/703)
- ICCT (Jan 2020): "a 10% decrease in cruise speed reduces hourly fuel use by almost 30%" — [ICCT WP 2020-01, Limiting engine power](https://www.rapporteur.com/content/uploads/sites/2/2020/02/ICCT-shipping.pdf)
- IEA (28 Mar 2025): "cutting a ship's speed in half can reduce fuel consumption up to eight-fold" (that is, 0.5^3 per hour) — [IEA commentary](https://www.iea.org/commentaries/how-the-shipping-sector-could-save-on-energy-costs)
- Sea-Intelligence model (2024, cited in Red Sea analyses): +1% speed gives +2.2% fuel/emissions per voyage; going from 16 to 17 kn (+6.25%) adds about 14% to emissions — [Ship Technology, 2024](https://www.ship-technology.com/news/weekly-data-red-sea-crisis-could-quadruple-co%E2%82%82-emissions-from-ships/) (secondary report of Sea-Intelligence)
- MAN "Basic Principles of Ship Propulsion" includes an admiralty coefficient section. At equal speed, propulsion power scales with displacement^(2/3); at equal power, speed scales with displacement^(2/9). The snippets were garbled, so check the exact expressions — [MAN Basic Principles (mirror)](https://www.wecanfigurethisout.org/ENERGY/Web_notes/Energy_Consumption/Transportation_Supporting_Files/Basic%20Principles%20of%20Ship%20Propulsion%20-%20ManDieselTurbo_com.pdf); [Nauticexpo catalog copy](https://pdf.nauticexpo.com/pdf/man-energy-solutions-marine/basic-principles-ship-propulsion/21500-86662.html)

**Where the cube law breaks down**
- Psaraftis & Lagouvardou (2023, *Cleaner Logistics and Supply Chain* 7:100111): regressions in many case studies show the "cube law" does not hold, with fitted exponents below 3 and sometimes below 2 or even 1. The cube law is "valid only near the ship's design speeds". The authors attribute the low fitted exponents to regression pitfalls such as omitted variables, and warn of "misguided policy implications" — [DTU Orbit record](https://orbit.dtu.dk/en/publications/ship-speed-vs-power-or-fuel-consumption-are-laws-of-physics-still); [PDF](https://backend.orbit.dtu.dk/ws/files/326715870/1_s2.0_S2772390923000203_main.pdf); DOI 10.1016/j.clscn.2023.100111
- Oil tanker fleet study (Adland et al., 2020, *Transportation Research Part E* 140): the classical cubic law is valid only near design speed. At the speeds actually observed, fuel use can be substantially less sensitive to speed — [ResearchGate](https://www.researchgate.net/publication/342143055_Optimal_ship_speed_and_the_cubic_law_revisited_Empirical_evidence_from_an_oil_tanker_fleet); [RePEc](https://ideas.repec.org/a/eee/transe/v140y2020ics1366554520306232.html)
- Kontovas/Psaraftis work notes the cubic law may not suit some ship types, most notably large containerships. One secondary summary lists an elasticity of 3–4 for tankers, but the original text was not verified — [Psaraftis & Kontovas speed models taxonomy](https://www.researchgate.net/publication/271614903_Speed_models_for_energy-efficient_maritime_transportation_A_taxonomy_and_survey); [Psaraftis & Kontovas 2014 PDF](https://backend.orbit.dtu.dk/ws/files/127119694/Psaraftis_Kontovas_SPEED_VRP_2014_v4.0.pdf)

**Slow steaming since 2008**
- IEA (2025): since 2008, shipping energy use rose about 5% while activity grew almost 50%, and energy intensity fell about 30%. Slow steaming accounts for "two-thirds of improvements since 2008". Average speeds fell about 10% and saved over 1 mb/d of oil. Average ship size grew more than 50% and saved about 300 kb/d. Shipping oil use was 4.2 mb/d in 2023 — [IEA](https://www.iea.org/commentaries/how-the-shipping-sector-could-save-on-energy-costs)
- ICCT (Nov 2020): slow steaming remained widespread in 2019. Most speed reductions came in 2008–2010, and ships averaged about 11 knots in 2019 (fleet-wide average, all ship types) — [ICCT WP 2020-27 EEXI](https://theicct.org/wp-content/uploads/2021/06/Marine-EEXI-nov2020.pdf)
- ICCT (2020): speed declines from 2008 to 2015 resulted from overcapacity in ship transport supply — [ICCT WP 2020-01](https://www.rapporteur.com/content/uploads/sites/2/2020/02/ICCT-shipping.pdf)
- ICCT (Oct 2017): in 2013–2015 most ship speeds were unchanged, but the biggest ships were speeding up. Fuel use was still below the 2008 peak — [ICCT 2013–2015 GHG report](https://theicct.org/sites/default/files/publications/Global-shipping-GHG-emissions-2013-2015_ICCT-Report_17102017_vF.pdf)
- Cariou (2011): container slow steaming cut container-ship CO2 by about 11% from 2008 to 2010 without new technology — [Academia.edu copy of "Slow Steaming in Container Shipping"](https://www.academia.edu/15469721/Slow_Steaming_in_Container_Shipping); [ResearchGate](https://www.researchgate.net/publication/254051395_Slow_Steaming_in_Container_Shipping)
- Asia–North America lane simulation (2010 volumes): slow steaming cuts annual lane CO2 by 26.1% (2.03 Mt) versus full speed. "Extra slow steaming" gives a 43% CO2 reduction and a 20% total cost reduction — [Maritime Economics & Logistics 2013, "Slow steaming impacts on ocean carriers and shippers"](https://link.springer.com/article/10.1057/mel.2013.2)
- CE Delft (2012, for ICCT and others), regulated slow steaming — [CE Delft Regulated Slow Steaming](https://theicct.org/wp-content/uploads/2021/06/CEDelft_slow_steaming_2012.pdf). The figures were not extracted in this session.
- Trade-off: slow steaming extends transit times and raises shippers' inventory carrying costs — [Springer chapter](https://link.springer.com/chapter/10.1007/978-3-319-17181-4_10); [ScienceDirect 2021, container speed vs lead time](https://www.sciencedirect.com/science/article/abs/pii/S2210539521001061)

**Speed reversal: Red Sea / Cape diversion (2024)**
- Xeneta (2024): container carbon emissions rose 63% year on year in the period studied, and average sailing speeds rose 9.8% quarter on quarter — [Maritime Executive](https://maritime-executive.com/article/red-sea-diversions-surge-container-shipping-emissions-reports-xeneta)
- Sea-Intelligence: distance alone raises Asia–N. Europe / Mediterranean voyage emissions by 31–66%. Combined with faster sailing and smaller ships, its modelled increase is 260–354%. These are projections, not measured totals — [MEED](https://www.meed.com/red-sea-crisis-could-quadruple-co-emissions-from-ships); [Ship Technology](https://www.ship-technology.com/news/weekly-data-red-sea-crisis-could-quadruple-co%E2%82%82-emissions-from-ships/)
- UNCTAD: about 70% more GHG on a Singapore–N. Europe round trip via the Cape — reported in [WEF, Mar 2024](https://www.weforum.org/stories/2024/03/slow-steaming-emissions-red-sea-trade/)
- Weekly Asia–N. Europe service: about +42% at-sea emissions per vessel and +67% for the fleet needed to keep a weekly service — [ITF-OECD Red Sea crisis report](https://www.itf-oecd.org/sites/default/files/repositories/red-sea-crisis-impacts-global-shipping.pdf); see also [Springer MEL 2024](https://link.springer.com/article/10.1057/s41278-024-00287-z)

**Just-in-time (JIT) / virtual arrival**
- IMO/GIA containership study (2019 AIS data, published 7 Jun 2022): optimizing speed over the entire voyage gives a mean fuel/CO2 saving of 14.16% per voyage. Optimizing only the last 24 h gives 5.90%, and only the last 12 h gives 4.23% — [IMO media centre](https://www.imo.org/en/mediacentre/pages/whatsnew-1718.aspx); [GreenVoyage2050 JIT portal](https://greenvoyage2050.imo.org/just-in-time-arrivals/); [Port of Rotterdam](https://www.portofrotterdam.com/en/news-and-press-releases/up-to-14-less-containership-co2-emissions-through-just-in-time-arrivals)
  - Conflict: one secondary report gives different sub-figures (8.5% whole voyage, 6.5% last 24 h, 3.2% last 12 h) — [Maritime Executive](https://maritime-executive.com/article/imo-containerships-could-reduce-emissions-with-just-in-time-arrivals). The IMO's own page (14.16 / 5.90 / 4.23) should take precedence. The same secondary report says about 50% of the potential savings come from a comparatively small subset of voyages.
- IMO GIA JIT Arrival Guide (2020): ships may spend 5–10% of their time waiting to get into port, at anchor or manoeuvring — [GIA JIT Guide](https://wwwcdn.imo.org/localresources/en/OurWork/PartnershipsProjects/Documents/GIA-just-in-time-lores.pdf); [MEPC 75/INF.22](https://sustainableworldports.org/wp-content/uploads/MEPC-75-INF.22-Just-In-Time-Arrival-Guide-Barriers-and-Solutions-Secretariat.pdf)
- Port of Rotterdam desktop JIT trial: the early-update JIT scenario used 23% less fuel than the late-update scenario. This was a simulation, not measured — [IMO](https://www.imo.org/en/mediacentre/pages/whatsnew-1326.aspx)
- UCSB port-queuing study of container shipping CO2 (2025) — [BOSL UCSB PDF](https://bosl.ucsb.edu/wp-content/uploads/2025/05/Investigation-of-a-port-queuing-system-on-CO2-emissions-from-container-shipping.pdf). Figures not extracted.

### Inferences
- Derived physics: if P ∝ v^n, then fuel per hour ∝ v^n, voyage time ∝ 1/v, and fuel per distance ∝ v^(n−1). With n = 3, fuel per nm ∝ v². Sea-Intelligence's +2.2% per +1% speed implies an effective per-distance exponent of about 2.2 (n ≈ 3.2), consistent with this.
- At slow-steaming speeds, the per-distance saving shrinks for three reasons. Fixed hotel/auxiliary loads accrue per hour, so they grow with longer voyage time. SFOC rises at low engine load (see §7). And the empirical exponent falls below 3. A model should therefore compute total fuel = ME(v) × t + AE × t + boiler × t, not just scale ME by v².
- For an ISO 14083 engine without vessel-specific data: use an admiralty-type formula, P = P_ref × (Δ/Δ_ref)^(2/3) × (v/v_ref)^n, with n ≈ 3 as the default. Optionally use a segment-specific n for large container ships, plus weather/fouling margins. Apply the SFOC load curve and add auxiliary/boiler demand per phase.
- JIT savings are largest where waiting is long (tanker/bulk voyage charters, congested container ports). The 14% figure is container-specific and from 2019, so it is not transferable to all segments without adjustment.

### Gaps
- Typical operating speeds by segment from a primary source (e.g., Fourth IMO GHG Study tables of average at-sea speed versus design speed by ship type and size) were not retrieved. Only the ICCT figure of about 11 kn for the whole fleet in 2019 was confirmed. Commonly quoted ranges (container about 14–18 kn post-2008, bulk/tanker about 11–13 kn) are unverified here.
- The full text of Psaraftis & Lagouvardou 2023 could not be read (binary PDF). Their exact recommended exponents per segment are not captured.
- The exact MAN wording of the admiralty coefficient (C = Δ^(2/3)·V³/P) and its typical exponent ranges for high-speed container ships (n ≈ 4 or more near design speed) are not verified from the primary text.
- No primary measured global estimate exists of the CO2 cost of 2024–2026 Red Sea diversions (only projections and index-based estimates). Status of Suez routing as of Nov 2026 was not researched.

---

## 2. Cargo weight, displacement/draft and load factor

### Takeaway
Hull resistance and propulsion power rise less than proportionally with cargo mass: roughly displacement^(2/3) at constant speed (admiralty law). A full ship therefore has much lower fuel per tonne-km than a part-loaded one, and fuel per tonne-km is roughly inversely proportional to load factor. GLEC defaults are 70% container utilization (from CCWG/Clean Cargo) and 10 t per loaded TEU (6 t for light cargo, 14.5 t for heavy).

### Cited Findings
- MAN Basic Principles: at equal speed, propulsion power ∝ displacement^(2/3); at equal power, speed ∝ displacement^(2/9) — [MAN (mirror)](https://www.wecanfigurethisout.org/ENERGY/Web_notes/Energy_Consumption/Transportation_Supporting_Files/Basic%20Principles%20of%20Ship%20Propulsion%20-%20ManDieselTurbo_com.pdf). The formula extraction was garbled, so verify against the primary text.
- Fourth IMO GHG Study: main-engine power demand each hour is a function of vessel speed and draught, derived from the admiralty formula with correction factors. This is how the World Bank's AIS implementation describes it — [World Bank Pacific Observatory AIS emissions](https://worldbank.github.io/pacific-observatory/ais/ais_emissions.html)
- GLEC Framework: CCWG has calculated average container-ship utilization at 70%, and GLEC recommends a corresponding load-factor adjustment — [GLEC Framework (2019 ed., July 2022 update)](https://smart-freight-centre-media.s3.amazonaws.com/documents/2019_GLEC_Framework_July_2022.pdf). A 2025 study also uses 0.7 as the default container load factor — [ScienceDirect TR-D 2025](https://www.sciencedirect.com/science/article/pii/S1361920925001713)
  - Conflict: a secondary site claims GLEC v3 uses 75–85% slot utilization — [GreenCalculus](https://greencalculus.com/standards/glec-framework-logistics-emissions/). Unverified; prefer the GLEC primary text.
- GLEC v3.2 (21 Oct 2025): a standard conversion of 10 t per TEU may be used; alternatives are 6 t per TEU for lightweight cargo and 14.5 t per TEU for heavyweight cargo — [GLEC Framework v3.2](https://smart-freight-centre-media.s3.amazonaws.com/documents/GLEC_FRAMEWORK_v3.2_21_10_25_1.pdf); [Climatiq ISO 14083 guide](https://www.climatiq.io/docs/guides/working-with-climatiq-data/compliance-and-certifications/iso-14083/iso-14083-v3)
- EcoTransIT World (2025, ISO 14083 methodology): average empty container weight (tare) is 1.9 t for light-weight cargo and 2.0 t for heavy-weight cargo — [EcoTransIT Methodology v4](https://www.ecotransit.org/wp-content/uploads/EcoTransIT_World_Methodology_Report_Version_4_ISO14083.pdf)
- GLEC v3.2 container classes (secondary report): 3,000–8,000 TEU at about 9.1 g CO2e/t-km and 8,000+ TEU at about 7.6 g CO2e/t-km — [EcoFreight blog](https://ecofreight.co/blog/glec-v3-2-explained). Unverified against the primary.

### Inferences
- Combining P ∝ Δ^(2/3) with fixed lightship weight: for a bulk carrier where cargo is about 80–85% of laden displacement, going from 50% to 100% cargo fill raises displacement by roughly 1.6–1.7x. That raises propulsion power by only about 1.4x while doubling tonnes carried, so fuel per t-km falls by about 30%. (Illustrative calculation; the deadweight/lightship ratio is assumed, not cited.)
- For containers, utilization (TEU slots used / nominal) and weight per TEU are separate drivers. Container ships usually "cube out" or run short of slots before they "weigh out", so fuel tracks distance and speed more than cargo mass. Per-tonne intensities are therefore very sensitive to the tonnes-per-TEU assumption (6 versus 10 versus 14.5 t gives a 2.4x range for the same ship fuel).
- For ISO 14083 transport chain element (TCE) allocation, the engine should allocate per TEU (or per tonne using a declared t/TEU). It should expose the load factor as an explicit parameter with the GLEC 70% default for containers.

### Gaps
- No primary table of measured laden/ballast draft ratios or typical deadweight utilization by segment (e.g., VLCC laden ~95–98% DWT) was retrieved.
- Fourth IMO GHG Study draft-correction exponent (commonly cited as (T_actual/T_ref)^0.66): not verified in a readable primary text this session. The commonly cited form is P = P_ref × (T/T_ref)^0.66 × (v/v_ref)^3 / (η_w × η_f), with η_w weather and η_f fouling efficiency (about 0.909 and 0.867 respectively, sea margin about 15% / 10%). **Unverified.**
- Clean Cargo's current (2024–2026) trade-lane average utilization figures and its treatment of empty containers were not retrieved.

---

## 3. Ballast / empty legs and empty container repositioning; allocation

### Takeaway
Dry bulk and tanker trades are structurally one-directional. Ballast legs account for roughly 40–55% of voyages or emissions: about 40% of crude-tanker CO2 (AIS 2020 study), and about 44% of emissions in a UCL ship sample. Containers have imbalanced trades where empty boxes travel on cargo ships instead. For ISO 14083 / GLEC, ballast fuel must be included in the TCE (round-trip or vessel-operation basis), not ignored as one-way laden emissions.

### Cited Findings
- Crude tankers, AIS-based (published 2025 in *Transportation Research Part D*): about 108 Mt CO2 from 2,491 crude tankers, of which ballast voyages accounted for nearly 40%. The paper argues for full-voyage lifecycle allocation — [ScienceDirect TR-D 2025](https://www.sciencedirect.com/science/article/abs/pii/S1361920925003293)
- Stanford GSB: ballasting accounts for nearly half of oil-tanker miles, and about 40% of every tanker voyage is spent sailing empty — [Stanford GSB Insights](https://www.gsb.stanford.edu/insights/why-do-oil-tankers-spend-so-much-time-sailing-empty)
- UCL (2015) EEOI study on a sample of ships (42% bulk carriers): average annual emission share of 49% laden and 44% ballast, with the remainder in other modes — [UCL 2015, Understanding the EEOI](https://www.seacargocharter.org/wp-content/uploads/2020/10/UCL-2015-Understanding-the-Energy-Efficiency-Operational-Indicator-Main.pdf)
- ICCT 2013–2015 methodology calculates annual percentages of ballast and loaded voyages for ships with dedicated loaded/ballast legs. The snippet reads about 56–57% ballast for bulk carriers, but the column mapping is unconfirmed — [ICCT methodology 2017](https://theicct.org/sites/default/files/Global-shipping-GHG-emissions-2013-2015_Methodology_17102017_vF.pdf)
- Baltic Exchange dry bulk whitepaper covers EEOI/ballast treatment in dry bulk — [Baltic Exchange](https://emissions.balticexchange.com/en/imo-regulationss/eeoi/dry-bulk-whitepaper.html). Figures not extracted.
- The Sea Cargo Charter (the host of the UCL study) is the industry framework that includes ballast legs in charterers' climate alignment reporting — [Sea Cargo Charter host](https://www.seacargocharter.org/wp-content/uploads/2020/10/UCL-2015-Understanding-the-Energy-Efficiency-Operational-Indicator-Main.pdf)

### Inferences
- Ballast legs burn less fuel per nm than laden legs (lower displacement, P ∝ Δ^(2/3)), but often at higher speed. So ballast's share of fuel is a bit lower than its share of distance: roughly 40% of fuel versus about 45–50% of miles for tankers. This matches the cited 40% CO2 against "nearly half of miles".
- Modelling: for tramp bulk/tanker, compute the TCE intensity as total round-trip fuel (laden + ballast + port) divided by laden tonne-km. A one-way laden-only calculation underestimates by up to about 1.6–1.8x when ballast is about 40–45% of fuel.
- For containers, empty repositioning moves are already embedded in vessel fuel. Allocating fuel over all TEU (loaded + empty) versus loaded TEU only changes the intensity by the empty share. GLEC/Clean Cargo-style factors based on average utilization implicitly include empties in the denominator or exclude them. The engine should document which.

### Gaps
- The global share of fleet fuel burned unladen (all segments) from the Fourth IMO GHG Study was not retrieved.
- No primary figure was found for the share of TEU moves that are empty repositioning (commonly about 20% of port handling, per Drewry/UNCTAD; unverified here).
- The exact ISO 14083 / GLEC v3.2 text on round-trip versus one-way allocation for ocean tramp was not retrieved. Other researchers may cover it.

---

## 4. Trim and draft optimization

### Takeaway
Typical realized savings are about 0.5–3% of propulsion fuel. Higher figures (5–8% in trials, up to about 15% in some studies) come from theoretical potential or poorly trimmed baselines. Treat trim as a small second-order factor, or not model it explicitly, when vessel-specific data are absent.

### Cited Findings
- VLCC case: 2.6% potential and about 1.8% achieved propulsion saving (505 t fuel, about USD 330,000 per year). Savings potential was higher laden than in ballast — [Maritime Professional](https://www.maritimeprofessional.com/news/trim-optimization-228045)
- Container ships: 0.5–3% annually in one review, up to 5% in another — [MDPI JMSE 12(9):1658, 2024](https://www.mdpi.com/2077-1312/12/9/1658)
- Full-scale trials: 5–8% fuel saving under optimal trim — [ScienceDirect, joint speed-trim optimization 2023](https://www.sciencedirect.com/science/article/abs/pii/S0029801823023016)
- Dynamic trim in wind and waves (VLCC) gave only about 0.04% beyond calm-water optimal trim — [Ocean Engineering 2022](https://www.sciencedirect.com/science/article/abs/pii/S0029801822006643)
- Reported averages of 5.6% (tanker), 8.3% (container), and 15.7% (bulk). These are outliers — [Journal of Marine Engineering](https://marine-eng.ir/article-1-684-en.html)
- A review cites 2–3% as a common range for trim optimization versus up to 6% for speed optimization — [arXiv review 2026](https://arxiv.org/html/2602.21959v1)
- MOERI container ship (KCS) CFD: resistance depends on trim — [PMC3918404](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC3918404/)

### Inferences
- Default: no trim correction. Expose an optional efficiency factor (for example 1–3%) for carriers that declare trim-optimization programmes and supply primary fuel data.

### Gaps
- No fleet-level estimate was found of how much trim/draft optimization is already embedded in average operational intensity.

---

## 5. Port time: hotelling, anchorage, auxiliary engines/boilers at berth, shore power, congestion

### Takeaway
Main engines are normally off at berth and at anchor, but auxiliary engines and boilers keep running. Port phases (manoeuvring, anchoring, berthing) produced about 10–25% of transpacific container-ship emissions (2017–2023 AIS study). Congestion can raise port-area emissions sharply: +79% on average at four container ports during COVID, and about 34–36% of Panama Canal-area emissions come from anchorage. Ships spend 5–10% of their time waiting to enter port (GIA). During 2021–2022 congestion, 35–38% of container fleet capacity was in port, versus about 30–31% pre-Covid.

### Cited Findings
**Phase definitions and machinery**
- Fourth IMO GHG Study phase definition, as applied by ICCT: within 1 nm of a port at speed over ground below 1 kn counts as at berth. Main engines are typically off at berth and anchor, while auxiliary engines and boilers run for electricity and heat — [ICCT WP 2023-24, Shore power needs and CO2 (Oct 2023)](https://theicct.org/wp-content/uploads/2023/10/Shore-power-ships-EU-Fit-for-55-working-paper-24-v3.pdf) (via search snippet; full PDF returned 403)
- The Fourth IMO GHG Study (MEPC 75/7/15) has tables of auxiliary engine and boiler power demand by ship type and size for four phases: at berth, anchored, manoeuvring and at sea. The tables are based on Starcrest vessel boarding programmes (2012–2018), ClassNK auxiliary engine/boiler fuel data, continuous monitoring and expert judgement. For main engines of 150–500 kW, auxiliary engine power is set to 5% of main engine power; below 150 kW, auxiliary and boiler power are zero — [MEPC 75/7/15 (Scribd copy)](https://www.scribd.com/document/481119872/MEPC-75-7-15-Fourth-IMO-GHG-Study-2020-Final-report-Secretariat-pdf); [Fourth IMO GHG Study 2020](https://www.maritimecyprus.com/wp-content/uploads/2021/03/4th-IMO-GHG-Study-2020.pdf)
- UK DfT Maritime Emissions Model (Dec 2024) adopted the Fourth IMO GHG Study boiler power and boiler SFC assumptions, finding they performed better than the alternatives — [DfT Maritime Emissions Model Framework](https://assets.publishing.service.gov.uk/media/67e184a470323a45fe6a7030/dft-maritime-emissions-model-framework.pdf)
- The Fourth IMO GHG Study specifies auxiliary power at anchorage by ship type, size and mode (Energies 2025 paper on offshore power supply at anchorage) — [Energies 18(7):1766](https://doi.org/10.3390/en18071766)

**Share of emissions in port**
- Transpacific container ships (AIS, 2017–2023): 10–25% of emissions occur during port activities such as manoeuvring, anchoring and berthing — [Frontiers in Marine Science 2023](https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2023.1308981/full)
- Panama Canal area (AIS, 2025): about 1.39 Mt CO2 per year, with anchorage contributing about 34–36% even though main engines are off. Waiting time, a function of congestion, is the key determinant — [JMSE 13(10):1888](https://doi.org/10.3390/jmse13101888)
- Four container ports during pandemic congestion: ship emissions rose by an average of 79% because of longer turnaround. Most of the increase came from extended hotelling at berth and anchorage — [JMSE 13(4):812, Data-Driven Carbon Emission Dynamics Under Ship In-Port Congestion](https://www.mdpi.com/2077-1312/13/4/812)
- San Pedro Bay (LA/Long Beach): anchored-ship emissions exceedances due to COVID-era congestion — [PMC9684847](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9684847/) (percent not extracted)

**Congestion magnitude (2021–2022)**
- Clarksons containership-in-port index: averaged 32.8% in 2021 and 35.0% in 2022 year-to-date, against a 2016–19 pre-Covid average of 29.7% (another report gives 31.3%). It peaked at 37.5% in Oct 2021 and 37.8% on 14 Jul 2022 — [Hellenic Shipping News](https://www.hellenicshippingnews.com/global-port-congestion-remains-elevated-new-highs-in-bulkcarrier-and-car-carrier-increasing-trend-again-in-container/); [Splash247 / Axxess 11 Jul 2022](https://axxessintl.com/en/boxport-congestion-spreads-across-the-globe-again)
- UNCTAD (citing Clarksons): container ships in port were 31.7% in 2019, 34.2% in 2020, 34.9% in 2021 and 35.7% in 2022 (likely year-to-date) — [UNCTAD](https://unctad.org/node/39790)

**Shore power**
- Shore-power case study of a 1,730 TEU feedermax: assumed 329 kW average and 1 MW peak at berth. EU AFIR requires shore power for 90% of container/passenger ship calls at TEN-T ports by 2030. Estimated EU shore power demand is 6–13 TWh per year — [Sustainable Ships (2026)](https://www.sustainable-ships.org/stories/2026/reefer-power-demand-container-ships)

### Inferences
- For the engine: port-phase emissions = Σ_phase (hours × [P_AE,phase × SFOC_AE + P_boiler,phase × SFC_boiler]) × fuel emission factor. With shore power, swap berth auxiliary engine energy for grid kWh × grid emission factor (well-to-wake under ISO 14083). Boilers may still run unless heat is electrified.
- Port share is highly segment- and route-dependent. Short-sea, feeder, ferry and cruise operations have much higher port shares than deep-sea bulk. A global default of about 10–25% for container liner services is defensible from the transpacific study. Congestion scenarios can double port-area emissions.
- Waiting at anchor is double-penalized under sail-fast-then-wait. The ship burns extra main-engine fuel en route (v² per distance) and then extra auxiliary/boiler fuel while waiting.

### Gaps
- The Fourth IMO GHG Study table values (kW at berth, anchored, manoeuvring by ship type and size) could not be extracted. The engine builder should take them directly from the MEPC 75/7/15 annex. Commonly quoted orders of magnitude (unverified here): large container ship at berth about 1–2 MW auxiliary engine power plus about 0.5 MW boiler; tankers at berth with boilers about 3–6 MW during cargo discharge.
- No global (all-segment) estimate of the at-berth or at-anchor share of total shipping CO2 was retrieved from the IMO studies. The ICCT shore-power papers (2023 EU, 2024 US) returned 403.
- 2024–2026 congestion indices (Red Sea knock-on effects at Singapore, N. Europe) were not retrieved.

---

## 6. Auxiliary power demand: reefers, cargo heating, cargo pumps, LNG boil-off

### Takeaway
Reefers draw about 2.7–4.4 kW each on average (setpoint-dependent, about 4.4–8.6 kW in measurements), and can make up a disproportionate share of a container ship's energy. LNG carriers lose about 0.08–0.15% of cargo volume per laden day as boil-off, which is typically burned as fuel. Tanker cargo heating and discharge pumps are boiler-driven loads that matter mainly in port and laden legs, but no reliable per-day figures were found.

### Cited Findings
**Reefers**
- Wild et al. (1999) / Wild (2008), via Fitzgerald et al. 2011 (*Energy Policy*): average draw about 4 kW (20 ft) and 7 kW (40 ft), about 3.6 kW per TEU, later revised to 2.7 kW per TEU (±60%). Refrigeration (compressor) energy is about 19% of a reefer's use over a journey — [Energy Policy 2011, "Energy use of integral refrigerated containers in maritime transportation"](https://www.sciencedirect.com/science/article/abs/pii/S0301421510009158)
- Jolly et al. (2000): measured draw of about 4.42 kW to 8.63 kW for setpoints from −18 °C to +13.4 °C. Chilled cargo draws more than frozen because of higher airflow and heat loads — [same Energy Policy paper](https://www.sciencedirect.com/science/article/abs/pii/S0301421510009158)
- Yeh et al. (2022), Pacific operations: marginal auxiliary generator load of about 4.38 kW per reefer. Reefer load is a main driver of variability in shore-power demand (TNO, Green Deal Validation OPS). Unsourced "realtime measurements" claim that reefers making up 1% of containers account for "almost 20%" of total energy demand — [Sustainable Ships 2026](https://www.sustainable-ships.org/stories/2026/reefer-power-demand-container-ships). The 20% figure is weakly sourced.
- Vendor ranges: 4–6 kW at setpoint; 5.8–11 kW depending on size, ambient temperature and setpoint — [Outback Shipping Containers](https://outbackshippingcontainersllc.com/blog/reefer-container-electrical-requirements-guide); [Digital Fizz reefer power PDF](https://digitalfizz.com/cargostore/wp-content/uploads/Reefer_Power.pdf) (low-quality sources)

**LNG boil-off and gas carriers**
- Laden boil-off rate 0.08–0.15 vol% per day — [IMarEST library](https://library.imarest.org/record/2176/files/2203.pdf)
- Typical charter-party guaranteed maximum boil-off is 0.09–0.15% per day, with lower figures increasingly seen — [Mondaq](https://www.mondaq.com/Article/882224)
- A 174,000 m³ LNG carrier at 0.09% per laden day generates about 60–70 t of boil-off gas per day — [USCG Proceedings](https://uscgproceedings.epubxp.com/i/578020/38)
- LNG forced vaporization (backfill) is the most steam-intensive step of the cycle, at 8–10 t steam per hour — [USPTO patent 9771824](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9771824)

### Inferences
- A container ship carrying 1,000 reefers at about 4 kW draws about 4 MW, comparable to a large ship's base hotel load. With an auxiliary engine SFOC of about 200–220 g/kWh, that is about 20 t of fuel per day (illustrative; SFOC assumed). A reefer container's per-TEU intensity can therefore be several times a dry box's. Clean Cargo and GLEC both apply separate reefer factors, which this supports.
- Model reefers as an additional auxiliary load: kW_reefer × hours (sea + port) × SFOC_AE × emission factor, allocated only to reefer TEU. On shore power, use the grid factor during berth hours.
- LNG boil-off is consumed as fuel, so emissions are captured through fuel use (plus methane slip, §7). A model only needs to avoid double-counting it as both cargo loss and fuel.

### Gaps
- No Clean Cargo-specific reefer methodology or 2024–2026 reefer kW defaults were retrieved. Clean Cargo applies a reefer-specific uplift, but the factor was not confirmed.
- No reliable figures were found for crude/product tanker cargo-heating fuel (t/day) or cargo-pump boiler load during discharge. The Fourth IMO GHG Study boiler tables are the likely primary source.
- No fleet-level share of total shipping energy from auxiliary engines plus boilers was retrieved (the Fourth IMO GHG Study reports this by phase and type).

---

## 7. Low-load engine operation penalties: SFOC curve, methane slip, black carbon

### Takeaway
Two-stroke main engines reach their lowest SFOC around 70–85% load, and specific consumption rises at low loads. The Fourth IMO GHG Study models this with a parabolic SFOC-versus-load curve anchored at about 80% load, plus low-load correction factors on emission factors below 20% load. For LNG Otto-cycle dual-fuel engines, real-world methane slip averages 6.4%, about twice the regulatory defaults of 3.1–3.5%, and is highest at low loads. This partly offsets slow-steaming gains for LNG ships.

### Cited Findings
- The Fourth IMO GHG Study uses an SFOC equation as a function of engine load, optimized at about 80% load, the same approach as the Third IMO GHG Study — [MEPC 75/7/15 (Scribd)](https://www.scribd.com/document/481119872/MEPC-75-7-15-Fourth-IMO-GHG-Study-2020-Final-report-Secretariat-pdf); [ICCT NOx technical brief Nov 2024](https://theicct.org/wp-content/uploads/2024/11/ID-222-%E2%80%93-IMO-NOx_brief_final.pdf)
- Fuel-based emission factors are held constant across engine loads except for low-load correction factors. A load correction factor multiplier is applied when engine load is below 20% because combustion efficiency is lower — [ICCT NOx brief 2024](https://theicct.org/wp-content/uploads/2024/11/ID-222-%E2%80%93-IMO-NOx_brief_final.pdf); [World Bank Pacific Observatory](https://worldbank.github.io/pacific-observatory/ais/ais_emissions.html)
- SFOC models for simulating ship operation (2024) — [Modeling, Identification and Control 2024](https://www.mic-journal.no/PDF/2024/MIC-2024-1-1.pdf)
- ICCT FUMES (2023/Jan 2024): across 18 ships with low-pressure four-stroke Otto-cycle LNG dual-fuel engines, mean methane slip was 6.4%, against EU and IMO default assumptions of 3.1% and 3.5%. Slip is highest at the lowest loads (25% load or below). ICCT recommends a default of at least 6% and a 10% load test point in certification — [ICCT FUMES report](https://theicct.org/wp-content/uploads/2023/11/ID-64-%E2%80%93-FUMES-ships-Report-A4-60037-FV.pdf); [ICCT press release](https://theicct.org/pr-real-world-methane-emissions-from-lng-fueled-ships-are-higher-than-current-regulations-assume-new-study-finds-jan24/); [Riviera](https://www.rivieramm.com/news-content-hub/methane-slip-up-study-reveals-levels-twice-those-assumed-by-eu-79417)
  - Industry dispute: SEA-LNG contests the FUMES methodology — [Riviera](https://www.rivieramm.com/news-content-hub/engine-makers-and-lng-lobby-downplay-methane-slip-research-concerns-79485)
- First primary measurements of methane and CO2 from LNG carriers — [PMC9261184 (ES&T 2022)](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9261184/)
- ICCT options for reducing methane from LNG ships (2023) — [ICCT](https://theicct.org/wp-content/uploads/2023/10/Options-for-Reducing-Methane-Emissions-from-New-and-Existing-LNG-Fueled-Ships-FINAL-926.pdf)

### Inferences
- For a well-to-wake ISO 14083 calculation of LNG-fuelled ships, the methane slip assumption is often a larger lever than speed. At GWP100 ≈ 28–30, each percentage point of slip adds roughly 7–8% to tank-to-wake CO2e. Going from 3.5% to 6.4% slip therefore raises tank-to-wake CO2e by roughly 20–25% (illustrative; not a cited number). The engine should parameterize slip by engine technology and load.
- At slow-steaming loads (often 30–50% maximum continuous rating, MCR), the SFOC penalty is modest (a few %) on modern engines, but grows below about 25% load. This matters for waiting and drifting near ports and for very slow steaming.

### Gaps
- **Unverified (not extracted from readable primary text):** the commonly cited Fourth IMO GHG Study SFOC curve, SFOC(L) = SFOC_base × (0.455·L² − 0.710·L + 1.280), with L the main engine load fraction. This gives a minimum at about 78% load and about +11% SFOC at 30% load and +28% at 10% load relative to SFOC_base. The engine builder should confirm it against MEPC 75/7/15.
- Low-load black carbon effects: no quantitative source retrieved this session (black carbon emission factors are known to rise sharply at low load; ICCT has published on this).
- Engine de-rating and slide-valve/low-load tuning effects on the SFOC curve for slow-steaming ships: not covered.

---

## 8. Charter-party incentives: split incentives, "sail fast then wait", emissions effect

### Takeaway
Standard voyage charters oblige "utmost despatch" and pay demurrage once notice of readiness is tendered. First-come-first-served berthing adds further pressure. Together these reward sailing fast and then waiting at anchor. BIMCO and Nautilus Labs estimate that reforming charter-party frameworks could cut emissions by 15–20% without reducing fleet capacity, though that figure comes from reform advocates. BIMCO's 2021 Just-in-Time Arrival Clause and its CII clauses are the contractual fixes.

### Cited Findings
- Standard contracts require the chartered vessel to sail at "utmost despatch" without regard to berth availability — [Maritime Executive](https://maritime-executive.com/corporate/charter-parties-holding-back-industry-decarbonization-efforts); [arXiv 2602.01958 "Sail Fast, Then Wait" in FCFS port queues (2026)](https://www.arxiv.org/pdf/2602.01958)
- Global Maritime Forum: voyage charters reward sail-fast-then-wait by earning demurrage for the owner regardless of port conditions — [GMF, Legal and contractual changes to enable operational efficiency](https://globalmaritimeforum.org/insight/legal-and-contractual-changes-to-enable-operational-efficiency/)
- BIMCO and Nautilus Labs white paper ("The Wrong Speed For All The Wrong Reasons"): sail-fast-then-wait is driven by tendering notice of readiness early to start laytime and maximize demurrage. Changing charter-party frameworks could cut emissions by 15–20% without compromising fleet capacity — [Splash247](https://splash247.com/bimco-and-nautilus-labs-white-paper-calls-for-revision-of-charter-party-frameworks/); [Thetius](https://thetius.com/greening-the-charter-party/)
- First-come-first-served berthing gives masters an extra incentive to sail at full speed. Game-theoretic analysis shows information sharing can reduce the race without changing service order — [arXiv 2602.01958](https://www.arxiv.org/pdf/2602.01958); [Psaraftis "On the speed of ships"](https://www.researchgate.net/publication/312041778_On_the_speed_of_ships)
- BIMCO Just-in-Time Arrival Clause for Voyage Charter Parties (2021): charterers may ask in writing for a speed adjustment to meet an arrival time, and extra voyage time from fuel-efficient steaming is not a breach. Without such a clause, idling or very slow steaming is prima facie a breach of utmost despatch — [Preston Turnbull](https://www.preston-turnbull.com/insights/just-in-time-arrival-clause-for-voyage-charterparties-2021)
- Speed and consumption warranties in time charters (legal background) — [i-law](https://www.i-law.com/ilaw/doc/view.htm?id=364135); [Krikris 2025, speed/performance claims Part III](https://static.i-law.com/ilaw/SFE/pdf/2025_KRIKRIS_Speed_Part_III.pdf)
- IEA (2025): shorter port waits, paired with JIT arrival instead of sail-fast-then-wait, could offset the transit-time cost of speed reductions — [IEA](https://www.iea.org/commentaries/how-the-shipping-sector-could-save-on-energy-costs)

### Inferences
- The 15–20% figure (BIMCO/Nautilus, charter reform) and the 14% figure (IMO GIA, container JIT) are similar in scale. Together they suggest that waiting time plus excess approach speed is a 10–20% emissions lever in voyage-chartered tramp trades. These are estimates of potential, not measured fleet averages.
- For an estimation engine, contract type is a useful proxy when vessel-level data are missing. Spot voyage-chartered tankers and bulkers likely have higher anchorage hours and higher approach speeds than liner services or time-chartered vessels under CII clauses. Primary (carrier-reported) data should override defaults.

### Gaps
- No measured, fleet-wide quantification of excess fuel from sail-fast-then-wait was found. The 15–20% estimate comes from a reform-advocacy white paper and its methodology was not reviewed.
- Uptake of BIMCO JIT and CII clauses (2022–2026) and their measured effect were not found.
- Effect of the EU ETS (shipping phased in from 2024) and FuelEU Maritime (2025) on speed choices and charter clauses was not researched in this session.
