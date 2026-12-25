# Ocean Freight Emissions: Methodologies, Parameterized Drivers, and Data Sources

Research notes compiled 2026-11-05 for the Nautilus ISO 14083 freight emissions engine (ocean mode first).

**How to read these notes.**
- Several primary PDFs could not be read as text in this session. The GLEC v3.2 PDF returned HTTP 403. The Clean Cargo 2025 report, the Clean Cargo v4.0 methods and the EcoTransIT reports use embedded or CID fonts that the available tools could not decode.
- Where a fact about those documents comes only from a search-engine extract of the PDF, it is labelled **[search-extract]**. Treat those facts as moderately reliable and check them against the PDF before relying on them.
- The IMO Fourth GHG Study (executive summary and full report), the ICCT 2017 report and the CLECAT ISO 14083 guide were text-extracted and read directly.

---

## 1. ISO 14083:2023 requirements for sea transport (TOCs, HOCs, allocation, empty running, distance, WtT/TtW, data types)

### Takeaway
ISO 14083 organizes sea emissions by Transport Operation Category (TOC). A TOC is defined by vessel type, vessel size, freight condition (ambient, temperature-controlled or mixed) and service type (scheduled by origin-destination pair, or tramp). Emissions must cover loaded and empty running, and auxiliary and idling operation. They are reported as operation (TtW) plus energy provision (WtT). Tonne-km is the default allocation basis, with TEU allowed "in justified cases". Distance is SFD or GCD, with an SFD + 15% adjustment for maritime when only actual distance is known. Primary data is preferred, then modelled data, then default values.

### Cited Findings
- ISO 14083 Annexes A–J are normative. They cover the modes, hubs, refrigerant leakage and GHG emission factors. Annexes K–R are informative and include guidance on modelling and example default values. — [CLECAT Guide to ISO 14083](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **Sea TOC characteristics (ISO 14083 Table G.1):**
  - Vessel type: bulk carrier, chemical tanker, container, general cargo, Ro-Ro, liquefied gas tanker, oil tanker, other liquid tanker, and others.
  - Vessel size: by vessel type (ISO Table G.4).
  - Freight condition: "Ambient" OR "Temperature-controlled" OR "Mixed ambient and temperature-controlled".
  - Service type: "Scheduled (by origin and destination pairs)" OR "Tramp".
  - The guide's worked example uses the TOC "Container, mixed ambient and temperature-controlled, scheduled".
  - Source: [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **Scope and empty running.** All transport operations, including sea, and all hub operations in the chain must be included. The guide states: "All GHG-emitting activities due to loaded and empty trips (including diversionary and/or out-of-route distance) as well as start/stop and idling processes and operation of all propulsion or auxiliary engines must be included." Fuel combustion, refrigerant leakage and losses, and energy-carrier provision are all in scope. — [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **Terminology.**
  - "Operation GHG emissions" replaces EN 16258's Tank-to-Wheel.
  - "Energy provision GHG emissions" covers production, storage, processing and distribution of energy carriers (WtT).
  - "Total GHG emissions" is the sum of the two and replaces Well-to-Wheel.
  - "GHG activity" includes energy consumption, methane slip and refrigerant losses.
  - Source: [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **Distance.** Two distance types are permitted: Great Circle Distance (GCD) and Shortest Feasible Distance (SFD, "the shortest suitable route, taking into account the infrastructure options for a given vehicle type"). The distance used for the intensity and for the transport activity must be the same. If only actual distance is known, a distance adjustment factor (DAF) is applied. — [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **DAF table "Source: ISO 14083" (CLECAT Table 3):**

  | Mode | Distance basis | DAF |
  |---|---|---|
  | Air | GCD | GCD + 95 km |
  | Road | SFD | 1.05 (SFD + 5%) |
  | Maritime | SFD | 1.15 (SFD + 15%) |

  Source: [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- For sea, a third distance option is actual distance travelled, but it is typically available only to the carrier. — Smart Freight Centre, per [search-extract] of [SFC Academy Q&A](https://academy.smartfreightcentre.org/blog/qna-marcuslomax2)
- **Allocation and units.**
  - Transport activity "should be expressed in either tonne-kilometres", so intensities are per tkm.
  - Hub intensities are per tonne of throughput.
  - Freight mass can be the mass of empty containers if moving them is the purpose of the transport.
  - "Other units such as TEU or number of items (for mail and parcel operations) can also be used in justified cases."
  - Source: [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **Reefer allocation example (ISO-consistent).**
  - Setup: a Hamburg–Singapore vessel carries 6,000 TEU, of which 950 are reefer. Reefer fuel is not metered, so an allocation key is used: reefers cause 17% more GHG than ambient containers (Universidad de los Andes research).
  - TEU-equivalents: 950 × 1.17 + 5,050 = 6,162 TEUeq.
  - Fuel split: 88,090,000 MJ / 6,162 = 14,297 MJ/TEUeq. That gives 72,199,059 MJ to ambient and 15,890,941 MJ to reefer.
  - Source: [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **Data types.** Primary data comes from direct measurement or is calculated from measured values. Secondary data means modelled data and default values. ISO 14083 "prescribes the use of primary data specifically determined for the transport chain". Secondary data may be used only with a justification, and modelled data is preferred over defaults. The report must show which data types were used. — [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- **HOCs.**
  - A HOC groups hub operations with similar characteristics, such as process, cargo type and temperature control.
  - A port with terminals run by two companies is commonly treated as two hubs, each with one HOC.
  - Annex H of ISO 14083 lists example HOC characteristics.
  - Hub operations include refuelling and refilling refrigerants of reefer containers on hub premises.
  - Source: [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)
- ISO 14083 explicitly covers hub activities and refrigerant losses, unlike EN 16258. — [UBA/ifeu presentation (German)](https://www.umweltbundesamt.de/sites/default/files/medien/366/dokumente/uf24_11_kol_vorstellung_biemann_ifeu_0.pdf) [search-extract]
- Smart Freight Centre published 2026 sector guidance on applying ISO 14083 and GLEC to post, parcel and e-commerce. This is relevant to Nautilus's parcel mode. — [SFC 2026 Post & Parcel guidance](https://smart-freight-centre-media.s3.amazonaws.com/documents/2026_post_and_parcel_and_e-commerce_guidance_FINAL.pdf) (existence confirmed via search; not read)

### Inferences
- Nautilus's sea TOC key should be at least (vessel type, size class, freight condition, service type), plus trade lane or port pair for scheduled container services.
- Reefer handling should support a per-TEU uplift key, such as the 1.17 example or vessel-specific reefer intensities as in Clean Cargo, when reefer energy is not metered.
- When Nautilus computes SFD with a sea-routing graph, it should not also apply the 1.15 DAF. The DAF is for converting actual sailed distance, or for reconciling intensities expressed per actual km. Distance basis consistency between intensity and activity is mandatory.
- Empty container repositioning and ballast legs must be inside the emissions pool before allocation. They cannot be dropped.

### Gaps
- The verbatim ISO 14083 Annex G text for sea was not accessed. This covers the full Table G.1 to G.4 size bins, whether allocation in container shipping may be by TEU-km when mass is unknown, and the treatment of transshipment hubs. The ISO text is paywalled; the CLECAT guide paraphrases it.
- Default TEU-to-tonne conversion of 10 t per TEU (6 t light, 14.5 t heavy) was reported only by unidentified secondary search summaries. It is consistent with background knowledge of GLEC but was not verified in GLEC or ISO text this session.

---

## 2. GLEC Framework v3 / v3.1 / v3.2: ocean defaults, derivation, distance adjustment, reefer, data hierarchy

### Takeaway
GLEC v3.2 was released on 23 October 2025. It is a default-values revision: container vessel intensities were refreshed from the latest Clean Cargo report, and marine alternative-fuel factors were updated per IMO MEPC 81. Its use is optional for 2025 inventories and expected for 2026. The actual default numbers sit in a spreadsheet available only to SFC members and certified tools, so they are not publicly citable.

### Cited Findings
- The GLEC Framework v3.2 PDF is hosted by Smart Freight Centre, file dated 21 Oct 2025. It returned HTTP 403 to automated fetch. — [GLEC v3.2 PDF](https://smart-freight-centre-media.s3.amazonaws.com/documents/GLEC_FRAMEWORK_v3.2_21_10_25_1.pdf)
- **v3.2 changes:**
  - Released "October 23rd, 2025" and described as "a minor but important revision primarily focused on updating default values".
  - Container vessel intensity values were "updated following the latest Clean Cargo Working Group report".
  - Marine fuel factors for LPG, ammonia, methanol, bio-methanol and bio-ethanol were updated per IMO MEPC 81 guidelines, and biofuel blend scaling factors were adjusted.
  - Logistics hub intensities were updated from a new Fraunhofer IML study.
  - A new Module 6 covers air pollutants: CO2, CH4, N2O, PM10, PM2.5, SO2, NOx, CO, NMVOCs, NH3, black carbon and heavy metals.
  - Market-based measures are mentioned for the first time.
  - A crosswalk document lists the changes between versions.
  - Source: [Searoutes – GLEC v3.2 (2025)](https://searoutes.com/en/blog/glec-framework-v3-2-2025) (secondary)
- **v3.2 timing and access.** v3.2 defaults are "encouraged but optional" for 2025 inventories and "expected and recommended" for 2026. The default-values spreadsheet is available to SFC members and certified tools on request. — [Searoutes – GLEC v3.2](https://searoutes.com/en/blog/glec-framework-v3-2-2025); [Searoutes](https://searoutes.com/?p=4327)
- Clean Cargo is the industry-average source for ocean container factors in GLEC. — [Searoutes GLEC 2025 guide](https://searoutes.com/en/blog/glec-framework-2025-the-ultimate-guide-to-iso-14083-sustainable-logistics) (secondary)
- One secondary source states v3.2 splits container ships by TEU capacity (3,000–8,000 TEU; 8,000+ TEU). Another claims a reefer surcharge of about 20–40% on the base container factor. Neither is confirmed against the official table. — [search-extract] of [ecofreight.co glossary](https://ecofreight.co/glossary) and [greencalculus](https://greencalculus.com/standards/glec-framework-logistics-emissions/) (low reliability)
- A GLEC v3 example applying a CT terminal handling default is used in the CLECAT ISO 14083 guide. — [CLECAT Guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)

### Inferences
- Nautilus cannot ship GLEC v3.2 default numbers without an SFC membership or licence. A licensing and data-access decision is needed before building GLEC default tables.
- Because GLEC container defaults derive from Clean Cargo, GLEC container defaults inherit Clean Cargo's assumptions. These are the 70% utilization (pre-2026), the trade-lane aggregation and the WTW basis.

### Gaps
- No public numeric GLEC v3/v3.1/v3.2 ocean default values were obtained. This covers container by size or lane, bulk, tanker, general cargo, Ro-Ro and reefer.
- Whether a distinct "v3.1" was published, and what it changed, could not be confirmed. Secondary sources jump from v3.0 (2023) to v3.2 (Oct 2025).
- The exact GLEC derivation method for non-container sea defaults was not verified (believed to derive from IMO Fourth GHG Study / EEOI data). Also unverified: the GLEC DAF for sea and the reefer rule. A secondary snippet garbled "SFD + 15%" as a reefer rule; the CLECAT/ISO table shows it is the maritime DAF.

---

## 3. Clean Cargo (Smart Freight Centre): trade-lane factors, utilization, reefer, latest releases

### Takeaway
Clean Cargo builds intensities from carrier-reported, ship-level operational data and GLEC-compliant fuel factors. The data covers fuel, distance, vessel size, operating days and reefer plugs. Intensities are expressed as g CO2e/TEU-km (WTW). Historically they used a flat 70% utilization assumption. From the 2025 reporting year and methods v4.0 (Dec 2025), Clean Cargo moved toward actual TEU-km and capacity utilization. Port-pair (AIS-distance) factors and tonne-km reporting (2027) are on the roadmap. This basis change breaks year-on-year comparability.

### Cited Findings
- **Metric and coverage.** Intensities are "grams of CO₂ equivalent per TEU-kilometer". The community represents >85% of global container capacity. — [SFC Academy: Clean Cargo methodology](https://academy.smartfreightcentre.org/blog/cc-methodology)
- **Inputs.** Carriers report ship-specific operational data twice a year: fuel use, distance sailed, vessel size, operating days and refrigerated container plugs. These are combined with GLEC-compliant emission factors. — [SFC Academy](https://academy.smartfreightcentre.org/blog/cc-methodology)
- **Utilization.** "Currently, emissions assume vessels run at 70% capacity utilization", replaced from 2026 by actual cargo-carried data. — [SFC Academy](https://academy.smartfreightcentre.org/blog/cc-methodology)
- **Roadmap.**
  - 2025: fuel type alignment and low-emission fuel reporting.
  - 2026: actual cargo data and engine-specific fuel consumption.
  - 2027: tonne-km reporting alongside TEU-km.
  - Factors move from tradelane averages (e.g. Asia–North Europe) to port pairs (e.g. Shanghai–Rotterdam), with port-pair distances from AIS data.
  - Fossil-baseline intensities are used to avoid double counting under book-and-claim.
  - Source: [SFC Academy](https://academy.smartfreightcentre.org/blog/cc-methodology)
- **2025 report.** The 2025 Global Ocean Container GHG Emission Intensities report ("Corrected 04 08 26") covers 18 reporting carriers. Its 2025 figures use carrier-reported TEU-km at vessel level, WTW. — [search-extract] of [Clean Cargo 2025 report PDF](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/5a063be65747ad398a47e31ef59ef35f.pdf)
- **Methods v4.0.** Clean Cargo GHG Emission Intensity Calculation Methods v4.0 is dated 18 Dec 2025 and adds capacity utilization computed from reported TEU-km and distance sailed. An earlier version is dated 2025-02-17. — [search-extract] of [v4.0 PDF](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13317558/f0edc80ff36ed9140fbe3dd2d3c4ae95.pdf); [Feb 2025 methods PDF](https://smart-freight-centre-media.s3.amazonaws.com/documents/Clean_Cargo_GHG_Emission_Intensity_Calculation_Methods_2025-02-17.pdf)
- **Readable fragments of v4.0** (directly extracted):
  - "Emission factors applied in Clean Cargo calculations are listed at Annex 1."
  - Aggregated reefer emissions are calculated "by applying the vessel specific refrigerated container emission intensity… in the place of the vessel specific dry container emission intensity". So reefer intensity is computed per vessel and then aggregated to lanes in the same way as dry.
  - A "routing identification system" is referenced, with details available from SFC on request.
  - Source: [v4.0 PDF](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13317558/f0edc80ff36ed9140fbe3dd2d3c4ae95.pdf)
- **Comparability break.** An update reported for 6 Aug 2026 moved 2025 intensities to vessel-level TEU-km, breaking comparability with 2024. — [search-extract] of Environment+Energy Leader article (page later 404): [link](https://www.environmentenergyleader.com/stories/freight-emissions-can-shift-without-any-operational-change,144201)
- **History of the utilization factor.** The 2014 Clean Cargo methodology assumed 100% slot utilization. Observers criticized this as unrealistic and inconsistent with DIN EN 16258, so the group moved to a 70% factor "calculated by the IMO". — [VerkehrsRundschau (2014)](https://www.verkehrsrundschau.de/nachrichten/transport-logistik/seeverkehrswirtschaft-will-den-co2-ausweis-verbessern-3001098) [search-extract]
- BSR 2019: "aggregate average utilization across the largest trade lanes is around 70 percent", with year-to-year variation. — [BSR Clean Cargo Emissions Report 2019](https://www.bsr.org/files/clean-cargo/BSR-Clean-Cargo-Emissions-Report-2019.pdf) [search-extract]
- BSR 2021: earlier-year data were restated by dividing absolute emissions by 0.7. Results are shown under both the old method (TTW, CO2 only, 100% utilization) and the new one (WTW, CO2e, 70%). — [BSR Clean Cargo Emissions Report 2021](https://www.bsr.org/files/clean-cargo/BSR-Clean-Cargo-Emissions-Report-2021.pdf) [search-extract]
- The legacy CCWG methodology described trade-lane average emission factors and TEU conversion factors. — [BSR CCWG Carbon Emissions Methodology](https://www.bsr.org/files/clean-cargo/BSR-CCWG-Carbon-Emissions-Methodology.pdf) [search-extract]

### Inferences
- Clean Cargo explicitly parameterizes these drivers through per-vessel fuel data:
  - Vessel (and hence size, age and engine).
  - Trade lane or port pair.
  - Reefer (via plug count and reefer energy).
  - Fuel type.
  - From 2025/2026, actual utilization.
- Clean Cargo absorbs speed, weather and fouling, because measured fuel already reflects them. It does not expose them as model inputs.
- Clean Cargo trade-lane factors are the best public-ish default layer for Nautilus container shipments. Nautilus should version factors by reporting year and record the utilization basis (70% assumed vs actual), because the 2025 basis change can shift intensities without any operational change.

### Gaps
- Actual 2024/2025 trade-lane g CO2e/TEU-km values (dry and reefer) and the global average could not be extracted: the PDFs use undecodable fonts and the 2022 report returned 403. Someone with a PDF reader needs to pull Table 1 from the 2025 report.
- The exact reefer energy method in v4.0 could not be read. This includes the kWh per reefer plug-day assumption and the share of auxiliary fuel attributed to reefers.
- Treatment of transshipment and empty containers in Clean Cargo lane factors was not confirmed.

---

## 4. IMO Fourth GHG Study 2020: bottom-up AIS model inputs and emission breakdowns

### Takeaway
The Fourth IMO GHG Study estimates hourly fuel use per ship. It combines AIS speed over ground (SOG) and draught with IHS ship specifications through the Admiralty formula (speed exponent 3, draught exponent 0.66). It applies static weather (+10% or +15%) and fouling (+9%) corrections and a parabolic load-dependent SFOC. Auxiliary and boiler power come from lookup tables by ship type, size bin and operational phase. Container shipping is one of the three dominant emitting segments. Container ships have a relatively small share of emissions in normal cruising, because of slow-steaming and port phases.

### Cited Findings
- **Headline totals.**
  - Total shipping GHG rose from 977 Mt CO2e (2012) to 1,076 Mt (2018).
  - CO2 rose from 962 Mt to 1,056 Mt (+9.3%).
  - Shipping's share of global anthropogenic GHG rose from 2.76% to 2.89%.
  - Voyage-based international CO2: 701 Mt (2012) to 740 Mt (2018).
  - Vessel-based international CO2: 848 Mt to 919 Mt.
  - Carbon intensity improved "approximately 20 to 30%" versus 2008.
  - Source: [Fourth IMO GHG Study – Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)
- **Dominant ship types.** Container shipping, bulk carriers and oil tankers dominate international emissions. With chemical tankers, general cargo and liquefied gas tankers they make up 86.5% of international shipping emissions. Seven typical ship types account for about 88% of CO2 and 98% of transport work. — [Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf); [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Operational phases.**
  - Phases are assigned "based on the vessel's speed over ground, distance from coast/port and main engine load".
  - The phases are at berth, anchored, manoeuvring, slow transit and normal cruising.
  - Table 16 decision matrix: SOG bands below about 1 kn, 1–3 kn and above 3 kn, combined with an ME load threshold of 0.65 and distance from port or coast.
  - Liquid tankers are a special case because they may berth offshore.
  - Source: [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Phase shares by ship type.** "Container ships, cruise ships and oil tankers have the smallest share of their total emissions associated with cruising… due to dominance of time spent slow cruising and/or phases at or near port." Chemical and oil tankers have the largest share at or near port or terminal. — [Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)
- **Main-engine power (Admiralty formula).** Reference power and reference draught come from the IHS dataset. Instantaneous draught and speed come from AIS. "The draught ratio exponent m is assumed to be 0.66 while the speed ratio exponent n is assumed to be 3." — [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Weather correction (inherited from the Third Study).**
  - About 15% additional power for ocean-going operation more than 5 nm from shore (η_w = 0.867).
  - 10% for coastal operation within 5 nm (η_w = 0.909).
  - Johansson et al. (STEAM) did not apply such a factor.
  - Source: [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Hull fouling.** The Fourth Study used the Third Study's static 9% resistance increase (η_f = 0.917), with values by ship type and size in Appendix L. ICCT's (Olmer et al.) variable fouling factor raised ME power by 7% on average (range 2–11%), depending on age and drydock cycle. — [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Other main-engine rules.**
  - A speed-power correction factor η_vw of 0.70 is applied to a specific ship type whose design makes the model overpredict power; for others it is 1.00.
  - SOG readings above 1.5× design speed are replaced with maximum speed.
  - If load still exceeds 100% MCR after corrections, it is set to 98% MCR.
  - Shaft generators and motors are acknowledged as modifiers.
  - At ME load below 7%, ME fuel is set to zero and only auxiliary engines and boilers burn fuel.
  - Source: [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **SFOC.**
  - ME SFC varies parabolically with load, using the Third Study's empirical equation.
  - SFC_base (Table 19) varies by engine age, fuel type, engine type and system. Some values were updated using Pavlenko et al. for LNG and dual-fuel engines.
  - Low-load adjustment factors (Table 20) raise emissions up to about 20% below 20% MCR, and by 0.3% at 80% MCR.
  - Energy densities: HFO 40,200 kJ/kg; MDO 42,700; LNG 48,000; methanol 19,900.
  - Source: [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Auxiliary and boiler power for container ships (Table 17, kW).** Columns are at berth / anchored / manoeuvring / sea.

  | TEU bin | Boiler | Auxiliary engine |
  |---|---|---|
  | 0–999 | 250/250/240/0 | 370/450/790/410 |
  | 1,000–1,999 | 340/340/310/0 | 820/910/1,750/900 |
  | 2,000–2,999 | 460/450/430/0 | 610/910/1,900/920 |
  | 3,000–4,999 | 480/480/430/0 | 1,100/1,350/2,500/1,400 |
  | 5,000–7,999 | 590/580/550/0 | 1,100/1,400/2,800/1,450 |
  | 8,000–11,999 | 620/620/540/0 | 1,150/1,600/2,900/1,800 |
  | 12,000–14,499 | 630/630/630/0 | 1,300/1,800/3,250/2,050 |
  | 14,500–19,999 | 630/630/630/0 | 1,400/1,950/3,600/2,300 |
  | 20,000+ | 700/700/700/0 | 1,400/1,950/3,600/2,300 |

  Source: [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Fuel by machinery.** Propulsion is the primary energy demand for all ship types. For cruise, refrigerated bulk and miscellaneous ships, auxiliary plus heat demand is roughly equal to propulsion. — [Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)
- **Reefers and refrigerants.** Reefer containers are counted from IHS reefer-plug installations, "which comes with inherent uncertainty". Each reefer carries a 6 kg refrigerant charge, 15% of which is lost annually (per the EC study). Refrigerant loss excluding reefer containers was 8,028 t in 2018. — [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Validation and uncertainty.**
  - Cross-validation against EU MRV showed errors of −0.2% for bulk carriers, 6% for container vessels and 3% for oil tankers.
  - Year-on-year EEOI fluctuation quartiles are about ±10% for tankers, bulkers and container ships.
  - "Due to certain static assumptions on weather and hull fouling conditions, as well as the non-timely updated AIS entries on draught, actual fluctuations were possibly more scattered than estimated, especially for container ships."
  - AIS draught tends to overestimate actual draught, which matters more for cargo-mass/EEOI estimation than for fuel.
  - Source: [Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf); [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Metrics.** EEOI is g CO2/tonne-nm, AER is g CO2/dwt-nm and cDIST is g CO2/capacity-nm (e.g. TEU). — [Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)

### Inferences
- The IMO model is a complete recipe for a "modelled data" tier in Nautilus. It needs AIS (SOG, draught, position), a ship register (reference power, design speed, design draught, engine type and age, TEU capacity, reefer plugs), lookup tables (auxiliary and boiler kW by phase, SFC_base, emission factors) and static corrections.
- Speed (cubic) and phase (port time) are the high-leverage drivers for container ships. Weather and fouling enter only as static multipliers (about 1.10–1.15 and about 1.09).
- The 6% container-ship error vs MRV suggests modelled estimates should be calibrated against MRV per-ship annual fuel where available.

### Gaps
- The exact numeric form of the SFOC parabola and the full Table 19 SFC_base values were not captured verbatim; the equation was an image. Background knowledge is SFC = SFC_base × (0.455·LF² − 0.710·LF + 1.280), from the Third Study, but this was not verified this session.
- The quantitative per-ship-type share of CO2 by phase (Figure 6 values) and container ships' absolute 2018 CO2 were not extracted.
- The Fifth IMO GHG Study had not been located as published as of this research. Its status was not checked.

---

## 5. Activity-based AIS models: ICCT SAVE, FMI STEAM, others; weather, fouling and load handling

### Takeaway
ICCT SAVE scales design power by (SOG/v_max)³ and multiplies by four ship-specific or time-specific factors: a speed adjustment factor, a variable hull fouling factor (age and drydock based), a weather factor and a draught adjustment factor (ballast vs laden). Auxiliary and boiler power vary by phase. FMI's STEAM computes engine load from a resistance calculation that includes waves, and does not use a flat weather multiplier. National models, such as UK DfT and World Bank, reuse the IMO approach.

### Cited Findings
- **ICCT SAVE (Olmer et al., 2017) data.** Uses exactEarth satellite AIS, IHS ShipData and Global Fishing Watch vessel characteristics. Estimates CO2, CH4, black carbon and other pollutants, and fuel by type (residual, distillate, LNG). — [ICCT 2017: GHG emissions from global shipping 2013–2015](https://theicct.org/wp-content/uploads/2021/06/Global-shipping-GHG-emissions-2013-2015_ICCT-Report_17102017_vF.pdf)
- **SAVE load-factor terms.** The ME load factor is a function of SOG relative to v_max, "modified by":
  - a speed adjustment factor (SAF_i) that "corrects for underestimating SOG for interpolated AIS signals";
  - a hull fouling factor (HFF_i) that "accounts for increasing hydrodynamic resistance due to hull fouling as the ship ages and as biofouling builds up between drydock";
  - a weather factor (W_t) "for increased main engine power demand when the ship encounters bad weather";
  - a draught adjustment factor (DAF_i) "that reduces the load factor when the ship is light loaded".
  - Where SOG exceeds v_max, it is replaced by the phase-average SOG.
  - Source: [ICCT 2017](https://theicct.org/wp-content/uploads/2021/06/Global-shipping-GHG-emissions-2013-2015_ICCT-Report_17102017_vF.pdf)
- **SAVE auxiliary demand and emission factors.** AE and boiler demand "depends on the ship class and capacity bin and the phase in which the ship is operating (cruise, maneuver, anchor, or berth)", using Smith et al. (Third IMO Study) assumptions. Emission factors are from the Third IMO GHG Study, plus BC factors. — [ICCT 2017](https://theicct.org/wp-content/uploads/2021/06/Global-shipping-GHG-emissions-2013-2015_ICCT-Report_17102017_vF.pdf)
- **SAVE draught adjustment.** For ships sailing ballast-only it is (annual average draught / design draught)^(2/3). For ships with both conditions, separate ballast and laden draught ratios are time-weighted. — IMO Fourth Study review of Olmer et al., [Full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **SAVE missing data.** About one quarter of ships in IHS lacked maximum speed and about one in six lacked ME rpm; type and size-bin averages were imputed. — [IMO Fourth Study full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **SAVE fouling formula.** The fouling factor depends on initial hull roughness (120 μm for a new ship) and roughness growth with age (ICCT 2017). A sensitivity analysis found weather and fouling factors affect emissions less than speed or draught. — [CEST 2021 paper](https://cms.gnest.org/sites/default/files/Proceedings/cest2021_00474/cest2021_00474.pdf) (secondary)
- **STEAM2 (FMI; Jalkanen et al., ACP 12:2641–2659, 2012).**
  - AIS-based at high spatial resolution and uses detailed technical data of each vessel.
  - Accounts for "accurate travel routes and ship speed, engine load, fuel sulphur content, multiengine setups, abatement methods and waves".
  - Engine loads are derived from the ship's calculated resistance at a given speed.
  - STEAM2 refined the resistance calculation and load balancing.
  - Source: [Jalkanen et al. 2012, ACP](https://acp.copernicus.org/articles/12/2641/2012/); [ACPD referee comment](https://acp.copernicus.org/preprints/11/C11923/2011/acpd-11-C11923-2011.pdf)
- **STEAM vs IMO on weather.** Johansson et al. (STEAM, 2017) "questioned this method and did not implement such a scaling factor" (the IMO 10%/15% weather uplift). — [IMO Fourth Study full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **UCSB emLab ocean-GHG model.** Following the Fourth Study, its load factor multiplies speed-power, hull fouling, weather and draught correction factors, with hull fouling CF = 1.07 (7% resistance increase, citing Faber et al. 2020). Weather CF varies with distance to shore. Small-vessel auxiliary and boiler power are relative to ME power, per the Fourth Study p.68. — [search-extract] of [emLab ocean-ghg AIS model](https://emlab-ucsb.github.io/ocean-ghg/ais_model.html) (page 404 on fetch)
- **World Bank Pacific Observatory.** Correction factors "increase the engine load due to weather and hull fouling, and … decrease the engine load for some large vessels where maximum speed corresponds to a lower engine load". — [search-extract] of [World Bank AIS emissions](https://worldbank.github.io/pacific-observatory/ais/ais_emissions.html)
- **UK DfT Maritime Emissions Model framework (2025).** Uses a bottom-up AIS plus ship-specification approach following the Fourth IMO Study, with separate at-sea and in-port auxiliary and boiler demand. — [DfT maritime emissions model framework](https://assets.publishing.service.gov.uk/media/67e184a470323a45fe6a7030/dft-maritime-emissions-model-framework.pdf) [search-extract]
- Holtrop-Mennen calm-water resistance is used in some AIS emissions research as an alternative to the Admiralty formula. — [MDPI JMSE 11(1):201](https://www2.mdpi.com/2077-1312/11/1/201) [search-extract]

### Inferences
- **Recommended Nautilus modelled tier: IMO/SAVE-style.**
  - P_ME = P_ref × (SOG/v_ref)³ × (T/T_ref)^0.66 / (η_w·η_f), or the SAVE factors.
  - Add auxiliary and boiler power by phase.
  - Apply SFC(LF), then fuel-to-WtW emission factors.
  - Weather and fouling start as static multipliers. A later upgrade could use wave and wind added resistance (STEAM-style) from reanalysis weather, and ship-specific fouling from drydock dates.

### Gaps
- No primary ICCT SAVE methodology document was read (it is in a separate supplement). The exact HFF and weather-factor equations and numeric values are unconfirmed beyond secondary sources.
- STEAM's wave-resistance and fouling formulation details were not obtained. The Johansson et al. 2017 paper is the reference to check.
- No source found on how these models handle per-shipment allocation; they are fleet inventory models.

---

## 6. Regulatory datasets: EU MRV (THETIS), IMO DCS, CII, UK MRV

### Takeaway
EU MRV is the only large public, per-ship, verified dataset. THETIS-MRV publishes annual per-ship aggregates covering fuel, CO2, distance, time at sea, cargo and transport work, and efficiency indicators. It is annual rather than per-voyage, and its transport work values carry significant uncertainty. IMO DCS feeds CII ratings (A–E, based on AER = CO2/(DWT × distance)) but no public per-ship release was found. UK MRV mirrors the EU MRV structure; no public dataset was confirmed.

### Cited Findings
- **THETIS-MRV coverage.** "CO2 emissions from ships underway and at berth and… energy-efficiency, distance travelled, time spent at sea, and cargo carried." — [EMSA THETIS-MRV](https://www.emsa.europa.eu/thetis-mrv.html) [search-extract]
- **Publication.**
  - The Commission publishes "annual aggregated data per ship covering fuel consumption, CO2 emissions and average energy efficiency indicators, among others".
  - The data relates to ownership, verifier, ship type, engine particulars, fuel tanks and measuring equipment, aggregated voyage information, and fuel consumption and fuel types.
  - It is available through a search engine at mrv.emsa.europa.eu/#public/emission-report, plus "a publicly free downloadable file to serve researchers".
  - Source: [EMSA THETIS-MRV press release](https://www.emsa.europa.eu/images/mrv-img/PRESS_RELEASE_THETIS_MRV.pdf) [search-extract]
- **Reported items.** Fuel by type with emission factor (t CO2/t fuel), CO2, distance, time at sea, cargo carried, transport work (tonne-miles) and four energy-efficiency indicators, including fuel and CO2 per transport work. — [GUTTA EU MRV presentation (Croatian Ministry)](https://mmpi.gov.hr/UserDocsImages/dokumenti/MORE/More%207_22/GUTTA-OPATIJA/GUTTA-EU%20MRV-CRS.pdf) [search-extract]
- **Per-voyage monitoring.** Monitoring plans describe per-voyage determination of distance, cargo and time at sea, with data-gap methods. Transport work can be voluntary information in some cases, and intra-EU ships with more than 300 voyages may be exempt from per-voyage monitoring. FuelEU additionally requires time at berth. — [EMSA FAQ THETIS-MRV](https://emsa.europa.eu/reducing-emissions/webinars_and_tutorials/faq-for-users-thetis-mrv.html) [search-extract]; [BIMCO WP8 guidance](https://bi-cd02.bimco.org/-/media/bimco/news-and-trends/news/environment-protection/2017/20170524-eu-mrv-regulation-primary-guidance/wp8_guidance-exemption-from-per-voyage-monitoring-final.ashx)
- **Ballast legs.** Transport work is cargo × distance, and ballast legs are excluded (cargo = 0). — [Veson MRV datasets guide](https://help.veson.com/veslink/veslink-mrv-reporting-relevant-datasets) [search-extract]
- **Scale.** Container ships were the largest share of EU-MRV emissions in 2019: 1,801 ships with more than 6 million hours at sea. Container ships, oil tankers and bulk carriers were the top emitters in 2024, as in every year since 2018. — Commission MRV annual reports [search-extract] via [EC SWD 2021/228](https://edz.bib.uni-mannheim.de/edz/pdf/swd/2021/swd-2021-0228-en.pdf)
- **Limitation.** Yearly average public data "are believed to give significant uncertainties in the results for emissions of CO2 per transport work (g CO2/tonne-NM)". — [IVL report](https://kunskap.ivl.se/download/18.694ca0617a1de98f473cb4/1628418025667/FULLTEXT01.pdf) [search-extract]
- The IMO Fourth Study used EU MRV to cross-validate its bottom-up model (container error 6%). — [IMO Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)
- **CII.** CII is built on AER = CO2/(DWT × distance), with the formula varying by ship type. Ships are rated A–E, and DCS data (fuel, distance, operating hours) are used to compute the CII rating. — [ZeroNorth explainer](https://www.zeronorth.com/blog/maritime-emissions-reporting) (secondary); [Roodbovengroen FuelEU/IMO explainer](https://www.roodbovengroen.com/wp-content/uploads/2025/12/Explainer-Fuel-EU-IMO.pdf) (secondary)
- **UK MRV.** It became the third CO2 reporting scheme after Brexit (1 Jan 2021), with guidance in MIN 669 and templates in MGN 662. SI 2023/384 amended it and references the 2022 CII rating guidelines (MEPC.354(78)). The transposed EU MRV excludes the EU's 2023 amendments. — [DNV: UK MRV](https://www.dnv.com/news/uk-mrv-the-third-co2-reporting-scheme-201581); [UK SI 2023/384](https://legislation.gov.uk/uksi/2023/384/pdfs/uksi_20230384_en.pdf); [DNV FAQs UK MRV](https://www.dnv.com/maritime/insights/topics/MRV-and-DCS/FAQs-UK-MRV/) [search-extracts]

### Inferences
- **MRV as Nautilus calibration and primary-ish source.**
  - Per-IMO-number annual fuel/CO2 per distance, time at sea and CO2 per transport work can build vessel-specific intensities for ships calling the EU.
  - This is "modelled from verified data" rather than shipment-specific primary data.
  - Limitations: annual granularity; EU-related voyages only; transport work basis varies by ship type (mass vs TEU vs volume); utilization is not directly observed.
- CII ratings are a coarse vessel-efficiency proxy (A–E). They are not usable directly for shipment allocation.

### Gaps
- The exact column list of the THETIS-MRV public download was not verified from a primary file. Background knowledge suggests annual CO2 split into intra-EU, inbound, outbound and at-berth; time at sea; fuel/CO2 per distance and per transport work; plus CH4/N2O from 2024 reporting.
- The 2024 MRV scope extensions (CH4/N2O; offshore ships and general cargo 400–5,000 GT from 2025) were not verified; EUR-Lex fetches returned empty.
- No source was found on IMO DCS data release (believed anonymised, aggregated reports only) or on UK MRV public data publication.

---

## 7. Other data: ship registers, AIS providers, carrier calculators, EcoTransIT World

### Takeaway
Bottom-up models depend on a commercial ship register (IHS/S&P) for design power, speed, draught, capacity and reefer plugs, and on terrestrial or satellite AIS. Carrier calculators vary widely: for the identical Shanghai–Rotterdam vessel service, implied differences reached 71% (42% excluding a WTW-vs-TTW mismatch). This makes them unsuitable as a comparative default. EcoTransIT World is energy-based and claims GLEC and ISO 14083 alignment, but its current sea parameters could not be verified.

### Cited Findings
- **Register dependence.** The IMO Fourth Study uses the IHS dataset for reference power, reference draught, maximum speed and a speed-power modifier. ICCT used IHS ShipData plus Global Fishing Watch and exactEarth satellite AIS. — [IMO full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf); [ICCT 2017](https://theicct.org/wp-content/uploads/2021/06/Global-shipping-GHG-emissions-2013-2015_ICCT-Report_17102017_vF.pdf)
- **Register gaps.** About 25% of IHS ships lacked maximum speed and about 17% lacked ME rpm. — [IMO full report](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- **Sea-Intelligence (28 Aug 2024).** For 1 TEU Shanghai–Rotterdam across Ocean Alliance calculators (CMA CGM, Evergreen, OOCL, COSCO):
  - "Hypothetically, you could reduce emissions by 71%, by shifting from CMA CGM to OOCL. This is of course not true, as the cargo moves on the same underlying vessel." The gap reflects methodology, notably CMA CGM's use of Well-to-Wake.
  - OOCL vs Evergreen alone still showed up to 42% hypothetical savings.
  - Sea-Intelligence has analysed carrier calculators for 13 years, and carriers are diverging further.
  - Source: [Sea-Intelligence press release SS679](https://sea-intelligence.com/images/press_docs/ss679/20240827_-_Sea-Intelligence_Sunday_Spotlight_679_Press_Release.pdf)
- **Sea-Intelligence (2022 round).** Ten tools were tested. One COSCO calculator gave a 76.9% lower figure for an identical service, and some tools gave implausible Shanghai–New York distances. — [Splash247](https://splash247.com/liner-c02-calculators-branded-useless/)
- **Lloyd's List (undated in results).** Carrier tools still diverge, with apparent savings up to 49%; only OOCL and COSCO were aligned. — [Lloyd's List](https://www.lloydslist.com/LL1156411/Shippers-still-cant-trust-carrier-emissions-calculators-new-analysis-finds)
- **Hapag-Lloyd EcoCalc.** Ocean legs use the Clean Cargo Working Group method; pre- and on-carriage use EcoTransIT. The ocean method was verified by Germanischer Lloyd (2011). — [Hapag-Lloyd EcoCalc FAQ](https://www.hapag-lloyd.com/pt/about-us/sustainability/eco-calc-overview/faq.html); [MaritimeProfessional](https://www.maritimeprofessional.com/news/hapag-lloyd-launches-emissions-calculator-220958)
- **EcoTransIT World.**
  - Energy-based.
  - A 2024 presentation states it is compliant with all standards and the GLEC Framework, supports the ISO 14083 process, and made "ISO 14083 adjustments" in 2022.
  - The current report is "Environmental Methodology and Data Update 2025, ISO 14083" (Methodology Report Version 4). The 2020 report includes sections on capacity utilisation by cargo type and sea ship routing.
  - Source: [CSRF slides (EcoTransIT)](https://www.csrf.ac.uk/wp-content/uploads/2024/01/Slides-Alena-Schmidt-Ralph-Anthes.pdf); [ETW Methodology Report v4 (ISO 14083)](https://www.ecotransit.org/wp-content/uploads/EcoTransIT_World_Methodology_Report_Version_4_ISO14083.pdf); [ETW 2020 methodology](https://www.infras.ch/media/filer_public/8f/62/8f624d46-c39d-452a-8497-72aa400f7cad/7231i_methodology_report_ecotransit_world.pdf) [search-extracts]
- **Empty running.** Sea-Intelligence estimated 41% of global container transport in TEU-miles was empty boxes, up from 31% in 2019. — [Maritime Optima](https://maritimeoptima.com/maritime-news/41-percent-of-container-transport-is-running-empty) (trade press; not verified against primary)

### Inferences
- Nautilus must pin the WTW/TTW basis, distance basis and utilization basis explicitly in every output. These three choices alone explain most cross-calculator divergence.
- Licensing for a ship register (S&P Sea-web or Clarksons) and AIS (Spire, MarineTraffic/Kpler or similar) is a prerequisite for a modelled tier. The IMO and ICCT recipes assume IHS fields.

### Gaps
- No primary information was gathered on S&P Sea-web vs Clarksons field coverage or pricing, or on AIS providers (Spire, MarineTraffic, exactEarth) coverage or latency. Background knowledge (not verified): exactEarth was acquired by Spire in 2021.
- The Maersk, MSC and CMA CGM calculator methodologies were not found. Only CMA CGM's WTW usage is documented, via Sea-Intelligence.
- EcoTransIT's current sea parameters were not extracted: load factors, empty container share, TEU-to-tonne conversion, reefer and routing detour handling.

---

## 8. Which drivers are parameterized vs absorbed into defaults (comparison table)

### Takeaway
Only AIS bottom-up models (IMO, SAVE, STEAM) expose speed, draught (load), weather and fouling as explicit inputs. Measured-fuel methods (Clean Cargo, MRV, carrier primary data) capture all physical drivers implicitly, but expose only vessel, lane, reefer, fuel and (from 2025/26) utilization. GLEC and ISO-style defaults collapse everything into vessel type, size, lane and freight-condition categories.

### Cited Findings
The table synthesizes the cited findings in sections 1–7 (sources listed per section). Legend: **E** = explicit input; **I** = implicit (captured via measured fuel); **C** = categorical bin only; **S** = static assumption; **—** = not handled or not found.

| Driver | ISO 14083 (framework) | GLEC v3.2 defaults | Clean Cargo (2025 / v4.0) | IMO 4th GHG (bottom-up) | ICCT SAVE | FMI STEAM | EU MRV data |
|---|---|---|---|---|---|---|---|
| Vessel type | C (TOC: Table G.1) | C | Container only | E (IHS) | E | E | E (per ship) |
| Vessel size | C (Table G.4) | C (TEU bins per secondary sources) | E (vessel-level) | E (size bins, P_ref) | E | E | E |
| Age / engine tech | — | — | I | E (SFC_base by build year and engine type) | E (age into fouling; engine tier) | E (vessel technical data) | I |
| Speed | — | — | I | E (SOG³) | E (SOG/v_max)³ + SAF | E (resistance vs speed) | I |
| Load / draught | Allocation only (tkm/TEU) | — (assumed utilization in source data) | S 70% (pre-2025), E actual TEU-km (2025+) | E (draught^0.66) | E (DAF ballast/laden) | E | I (transport work reported) |
| Utilization (allocation) | Required (tkm) | Inherits Clean Cargo | S 70% → E actual | Cargo estimated from draught (EEOI) | — | — | E (transport work, annual) |
| Weather | — | — | I | S (+15% offshore, +10% coastal) | E (W_t) | E (waves) | I |
| Fouling | — | — | I | S (+9%, by type and size) | E (age, drydock) | Not found | I |
| Routing / distance | E (SFD/GCD, DAF 1.15) | E (DAF per ISO) | E (lane to port pair, AIS distance) | E (AIS track) | E (AIS) | E (AIS) | E (distance sailed) |
| Port / anchorage time | Hubs separate (HOC) | Hub defaults | I | E (phase matrix, AE/boiler kW) | E (phases) | E | E (time at sea; at-berth CO2) |
| Reefer | E (freight condition; allocation key) | C (reefer factor) | E (plug count; vessel-specific reefer intensity) | Refrigerant only; AE tables | — | — | I |
| Fuel type / WtT | E (WtT+TtW required) | E (fuel EFs, MEPC 81) | E (fuel types, low-carbon fuels) | E (fuel EFs, methane slip) | E (residual, distillate, LNG) | E (fuel S content) | E (fuel by type) |
| Empty running / repositioning | E (must include) | I | I (all voyages) | E (all activity) | E | E | E (ballast in fuel; excluded from transport work) |

### Inferences
- Nautilus should implement a three-tier stack that maps to the ISO data types.
  - **Default tier.** Clean Cargo lane or port-pair factors (container) and GLEC defaults (other ship types, if licensed). Keys: TOC (type, size, freight condition, service), lane, year, utilization basis.
  - **Modelled tier.** IMO/SAVE-style AIS model with explicit speed, draught, phase, auxiliary and boiler, fuel, and static weather and fouling factors. Calibrate to EU MRV per-ship annual values.
  - **Primary tier.** Carrier vessel-voyage fuel plus TEU-km, or Clean Cargo carrier-specific data.
- Highest-leverage drivers to expose first for container shipments:
  1. Vessel identity/size.
  2. Speed (via service/AIS).
  3. Utilization basis.
  4. Reefer.
  5. Distance basis.
  6. Fuel and WtT.
- Weather and fouling can start as static multipliers.

### Gaps
- Cells marked "Not found" or "—" mean no source was found this session, not necessarily that the method lacks the feature. This applies in particular to STEAM fouling, SAVE reefer and GLEC size bins.

---

## 9. Known criticisms and gaps (defaults underestimating, utilization, transshipment, comparability)

### Takeaway
The main documented weaknesses are:
- Utilization assumptions: 100% then 70%, now moving to actuals, with comparability breaks.
- WTW vs TTW inconsistency across calculators.
- Static weather and fouling assumptions that understate variability, especially for container ships.
- AIS draught errors.
- Reefer counts inferred from plugs.
- Large empty-container shares that averaged factors hide.

No primary source quantifying transshipment handling gaps was found.

### Cited Findings
- **Utilization history.** The 100% slot-utilization assumption was criticized as unrealistic and inconsistent with EN 16258, leading to the 70% factor. — [VerkehrsRundschau 2014](https://www.verkehrsrundschau.de/nachrichten/transport-logistik/seeverkehrswirtschaft-will-den-co2-ausweis-verbessern-3001098)
- 70% is an aggregate across the largest lanes "with some variation from year to year". A flat value therefore misstates backhaul and thin lanes. — [BSR 2019](https://www.bsr.org/files/clean-cargo/BSR-Clean-Cargo-Emissions-Report-2019.pdf)
- The Clean Cargo move to vessel-level TEU-km for 2025 breaks comparability with 2024. "Freight emissions can shift without any operational change." — [search-extract] [Environment+Energy Leader](https://www.environmentenergyleader.com/stories/freight-emissions-can-shift-without-any-operational-change,144201)
- Carrier calculators show discrepancies of 42–71% for the same vessel service (2024) and 76.9% (2022), driven by WTW/TTW and other methodological choices. — [Sea-Intelligence 2024](https://sea-intelligence.com/images/press_docs/ss679/20240827_-_Sea-Intelligence_Sunday_Spotlight_679_Press_Release.pdf); [Splash247](https://splash247.com/liner-c02-calculators-branded-useless/)
- Static weather and fouling assumptions and stale AIS draught mean real efficiency fluctuations are "possibly more scattered than estimated, especially for container ships". AIS draught tends to overestimate actual draught. — [IMO Fourth Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- STEAM authors reject the IMO flat weather uplift. — [IMO Fourth Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Reefer counts from reefer plugs carry "inherent uncertainty". — [IMO Fourth Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)
- Annual-average MRV data give significant uncertainty in CO2 per transport work. — [IVL](https://kunskap.ivl.se/download/18.694ca0617a1de98f473cb4/1628418025667/FULLTEXT01.pdf)
- Empty boxes made up about 41% of container TEU-miles. This share is embedded in, but not visible within, lane-average factors. — [Maritime Optima / Sea-Intelligence](https://maritimeoptima.com/maritime-news/41-percent-of-container-transport-is-running-empty)
- A 2025 Transportation Research Part D paper, "Does a detailed freight emissions calculation really matter?", compares detailed and default calculations. Its content was not accessible (403). — [ScienceDirect S1361920925001713](https://www.sciencedirect.com/science/article/pii/S1361920925001713)
- GLEC default numbers are not public: they are available to members and certified tools only. This limits transparency and reproducibility. — [Searoutes](https://searoutes.com/en/blog/glec-framework-v3-2-2025)

### Inferences
- **Transshipment.** Lane factors are port-to-port averages. Point-to-point Nautilus shipments routed via hubs (e.g. Singapore, Algeciras) should be modelled as multiple TCEs, each with its own lane or vessel factor, plus a transshipment HOC for terminal handling. Applying a single origin–destination lane factor to the GCD or SFD likely misstates both distance and the vessel-size mix.
- **Defaults vs reality.** Defaults built from 70%-utilization fleet averages will understate emissions on imbalanced backhaul lanes and for feeder legs (small ships), and overstate them on full headhauls. Sensitivity flags should be shown.

### Gaps
- No primary quantitative study was found showing that GLEC or Clean Cargo defaults systematically underestimate actual voyage emissions. The ScienceDirect paper is a candidate but could not be read.
- No source documented how Clean Cargo or GLEC treat transshipment explicitly, whether lane factors include feeder legs or how hub handling is attributed.
- No primary evidence was found on methane slip treatment for LNG container ships in Clean Cargo, beyond the "LNG-powered ships" reporting expansion mentioned by SFC.
