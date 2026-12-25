# Ship, speed and fuel outrank weather and barnacles

The emissions intensity of an ocean shipment depends first on which ship carries it and only second on how that ship is sailed. Vessel type and size move intensity by an order of magnitude: about 2.5–3 g CO2/t-km for a Capesize bulker or VLCC against more than 30 for a car carrier, and 37 against 280 g CO2e/TEU-km between the Asia–North Europe and intra-North America container lanes. The fuel and engine choice moves well-to-wake (WtW) results from about −85% (bio-methanol, HVO) to about +40% (grey hydrogen, grey ammonia or high-slip LNG). Utilisation and empty or ballast running, speed (each 1% faster burns about 2.2% more fuel per voyage) and routing (the Cape diversion added 23–70% to voyage GHG) each shift intensity by tens of percent. Hull fouling (about 10–20% above a clean hull on fleet average, 50–110% when severe) and weather (about 10–15% on average, depending on route and season) are real but smaller. Port time, reefer load, ship age, trim, scrubbers and energy-saving devices each move it by single digits to the low teens, except for reefer cargo, which roughly doubles intensity per TEU-km.

The most important design fact for Nautilus is that every usable default and primary source already contains weather and fouling. The IMO bottom-up model applies fixed uplifts of +15% (offshore) or +10% (coastal) for weather and +9% for fouling. GLEC's non-container defaults are IMO medians plus 10%, so they inherit those uplifts. Clean Cargo and EU MRV are built from measured fuel. The engine's largest controllable error is therefore counting a driver twice, not leaving one out.

The recommended design is a three-tier stack keyed on ISO 14083 transport operation categories (TOCs):

- **Default tier:** Clean Cargo lane factors for containers and GLEC type × size defaults for other ships.
- **Modelled tier:** an AIS model in the style of the Fourth IMO GHG Study, with explicit speed, draught, operating phase, auxiliary and reefer loads, fuel and engine, and fixed weather and fouling factors, calibrated to EU MRV.
- **Primary tier:** carrier voyage fuel and transport work.

Several coefficients the engine would hard-code are still unverified and are carried as open items. These include the SFOC load curve, the GLEC v3.2 container size splits, how the sea distance adjustment factor is applied, and Clean Cargo's conventions for empty containers, distance adjustment and reefers.

## Four drivers multiply intensity; the rest add percentages

The drivers fall into two groups. The first group multiplies intensity: vessel type and size, the energy carrier and engine, utilisation (including empty running), and to a lesser degree speed and routing. The second group adds a percentage on top: fouling, weather, port time, vintage, devices and trim. The ranking below orders drivers by the plausible spread in per-unit intensity (g CO2e per tonne-km or TEU-km) between two otherwise reasonable shipments. It is not ranked by each driver's share of global shipping CO2. Most "drivers" listed in the brief are not independent: size, speed, port time and utilisation all shape a lane factor, and age acts mostly through engine generation and fouling history.

| Rank | Driver | Typical effect on per-unit intensity | Evidence quality | Already embedded in |
|---|---|---|---|---|
| 1 | Vessel type | More than 10× across cargo ship types (about 2.5–3 g CO2/t-km for large bulk or VLCC; 4–5 for large container; 9–11 for gas carriers; 30–40 for PCTC; 80+ for ro-pax) | High | TOC key (ISO Table G.1) |
| 2 | Vessel size and lane | 2–4× across commercial size ranges; 4–17× from smallest to largest bin; container lanes span 37–280 g CO2e/TEU-km | High | TOC size bin and lane factor |
| 3 | Energy carrier, engine family, methane slip | Biofuels −75 to −85%; grey methanol, ammonia and hydrogen +5 to +38%; LNG between −19% and +18% versus oil depending on engine and slip | High for factors, medium for slip | Fuel emission factor table |
| 4 | Utilisation, cargo mass per TEU, ballast and empty running | Intensity ∝ 1/load factor; the 70%-assumed vs actual basis differs by 1.20×; 6–14.5 t/TEU spans 2.4× per tonne; including ballast raises tramp tanker intensity 1.6–1.8× over laden-only | High | Lane and default factors (assumed or actual) |
| 5 | Speed | About +2.2% voyage fuel per +1% speed near design speed; a 10% speed cut saves about 30% hourly and about 19% per mile of main-engine fuel | High near design speed, weaker at slow steaming | Measured factors |
| 6 | Routing, distance basis, chokepoints, transshipment | Cape vs Suez: +23–70% voyage GHG; ±15% from the distance adjustment factor (DAF) convention; feeder legs and hub moves added by transshipment | High for chokepoints, low for detour ratios | Distance convention of each factor |
| 7 | Hull and propeller fouling | About +10–20% over a clean hull on fleet average; IMO uses a fixed +9%; heavy calcareous fouling +50–110% | Lab and CFD strong; fleet-level weak | IMO static factor; measured fuel |
| 8 | Weather, waves, currents | About +10–15% on average (IMO static); added resistance is 15–30% of total in a seaway; currents ±1–8% per leg; weather routing saves 2–5% | Medium | IMO static factor; measured fuel |
| 9 | Port, anchorage and auxiliary/boiler time | 10–25% of transpacific container-ship emissions; congestion raised port-area emissions by 79% | Medium | Measured fuel; IMO phase tables |
| 10 | Reefer cargo (power plus refrigerant) | About 2× dry per TEU-km (about +68 g CO2e/TEU-km) | High | Separate reefer factor |
| 11 | Ship age and build vintage | Engine generation +6% (1984–2000) and +17% (pre-1983) in SFC; 2000s high-speed container designs 10–25% worse; weak effect on operational intensity | Medium-low | IMO SFC baseline by build year |
| 12 | Low-load SFOC penalty | A few percent at 30–50% MCR; +16–21% below 20% MCR (curve unverified) | Medium | Modelled tier only |
| 13 | Energy-saving devices, wind assist, air lubrication | 2–10% each; rotor sails verified at 9.1% on average | Low-medium (vendor-heavy) | Primary data |
| 14 | Scrubbers | +1–4% fuel; roughly neutral on a WtW basis | Low (industry-funded) | HSFO fuel factor |
| 15 | Trim and draft optimisation | 0.5–3% | Medium | Measured fuel |
| 16 | N2O and black carbon | N2O is about 1.5% of CO2e; black carbon would add about 7% at GWP100 = 900 but sits outside ISO CO2e | High | Fuel emission factor; optional annex |
| 17 | Shallow water, canals, ice | Second-order; not reliably quantified | Low | — |

The sources behind each row are cited in the sections that follow. The pattern that matters for design is that ranks 1–6 are mostly choices a shipper or carrier makes or can observe: which service, what fuel, how full, how fast, which way round. Ranks 7–9 are physical conditions that average out in fleet data. A shipment-level engine gains most by getting the first group right and keeping the second group as calibrated, documented constants until vessel-specific evidence justifies more.

## Vessel type, size and lane fix the baseline

### Type and size explain most of the spread before a ship leaves port

The newest comprehensive public table is still the Fourth IMO GHG Study's 2018 medians by type and size bin. It shows that "the differences between operational carbon intensity of ships... are first of all determined by ship size, which is a general proxy of design efficiency" ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). Median EEOI for container ships falls from **35.0 g CO2/t-nm (under 1,000 TEU) to 7.9 (20,000+ TEU)**. Bulk carriers fall from 12.1 (Handysize) to 5.3 (Capesize), and oil tankers from 21.9 (MR) to 5.5 (VLCC). Converted to tonne-km, large Capesize bulkers sit near **2.9 g CO2/t-km TTW**, VLCCs near 3.0, ULCVs near 4.3–4.5, large LNG carriers about 8.8, large PCTCs about 31 and large ro-pax about 80 (own conversion of [IMO Table 61](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf) at 1.852 km/nm).

Gains from scale flatten at the top. The 14,500–19,999 TEU and 20,000+ TEU bins differ by only about 5%, and LNG carriers above 100,000 m³ show no further gain. Size credits should therefore be capped rather than extrapolated. Much of the 2008–2018 improvement in tanker and bulk intensity was "largely led by increasing ship size". Container and general cargo gains came mostly from design and operational changes ([IMO Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)). The EEDI reference lines express the same scale effect as power laws:

- bulk: 961.79·DWT^−0.477
- tankers: 1218.80·DWT^−0.488
- containers: 174.22·DWT^−0.201

([ClassNK EEXI outline](https://www.classnk.or.jp/hp/pdf/activities/statutory/eexi/eexi_rev3e.pdf)). These are a usable prior, but the bin medians are safer than any single curve.

For containers, intensity is best read per TEU-km by lane, because lanes encode the size of ship deployed, the share of time in port and the trade balance. In Clean Cargo's 2025 data, **Asia–North Europe dry cargo ran at 37.3 g CO2e/TEU-km, intra-North Europe at 151.9 and intra-North America at 279.5** ([Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)). That 7.5× range is wider than the IMO size-bin range because short-sea lanes combine small ships with a high port share. A point-to-point engine that applies one global container factor would misstate feeder and intra-regional legs by a factor of two to four.

### Reconciling the Clean Cargo and GLEC container numbers

The notes contain container figures that look nearly identical but mean different things. GLEC v3.1 (October 2024) takes its container defaults from Clean Cargo's 2023 reporting year. Those figures are WTW CO2e on the old **70% utilisation assumption**: 63.7 g CO2e/TEU-km dry and 129.7 reefer as "aggregate" values. The "end-user" values add the distance adjustment factor: 72.7 dry (WTT 11.0 + TTW 61.7) and 148.0 reefer ([GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)). Clean Cargo's 2025 report switched to **actual vessel-level TEU-km**. On that new basis it gives 63.8 dry and 131.8 reefer. It also publishes a 1.20 correction factor, which puts the same 2025 data at 53.2 and 109.8 on the old 70% basis ([Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)).

| Source | Data year | Utilisation basis | Distance adjustment | Dry global | Reefer global | Asia–N. Europe dry |
|---|---|---|---|---|---|---|
| GLEC v3.1 "aggregate" | 2023 | 70% assumed | None | 63.7 | 129.7 | 38.7 |
| GLEC v3.1 "end-user" | 2023 | 70% assumed | Included | 72.7 | 148.0 | 44.1 |
| Clean Cargo 2025 | 2025 | Actual TEU-km | Not confirmed | 63.8 | 131.8 | 37.3 |
| Clean Cargo 2025, restated | 2025 | 70% assumed (÷1.20) | Not confirmed | 53.2 | 109.8 | — |

The match between 63.7 and 63.8 is a coincidence of two different bases. On a like-for-like 70% basis, the global dry average actually fell **from 63.66 (2023) to 53.16 (2025), about −16.5%**. Clean Cargo attributes this to operational adaptation to Cape routing, new efficient tonnage, slow steaming and blank sailings under overcapacity, and dual-fuel newbuilds ([Clean Cargo 2025](https://d1c2gz5q23tkk0.cloudfront.net/shrine_store/uploads/networks/3660/communication_news/13283526/261a0a69809904b51bd4272f8de9221a.pdf)). An engine that mixes GLEC v3.1 and Clean Cargo 2025 values without a basis flag will be off by about 20% before any physics is applied. The Clean Cargo methodology note confirms the switch from the 70% assumption to actual cargo data ([SFC Academy](https://academy.smartfreightcentre.org/blog/cc-methodology)).

One research note could not extract the 2025 lane table. Another read it from the "corrected August 2026" copy, which is a different file URL. The values above come from that corrected copy and should be checked against the final file.

Three further container figures in the notes should not be used. First, a secondary claim that GLEC v3.2 splits container factors into **3,000–8,000 TEU at about 9.1 and 8,000+ TEU at about 7.6 g CO2e/t-km** is unverified against the Smart Freight Centre (SFC) document ([ecofreight](https://ecofreight.co/blog/glec-v3-2-explained)). Second, a claim that GLEC uses 75–85% slot utilisation contradicts GLEC's own 70% text ([GreenCalculus](https://greencalculus.com/standards/glec-framework-logistics-emissions/)). Third, a "20–40% reefer surcharge" contradicts the roughly 2× reefer-to-dry ratio in both GLEC v3.1 (129.7/63.7 = 2.04) and Clean Cargo 2025 (131.8/63.8 = 2.07).

GLEC v3.2 (23 October 2025) refreshed its container values from the latest Clean Cargo report. Its default spreadsheet is available only to SFC members and certified tools, and v3.2 values are "expected and recommended" for 2026 inventories ([Searoutes](https://searoutes.com/en/blog/glec-framework-v3-2-2025)). The public v3.1 PDF tables are therefore the only citable GLEC numbers available today. Their reuse terms still need checking.

For non-container ships, GLEC v3.1 Table 13 gives g CO2e/t-km on HFO in three columns: TTW, WTW, and WTW with a +15% distance adjustment. The values are built from **IMO median fuel per size bin plus 10%** "to avoid a risk of underestimation". Capesize (100–200k dwt) is 3.0 / 3.5 / 4.0, VLCC 3.1 / 3.7 / 4.2, and large vehicle carriers 32.5 / 38.3 / 44.0 ([GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)). These defaults sit deliberately in the upper-middle of the fleet distribution.

### Within a size bin, vessel identity still moves intensity by ±15–25%

Within a single type and size bin, the 2018 interquartile range of EEOI divided by the median is:

- **0.21–0.33** for container ships of 2,000 TEU and above
- **0.25–0.31** for bulk carriers above 35k dwt
- **0.33–0.53** for oil tankers above 20k dwt
- **1.2–2.0** for tankers below 20k dwt

The same ship's year-on-year fluctuation is about ±10% (container), ±15% (bulk) and ±20% (tanker) ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). Four sister Handymaxes under one operator varied by 22% in EEOI in a single year ([MDPI Sustainability](https://doi.org/10.3390/su11185133)). EU MRV ranges for an 80,000 dwt ship span 2.6–14.1 g CO2/t-nm EEOI ([MDPI JMSE 2025](https://www.mdpi.com/2077-1312/13/8/1437)).

Two conclusions follow for the engine. Size-bin defaults should carry an explicit uncertainty of roughly ±15–25% for large deep-sea ships and ±50% or more for small tankers, ro-ro and ro-pax. And design modifiers such as vintage and devices, which are typically 5–15%, sit inside that noise. They should be applied cautiously, not as headline precision.

### Age acts through engine generation, not through the calendar

Ship age enters intensity through three separate channels:

- **Design vintage.** This has moved non-monotonically over time. CE Delft found new-ship design efficiency improved 22–28% in the 1980s, then deteriorated by about 10% on average after 1990. Container ships built in 1985 were about 25% better by design than those built in 2013 ([T&E/CE Delft](https://uploads.transportenvironment.org/production/files/2015040920Briefing20Historical20trends20study_FINAL.pdf?dm=1714392818)). The cause was rising design speeds. Since 2008, Panamax-and-larger container design speeds fell from about 25–27 kn to 20–22 kn ([MAN ES](https://www.man-es.com/docs/default-source/marine/tools/propulsion-trends-in-container-vessels.pdf)).
- **Engine generation.** The IMO base SFC for a slow-speed two-stroke on HFO is **205 / 185 / 175 g/kWh** for engines built before 1983 / 1984–2000 / 2001+. IMO states that "the age-related change in emissions is already captured in the SFCbase" ([IMO Table 19](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)).
- **In-service degradation.** This is mainly fouling, covered below.

Empirically, the age signal in *operational* intensity is weak and confounded. ICS found "no correlation between good ship design and attained CII values", and one sister tanker was rated D mostly because it spent half the year at anchor ([ICS MEPC 82/6/2](https://www.ics-shipping.org/submission/mepc-82-6-2-key-drivers-of-the-cii-rating-system/)). Among bulk carriers, D/E ratings tracked idle days (120–216 per year) more than vintage ([Intercargo MEPC 82/6/27](https://www.intercargo.org/wp-content/uploads/2024/09/MEPC-82-6-27-Rev.pdf)).

Nautilus should therefore represent age only through the build-era SFC baseline in the modelled tier. Taking 2001+ as 1.00, the 1984–2000 era is about 1.06× and pre-1983 about 1.17×. An optional design-era factor could cover 2000s high-speed container designs. The engine should not apply a linear "% per year of age" factor, because no evidence-based rate exists. It should also not use CII ratings as a vessel modifier, because CII is distorted by idle time and ignores payload.

### Devices, wind assist and engine type are vessel attributes, not defaults

Engine type matters most at the extremes. A modern slow-speed two-stroke burns 175 g/kWh, a medium-speed four-stroke 185, and a legacy steam turbine about 340 ([IMO Table 19](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). The steam-turbine figure largely explains the spread within the LNG-carrier segment.

Retrofits deliver smaller gains:

- Hydrodynamic devices typically deliver **2–8%** each. A Mewis duct measured 7.5% in sea trials ([MDPI JMSE 2022](https://www.mdpi.com/2077-1312/10/3/388)). PBCF delivers about 3–4% in tank tests, and less when combined with a rudder bulb ([PBCF FAQ](https://www.pbcf.jp/en/faq-en/)).
- Air lubrication delivers **3–13%**, and rotor sails 1–12% per rotor ([ICCT](https://theicct.org/wp-content/uploads/2021/06/Rotors_and_bubbles_2019_05_12.pdf)).
- The best independent wind-assist datum is Lloyd's Register's verification of three rotor sails on a Kamsarmax. Across eight voyages they saved **9.1% net propulsion fuel on average**, with 21% on one windy North Pacific voyage ([Lloyd's Register](https://www.lr.org/en/knowledge/press-room/press-listing/press-release/2025/lloyds-register-advisory-verifies-the-performance-of-anemoi-rotor-sails-on-tr-lady-kamsarmax/)).

Few container ships carry wind assist, and its benefit depends heavily on route and season. These effects should enter only through vessel-specific flags with conservative central values, or through primary fuel data that already includes them.

## Speed, load and routing decide how much of the baseline is burned

### Speed is the strongest operational lever, but the cube law has limits

Near design speed, propulsion power scales roughly with speed cubed, so fuel per mile scales with speed squared. ICCT puts it as "a 10% decrease in cruise speed reduces hourly fuel use by almost 30%" ([ICCT](https://www.rapporteur.com/content/uploads/sites/2/2020/02/ICCT-shipping.pdf)). Sea-Intelligence's operational model gives **+2.2% voyage fuel per +1% speed**, and +14% for going from 16 to 17 kn ([Ship Technology](https://www.ship-technology.com/news/weekly-data-red-sea-crisis-could-quadruple-co%E2%82%82-emissions-from-ships/)). That implies an effective power exponent near 3.2.

Slow steaming since 2008 accounts for about **two-thirds of shipping's efficiency improvement**. Average speeds fell about 10%, saving over 1 million barrels a day of oil ([IEA](https://www.iea.org/commentaries/how-the-shipping-sector-could-save-on-energy-costs)). The reversal in 2024 shows the same lever working the other way. Average container speeds rose 9.8% quarter on quarter, and 12,000–17,000 TEU ships averaged 15.4 kn in January 2024 ([Maritime Executive/Xeneta](https://maritime-executive.com/index.php/article/red-sea-diversions-surge-container-shipping-emissions-reports-xeneta)).

The cube law holds "only near the ship's design speeds". Regressions on in-service data often find exponents below 3, sometimes below 2. Psaraftis and Lagouvardou attribute those low exponents mainly to omitted variables rather than to physics ([DTU Orbit](https://orbit.dtu.dk/en/publications/ship-speed-vs-power-or-fuel-consumption-are-laws-of-physics-still)). An oil-tanker fleet study likewise found fuel use less sensitive to speed at observed speeds ([Adland et al. 2020](https://ideas.repec.org/a/eee/transe/v140y2020ics1366554520306232.html)).

The correct engineering response is to keep n = 3 for main-engine power, as the Fourth IMO Study does, and to model the effects that weaken the per-mile saving at slow speed explicitly:

- Auxiliary and boiler loads accrue per hour, so they grow as voyages get longer.
- SFOC rises at low engine load.
- Weather and fouling margins are larger in relative terms at low speed (see below).

A total-fuel calculation of ME(v)·t + AE·t + boiler·t captures this naturally. A shortcut that simply scales a lane factor by v² does not.

Just-in-time arrival is the speed lever at the end of a voyage. The IMO/GIA containership study found a mean **14.16% fuel saving from optimising speed over the whole voyage**, 5.90% from optimising the last 24 hours and 4.23% from the last 12 hours ([IMO](https://www.imo.org/en/mediacentre/pages/whatsnew-1718.aspx)). A secondary report's 8.5% / 6.5% / 3.2% should give way to the IMO's own figures. Ships spend 5–10% of their time waiting to enter port ([GIA JIT Guide](https://wwwcdn.imo.org/localresources/en/OurWork/PartnershipsProjects/Documents/GIA-just-in-time-lores.pdf)). In voyage-chartered tramp trades, the "utmost despatch" and demurrage incentives reward sailing fast and then waiting. BIMCO and Nautilus Labs estimate that charter-party reform could cut emissions by 15–20% ([Splash247](https://splash247.com/bimco-and-nautilus-labs-white-paper-calls-for-revision-of-charter-party-frameworks/)), but that figure comes from reform advocates rather than measurement.

For Nautilus without AIS, a practical speed proxy is the scheduled port-to-port transit time divided into the route distance. This is an inference, but it requires only data that carriers publish.

### Utilisation and allocation can swing per-unit results more than physics

Hull resistance grows less than proportionally with cargo. At constant speed, power scales with displacement to the power 2/3, or in IMO's AIS form with (T/T_ref)^0.66 in draught ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). The draught exponent of 0.66 and the speed exponent of 3 are quoted directly in the IMO full report. One note flagged them as unverified; that flag can be dropped.

Fuel per tonne-km is therefore roughly inversely proportional to load factor. A bulker going from half to full cargo roughly doubles the tonnes carried while raising propulsion power by only about 1.4×, which cuts fuel per tonne-km by about 30% (own illustrative calculation). Container ships usually run out of slots before they run out of deadweight. That makes the conversion from tonnes to TEU a separate and powerful assumption. GLEC's default is **10 t per TEU, with 6 t for light cargo and 14.5 t for heavy** ([Climatiq ISO 14083 guide](https://www.climatiq.io/docs/guides/working-with-climatiq-data/compliance-and-certifications/iso-14083/iso-14083-v3)). The same ship's fuel therefore yields per-tonne intensities that differ by 2.4×. Converted at 10 t/TEU, Clean Cargo's 63.8 g CO2e/TEU-km becomes about **6.4 g CO2e/t-km WTW** (own calculation).

Empty and ballast running is where ISO 14083 compliance and intuition diverge most. The standard requires "all GHG-emitting activities due to loaded and empty trips (including diversionary and/or out-of-route distance)" to be included ([CLECAT ISO 14083 guide](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)). The magnitudes are large:

- Ballast voyages produced **nearly 40% of crude-tanker CO2** in a study of 2,491 ships ([TR-D 2025](https://www.sciencedirect.com/science/article/abs/pii/S1361920925003293)).
- A UCL sample dominated by bulkers put 44% of emissions in ballast ([UCL 2015](https://www.seacargocharter.org/wp-content/uploads/2020/10/UCL-2015-Understanding-the-Energy-Efficiency-Operational-Indicator-Main.pdf)).
- A laden-only calculation therefore understates tramp tanker and bulk intensity by **about 1.6–1.8×**.
- For containers, empty boxes travel on the same ships. Sea-Intelligence's estimate that 41% of container TEU-miles were empty comes from trade press and is unverified ([Maritime Optima](https://maritimeoptima.com/maritime-news/41-percent-of-container-transport-is-running-empty)). Even so, it shows that whether empty TEU sit in the denominator materially changes intensity per loaded TEU.

EU MRV handles ballast the way ISO intends: ballast legs carry zero transport work but full fuel ([Veson](https://help.veson.com/veslink/veslink-mrv-reporting-relevant-datasets)). MRV's per-ship CO2 per transport work therefore spreads ballast fuel over laden work automatically.

### Routing and distance conventions carry a hidden ±15%, and chokepoints carry ±60%

ISO 14083 permits Great Circle Distance (GCD) or Shortest Feasible Distance (SFD). It requires the same distance basis for the intensity and for the activity. For maritime it lists a distance adjustment factor of **SFD × 1.15** when only actual distance is known ([CLECAT](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)).

The sources describe this 15% in apparently opposite directions:

- GLEC-derived container factors are "based on planned distances and a −15% distance adjustment should be applied if actual distances are used" ([Climatiq](https://www.climatiq.io/data/emission-factor/cca54b44-835f-4f61-ae53-a3698a0c0442)).
- A GLEC tutorial writes SFD = actual × 0.85 ([Dcycle](https://code.dcycle.io/guides/emissions/glec-tutorial)).
- A calculator site calls it a 15% uplift over GCD ([Green Calculus](https://greencalculus.com/calculators/scope-3-cat-4-sea-freight-calculator/)).

These are one rule seen from two sides, and the Green Calculus description is wrong for sea. Clean Cargo intensities are measured per *actual* sailed kilometre. Multiplying them by 1.15 converts them to per-*SFD*-kilometre intensities, which is what GLEC's "end-user" column does. Applying an end-user value to SFD activity needs no further adjustment. Applying it to actual sailed distance requires taking the uplift back out (×0.85). Applying any of it to GCD is wrong for sea, because GCD ignores continents. One detail is unresolved: GLEC v3.1's end-user/aggregate ratios are 72.7/63.7 = 1.141 and 44.1/38.7 = 1.140, not 1.15. Either the DAF is applied to a component or there is a rounding convention, and this should be verified.

Chokepoint choice dominates any detour ratio. Rerouting Asia–Mediterranean services via the Cape added about **5,800 nm (+62%)**. Voyage emissions rose **63% year on year for Far East–Mediterranean and 23% for Far East–North Europe** ([Maritime Executive/Xeneta](https://maritime-executive.com/index.php/article/red-sea-diversions-surge-container-shipping-emissions-reports-xeneta)). UNCTAD put a Singapore–Rotterdam round trip via the Cape at **more than 70%** higher GHG ([Engine Online](https://engine.online/news/red-sea-disruptions-can-raise-vessels-ghg-emissions-by-more-than-70-pc-unctad-585c)). ITF estimated +42% at-sea emissions per vessel and +67% for the fleet needed to keep a weekly service ([ITF-OECD](https://www.itf-oecd.org/sites/default/files/repositories/red-sea-crisis-impacts-global-shipping.pdf)). Sea-Intelligence's 260–354% figures are worst-case scenarios, not measurements.

As of mid-October 2026, **63% of Far East–Europe capacity was back on Red Sea loops** ([The Loadstar](https://theloadstar.com/shippers-stressing-over-risks-from-suez-canal-and-red-sea-transits/)). The return is reversible, because attacks resumed under a 23 September 2026 advisory ([gCaptain](https://gcaptain.com/container-shipping-returns-to-suez-despite-rising-red-sea-risks/)). Panama cut daily slots again from September 2026 ([Container News](https://container-news.com/panama-canal-cuts-daily-transit-slots-amid-reduced-rainfall/)). Passage choice must therefore be an explicit, date-stamped attribute of each service, not a global default. There is also a subtle trap. Clean Cargo's 2025 lane factors were measured largely on Cape-routed Asia–Europe services and per actual kilometre. Applying them to a Suez-based SFD understates a Cape-routed shipment's distance by roughly a third.

Two further routing effects matter for point-to-point estimates:

- **Transshipment.** Hub-and-spoke routing concentrates cargo on efficient mainliners but adds feeder legs, extra distance and terminal moves of about **16–19 kg CO2 per TEU** ([Budiyanto et al.](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7970895/)). Direct services on small, under-filled ships can be "significantly less environmentally friendly" ([Golnar & Beškovnik](https://hrcak.srce.hr/en/308890)). Under ISO 14083 each sea leg is its own transport chain element (TCE) with its own size-dependent intensity and SFD, plus a hub operation category (HOC) per move.
- **ECA avoidance.** On the North American ECA, ships used evasion routes on 39% of 420 modelled routes, falling to 29% after IMO 2020 ([TRID](https://trid.trb.org/View/1500755)). As European waters become continuous ECA, the incentive is disappearing. ECA avoidance is a reason actual distance exceeds SFD, not something to model by default.

### Port time, auxiliary load and reefers add hourly emissions that speed models miss

At berth and at anchor, main engines stop but auxiliary engines and boilers keep running. Port phases produced **10–25% of transpacific container-ship emissions** from 2017 to 2023 ([Frontiers in Marine Science](https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2023.1308981/full)). Pandemic congestion raised ship emissions at four container ports by **79%** on average ([JMSE 13(4):812](https://www.mdpi.com/2077-1312/13/4/812)). Anchorage produces 34–36% of Panama Canal-area CO2 ([JMSE 13(10):1888](https://doi.org/10.3390/jmse13101888)). Container ships, cruise ships and oil tankers have the smallest share of their emissions in normal cruising ([IMO Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)).

The Fourth IMO Study supplies the modelled-tier inputs. It defines phases by speed over ground, distance from port and engine load, and gives auxiliary-engine and boiler kW by type, size and phase. For a 14,500–19,999 TEU ship, the auxiliary load is **1,400 / 1,950 / 3,600 / 2,300 kW** at berth / anchor / manoeuvring / sea, and the boiler load is 630 kW in port ([IMO Table 17](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). Under ISO 14083, ship idling and auxiliary-engine operation belong to the sea transport operation ([CLECAT](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)). Terminal equipment belongs to the hub. Where shore power is used, berth auxiliary energy becomes grid kWh × the grid emission factor.

Reefers are the one auxiliary load that changes a shipment's intensity by multiples. Measured draw is about **2.7 kW per TEU (±60%)**, revised down from 3.6, with 4.4–8.6 kW per unit depending on setpoint. Chilled cargo draws more than frozen ([Fitzgerald et al., Energy Policy](https://www.sciencedirect.com/science/article/abs/pii/S0301421510009158)).

A physics check confirms Clean Cargo's roughly 2× reefer factor. At 2.7 kW per TEU, 24 hours a day and about 200 g/kWh auxiliary SFC, a reefer TEU burns about 13 kg of fuel per day, or about 50 kg CO2e WtW. At 16 kn (about 710 km/day), that is roughly **+70 g CO2e/TEU-km**, almost exactly Clean Cargo's reefer-minus-dry gap of 68 (own calculation, inputs from Fitzgerald, [IMO Table 19](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf) and [GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)). The CLECAT guide's worked example uses a **1.17 reefer uplift** from a Universidad de los Andes study ([CLECAT](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)). That example illustrates the allocation method and is not a default. Its value is incompatible with both measured fleet data and physics.

## Fuel and engine choice swing well-to-wake results more than hull or weather

### Fossil oil factors agree; WTT, GWP set and slip create the spread

The CO2 conversion factors are identical across IMO, FuelEU and GLEC: **HFO 3.114, LFO 3.151, MDO/MGO 3.206, LNG 2.750 t CO2/t fuel** ([Veson FuelEU](https://help.veson.com/imos/imos-fueleu-maritime-calculator); [MMMCZCS](https://www.zerocarbonshipping.com/files/countdown-nzf-3_lca-guidelines_figures.pdf)). WtW results diverge through three choices:

- **Well-to-tank value for HFO:** 13.5 g/MJ in FuelEU against 16.8 in the 2024 IMO LCA guidelines.
- **GWP set:** FuelEU uses AR4, IMO AR5, GLEC v3.1 AR6, and ISO 14083 Annex K reportedly AR5.
- **Methane-slip assumption** for LNG.

FuelEU HFO comes out at about 91.7 g CO2e/MJ WtW against **95.5 for VLSFO in the IMO LCA and GLEC v3.1**. That is a 4% spread for the same molecule, set only by the framework (own calculation; [GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)). GLEC v3.1 gives VLSFO 3.84 and HSFO-with-scrubber 3.73 kg CO2e/kg WtW. A secondary listing of GLEC v3.2 gives a lower WTT of 0.61 kg/kg against v3.1's 0.68 ([Climatiq v3.2](https://www.climatiq.io/data/emission-factor/ef137b3f-d626-402b-93b5-a50acfb3c2e0)). That change needs confirming.

The IMO LCA default values are explicitly "not... formally approved". MEPC 84 sent default fossil WTT factors to MEPC 85 (30 November–3 December 2026) ([ABS MEPC 84 Brief](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2026/ABS-MEPC-84-Brief.pdf)). Every factor Nautilus stores must therefore carry its framework, version and GWP set.

The fleet is still oil-dominated. HFO plus gas oil was about 92.5% of fuel mass in 2024 ([Drewry](https://www.drewry.co.uk/maritime-research-opinion-browser/imo-dcs-2024-a-reality-check-for-shipping)). HSFO was 38.7% of Singapore's record 56.2 Mt of 2025 bunker sales ([Ship & Bunker](https://shipandbunker.com/news/apac/456201-analysis-singapore-annual-bunker-sales-reach-new-record-high-in-2025)). The correct default is residual fuel, split into VLSFO and scrubber-HSFO. Bio-blends such as B24 should be modelled as mass-weighted mixtures.

Alternative fuels span a wide range. In GLEC v3.1, fossil methanol is 100.6 g CO2e/MJ, grey ammonia 121.0 and grey hydrogen 132.0, all *worse* than VLSFO. Bio-methanol (16.4), HVO (16.1) and FAME (22.2) cut emissions by 75–85% ([GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf); [IFPEN/CMA CGM](https://www.ifpenergiesnouvelles.fr/sites/ifpen.fr/files/inline-images/20250310_IFPEN_CMACGM_ok.pdf)). For book-and-claim, Clean Cargo uses fossil-baseline intensities to avoid double counting ([SFC Academy](https://academy.smartfreightcentre.org/blog/cc-methodology)). Nautilus should do the same. Under book-and-claim the physical lane factor stays fossil, and the claimed reduction is a separately evidenced adjustment.

### LNG engine family is the largest single fuel parameter

Methane slip varies more than tenfold by engine. The FuelEU defaults are **0.2%** for high-pressure Diesel-cycle two-strokes, **1.7%** for low-pressure Otto two-strokes and **3.1%** for low-pressure Otto four-strokes. The IMO 2024 defaults are 0.15% / 1.7% / 3.5% ([ABS](https://ww2.eagle.org/content/dam/eagle/regulatory-news/2025/RN%20-%20European%20Commission%20Guidelines%20-%20Actual%20Methane%20Slip%20Factors%20-%2019Dec.pdf)). ICCT's FUMES plume campaign measured **6.4% mean slip on 18 low-pressure dual-fuel four-stroke ships** and recommends a default of at least 6% ([ICCT](https://theicct.org/pr-real-world-methane-emissions-from-lng-fueled-ships-are-higher-than-current-regulations-assume-new-study-finds-jan24/)). The LNG industry disputes the method. Onboard tests sometimes find slip *below* the defaults: about 0.7% on slow-speed Otto engines and 1.1% on one medium-speed engine ([DNV](https://www.dnv.com/news/2025/eu-guideline-for-reporting-and-verifying-actual-methane-slip-for-fueleu-and-eu-mrvets/)).

With FuelEU inputs and AR5 GWPs, LNG's WtW comes to about:

- **76 g CO2e/MJ** for HPDF (−17% against FuelEU HFO)
- **84** for LPDF two-stroke
- **91** for LPDF four-stroke at the 3.1% default (parity with HFO)
- **108** at the FUMES 6.4% (+18%)

These are own calculations following the [IMO LCA TtW formula](https://www.zerocarbonshipping.com/files/countdown-nzf-3_lca-guidelines_figures.pdf). GLEC v3.1 already tabulates LNG by engine family, with TTW of 58.8 (Diesel), 67.5 (Otto slow-speed) and 77.6 (Otto medium-speed) g CO2e/MJ including slip ([GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)).

Nautilus should key LNG factors by engine family (ME-GI / X-DF / four-stroke dual-fuel / steam). It should accept certified actual slip values, which the EU now permits ([DNV](https://www.dnv.com/news/2025/eu-guideline-for-reporting-and-verifying-actual-methane-slip-for-fueleu-and-eu-mrvets/)), and expose FUMES-level slip as a sensitivity rather than a default. Methane slip is also priced: EU ETS covers CH4 and N2O from 2026 ([European Commission](https://climate.ec.europa.eu/eu-action/transport-decarbonisation/reducing-emissions-shipping-sector_en)).

### Minor gases and scrubbers are small but must be explicit

The minor items:

- **N2O** is **1.45%** of shipping CO2e ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)), matching the default of 0.00018 g N2O/g fuel × 265. It must always be included, and it becomes the dominant non-CO2 risk for ammonia.
- **Black carbon** would add about **6.8–7.1%** at GWP100 = 900. It belongs to an optional, informative ISO annex through the GLEC/CCAC methodology ([GLEC v3.1](https://knowledgeplatform.ecta.com/wp-content/uploads/2024/10/GLEC_FRAMEWORK_v3_23_10_24_B.pdf)), so Nautilus should report it separately and never inside the CO2e total.
- **Refrigerant leakage** was **18.2 Mt CO2e in 2018**. Reefer containers contributed about 4 Mt of that, from 6 kg charges losing 15% a year ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). That is about 1.6 t CO2e per reefer-year, roughly 5% on top of a reefer's power-related emissions (own calculation). GLEC assigns reefer refills to the transport operation, not the hub.
- **Scrubbers** cost **1–4%** extra fuel, with most estimates at 1.5–3% ([CE Delft via Hydrocarbon Engineering](https://www.hydrocarbonengineering.com/clean-fuels/13082019/use-of-heavy-fuel-oil-with-scrubbers-will-have-positive-effect-on-global-co2-emissions); [EGCSA](https://www.egcsa.com/the-facts-about-the-environmental-impact-of-exhaust-gas-cleaning-systems/)). GLEC's lower WTT for HSFO almost offsets this (own calculation: 94.4 against 95.5 g/MJ). A scrubber flag that switches to the HSFO factor plus a default +2% fuel is adequate, keeping in mind that the evidence base is industry-funded.

### The SFOC load curve matters only at very low load

The Fourth IMO Study models main-engine SFC as a parabola in load with its minimum near 80% MCR. It applies low-load corrections below 20% MCR and treats auxiliary engines and boilers as load-independent ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)).

The commonly cited coefficients, CF_L = 0.455·L² − 0.710·L + 1.280, could not be read from the PDF, where the equation is an image. They give a factor of about 1.00 at 78% load, **1.11 at 30%, 1.16 at 20% and 1.21 at 10%**. One note's "+28% at 10% load" is an arithmetic error; the formula gives +21%.

The practical effect is a few percent at slow-steaming loads (30–50% MCR) and a large effect only when a ship is drifting or waiting. The UK DfT model judged part-load effects "less significant within normal operating ranges" ([DfT](https://assets.publishing.service.gov.uk/media/67e184a470323a45fe6a7030/dft-maritime-emissions-model-framework.pdf)). Two things need checking before coding: the coefficients themselves, and whether IMO's separate low-load emission-factor multipliers (Table 20) apply to CO2 as well as to pollutants. Applying both to CO2 would count the low-load penalty twice.

## Weather and fouling are real but already inside every default

### Weather adds 10–15% on average and is already in the IMO multiplier

Naval architects design with a **15–20% sea margin** over calm-water power, set "according to tradition" rather than calculation. Noon-report analysis finds the margin falls as speed rises, waves dominate it, and the wind component is "negligible on average" ([NTNU](https://ntnuopen.ntnu.no/ntnu-xmlui/handle/11250/2350635)). Added resistance in a seaway is about 15–30% of total resistance ([UMP review](https://journal.ump.edu.my/jmes/article/download/10286/3466/45889)).

The Fourth IMO Study applies **+15% power offshore (η_w = 0.867) and +10% within 5 nm of the coast (η_w = 0.909)**. FMI's STEAM model rejects a flat uplift and computes wave resistance instead ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf); [Jalkanen et al.](https://acp.copernicus.org/articles/12/2641/2012/)). One research note swaps the η values between weather and fouling. The IMO text assigns 0.867 and 0.909 to weather and 0.917 to fouling.

Currents are a direction-dependent ±1–8% per leg. Gulf Stream routing saves 7.4% eastbound and 4.5% westbound ([Chang et al.](https://faculty.nps.edu/pcchu/web_paper/Chang_2013_JN.pdf)). Model studies attribute 1–4% of a 2–12% routing saving to currents ([VISIR, GMD 2019](https://gmd.copernicus.org/articles/12/3449/2019/)). Weather routing typically saves 2–5%, about 2% on coastal routes, with vendor claims up to 10% ([StormGeo](https://origin-www.stormgeo.com/solutions/shipping/articles/is-weather-routing-really-worth-it/); [Pole Star](https://www.polestarglobal.com/?p=1389)). Those savings are measured against a constant-speed great-circle baseline that ships rarely sail.

For a point-to-point estimator, currents roughly cancel over round trips, and routing benefits are already in fleet factors. Neither should be modelled by default. Lane-direction and seasonal weather factors are a later refinement, worth adding only once Nautilus has a modelled tier to calibrate them against.

### Fouling ranges from +2% to +110%, but the default should stay at 9%

The physics of fouling is well established. Laboratory and CFD work on the Schultz severity scale gives these power penalties at 15 kn:

| Condition | Power penalty at 15 kn |
|---|---|
| As-applied coating | +2% |
| Light slime or deteriorated coating | +9–11% |
| Heavy slime | +18–21% |
| Small calcareous fouling | +31–35% |
| Medium calcareous fouling | +47–54% |
| Heavy calcareous fouling | +76–86% |

([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf); [Schultz 2007](https://pubmed.ncbi.nlm.nih.gov/17852068/); [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf))

CFD for a 230 m container ship gives +66% with 5 mm barnacles at 20% coverage, and +107.5% under heavy calcareous fouling. A fouled propeller alone adds about 20% delivered power ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)). The relative penalty is larger for slow, long, full-form ships and smaller at high speed, so slow steaming *increases* fouling's share. Fouling builds fastest during idle periods in warm coastal water. GloFouling's five-year model of a bulk carrier that is never cleaned burns **30% more fuel than an always-clean hull in equatorial service and 22% more in the Mediterranean** ([GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf)).

The fleet-level figures conflict because they measure different things:

| Figure | Source | What it actually measures | Role in Nautilus |
|---|---|---|---|
| +9% resistance (η_f = 0.917), varies by type and size | [IMO Third/Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf) | Fixed fleet assumption inside a model validated against MRV | Modelled-tier central value |
| +7% average (2–11%) | Olmer et al./ICCT SAVE, in [IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf) | Age- and drydock-dependent main-engine power | Dynamic option once drydock dates are known |
| +10.3% fuel (heavy slime, fleet-typical) | [Schultz et al. 2011](https://www.usna.edu/NAOE/_files/documents/Faculty/schultz/Schultz%2C%20Bendick%2C%20Holm%2C%20Hertel%20-%20Economic%20Impact%20of%20Biofouling%2C%202011.pdf) | US Navy destroyer class against a smooth hull | Corroborates the low end |
| About 6% speed loss (≈ +18% power) | Jotun, via [Maritime Executive](https://maritime-executive.com/corporate/proactive-measures-needed-to-improve-hull-performance) | Vendor fleet data; per-year versus per-docking-interval framing is ambiguous | Upper sensitivity |
| 19% of emissions (198 Mt) | Swain et al., in [GloFouling 2022](https://testbiofouling.imo.org/wp-content/uploads/2024/05/GHG-report.pdf) | Back-of-envelope abatement potential against a perfectly smooth fleet | Not a default |
| +20–30% average | [2025 scenario model](https://www.sciencedirect.com/science/article/pii/S0141118725004559) | "Moderate fouling" scenario, not a measurement | Upper sensitivity |

The research note on biofouling proposes a fleet-average φ of 0.10–0.15. This report recommends keeping IMO's **9% as the central modelled value, with a documented uncertainty band of about 5–30%**. The reason is calibration. The IMO model, combining 15% weather and 9% fouling (together about 1.153 × 1.09 ≈ 1.26 over calm-water, clean-hull power), reproduced EU MRV fuel within −0.2% for bulk carriers, 6% for container ships and 3% for tankers ([IMO Executive Summary](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20Executive-Summary.pdf)). Raising fouling to 15% without changing anything else would break that validation and bias modelled fuel upward by about 5%.

The combined 1.26 is also larger than the traditional 15–20% design sea margin that is meant to cover *both* weather and fouling. That the model still matches MRV implies offsetting assumptions elsewhere, such as reference power, the speed-power correction (η_vw) and AIS draught. The lesson for the engine is to treat the *product* η_w·η_f as a calibrated quantity and to fit it against MRV, not to trust either factor individually.

Fouling becomes a primary-data driver only where performance data exist. ISO 19030 compares speed loss against a clean-hull reference ([iTeh ISO 19030-1](https://standards.iteh.ai/catalog/standards/iso/ab3bfa13-c590-4028-856b-c0d1ea2f2bf0/iso-19030-1-2016)). Noon-report methods have a noise floor of about 7% ([Chinese Journal of Ship Research](https://english.ship-research.com/en/article/doi/10.19693/j.issn.1673-3185.04395)), so fouling below about 5% cannot be resolved from them. A modelled upgrade could follow Uzun et al.'s growth model, which uses cumulative idle days weighted by sea-surface temperature, time since coating and coating type. It was validated at +32% frictional resistance after one year on a tanker ([Uzun et al. 2019](https://strathprints.strath.ac.uk/70041/1/Uzun_etal_OE_2019_Time_dependent_biofouling_growth_model_for_predicting_the_effects_of_biofouling.pdf)). Its coefficient tables are still to be extracted. Dry-docking produces larger fuel step-changes than in-water cleaning, at a typical 2–7% per cleaning event ([Adland et al. 2018](https://snf.no/en/publications/2018/the-energy-efficiency-effects-of-periodic-ship-hull-cleaning/)). AIS-detectable shipyard stays are therefore usable reset events.

## Double counting is the engine's largest controllable error

Calculators already disagree by **42–71% for the same Shanghai–Rotterdam vessel**, largely because of WTW/TTW and other convention choices ([Sea-Intelligence](https://sea-intelligence.com/images/press_docs/ss679/20240827_-_Sea-Intelligence_Sunday_Spotlight_679_Press_Release.pdf)). Every adjustment Nautilus layers on a factor therefore needs a guard. The table lists the specific traps the notes expose, each with the rule that prevents it.

| Risk | How it happens | Guard rule |
|---|---|---|
| Weather on top of defaults | Adding a sea-state uplift to a GLEC, IMO-derived or Clean Cargo factor that already contains average weather | Weather multipliers apply only inside the modelled tier's calm-water power calculation |
| Fouling on top of defaults | Adding φ to GLEC non-container defaults (IMO medians with +9% embedded) or to measured fuel (Clean Cargo, MRV, carrier data) | Fouling applies only inside the modelled tier, and is not re-applied once the tier is calibrated to MRV |
| Fouling counted twice inside the model | Using SAVE's age-based fouling factor and the IMO static +9% together | Choose one fouling formulation per run |
| Age counted twice | Adding an age penalty on top of the build-era SFC baseline, or on top of age-driven fouling | Age enters only through the SFC baseline and an optional design-era flag |
| DAF applied twice or wrongly | Applying ×1.15 to SFD activity with GLEC "end-user" factors; applying DAF to GCD; computing model fuel on SFD and also uplifting the intensity | Store the distance basis and DAF status on every factor; an allowed-combination matrix rejects illegal pairs |
| Utilisation counted twice | Applying a load-factor correction to Clean Cargo 2025 actual-basis values, or mixing years across the 70%/actual break (1.20×) | Store the utilisation basis; correct only factors on the 70% basis |
| Empty running counted twice | Adding separate empty-repositioning legs to lane factors that already pool all voyages | Empties are inside the lane pool unless the factor is documented as excluding them |
| Ballast omitted | Laden-only modelled tramp legs (understatement of 1.6–1.8×) | Tramp TOCs compute round-trip pools; MRV-derived intensities already include ballast |
| Port hotelling counted twice | Adding port-phase auxiliary emissions to a measured lane factor, or booking ship hotelling in both the sea TCE and the hub HOC | Ship auxiliary/boiler time belongs to the sea TOC; the HOC covers terminal equipment only |
| Reefer counted twice | Applying a reefer factor and adding reefer kW; or spreading reefer energy over dry TEU and then adding a reefer factor | Reefer energy is allocated only to reefer units, through one mechanism |
| Low-load penalty counted twice | Applying both the SFOC parabola and a CO2 low-load multiplier | Verify the scope of IMO Table 20 before coding |
| Methane slip counted twice | Adding slip to GLEC LNG TTW values that already include it; counting boil-off as both cargo loss and fuel | Use slip either inside the factor or as a separate parameter, never both |
| WTT counted twice | Adding WTT to GLEC "end-user" or Clean Cargo values that are already WTW | Store TTW, WTT and WTW components separately |
| Route speed-ups counted twice | Applying a Cape speed or distance multiplier to 2025 lane factors that already reflect Cape operations | Factor metadata records the passage mix in its source year |
| Device savings counted twice | Applying ESD or wind-assist credits to primary fuel | Technology credits apply only to the default and modelled tiers |
| Conservatism stacked | GLEC's +10% over median plus Nautilus's own safety margin | Report uncertainty as a band, not as an extra multiplier |

## Mapping each driver to ISO 14083 data tiers

### Architecture: TCE decomposition, TOC keys and tier precedence

ISO 14083 "prescribes the use of primary data". It allows modelled data and then default values only with justification, and the data type used must be reported ([CLECAT](https://www.clecat.org/media/clecat-guide-to-iso-14083---greenhouse-gas-emissions-in-the-transport-sector.pdf)). Nautilus should break each point-to-point shipment into sea TCEs: origin port, each transshipment hub, then destination port. Each TCE is keyed on the ISO sea TOC attributes:

- vessel type
- size class
- freight condition (ambient, temperature-controlled or mixed)
- service type (scheduled by port pair, or tramp)

Scheduled container TCEs add the lane or port pair. Each hub adds a HOC. Distance is SFD from a sea-route graph with explicit passage choices, such as Suez/Cape, Panama/Cape Horn and Malacca/Sunda. Candidate graph tools include the `searoute` package and the Searoutes API ([Searoutes docs](https://developer.searoutes.com/docs/understanding-route-types)).

Allocation is per tonne-km, using a declared tonnes-per-TEU value, with TEU-km permitted "in justified cases". The emissions pool for allocation must include empty and ballast legs and all auxiliary and idling energy. Every output records:

- data type per TCE
- factor source, version and year
- GWP set
- TTW/WTT/WTW split
- distance basis and whether DAF was applied
- utilisation basis
- passage choice with its effective date
- uncertainty band

The modelled tier follows the Fourth IMO Study recipe, which needs AIS speed and draught, register particulars, phase tables and fuel factors ([IMO Fourth GHG Study](https://wwwcdn.imo.org/localresources/en/OurWork/Environment/Documents/Fourth%20IMO%20GHG%20Study%202020%20-%20Full%20report%20and%20annexes.pdf)). It is calibrated per vessel against EU MRV annual fuel where the ship calls in the EU ([EMSA THETIS-MRV](https://www.emsa.europa.eu/thetis-mrv.html)). MRV agrees with IMO DCS to within about 1.4% ([MDPI Applied Sciences 2026](https://www.mdpi.com/2076-3417/16/6/2911)). Its annual averages carry significant uncertainty for CO2 per transport work ([IVL](https://kunskap.ivl.se/download/18.694ca0617a1de98f473cb4/1628418025667/FULLTEXT01.pdf)), so it fits best as a calibration source and as a primary datum at vessel level only.

```
Per sea TCE, pool = one vessel round trip (tramp) or vessel service rotation (scheduled):
  P_ME(t)   = P_ref · (v_t/v_ref)^3 · (T_t/T_ref)^0.66 / (η_w · η_f)    cap at 0.98·MCR; ME off if load < 7%
  FC_ME     = Σ_t P_ME(t) · SFC_base(engine, fuel, build era) · CF_L(P_ME/MCR) · Δt
  FC_AUX    = Σ_phase hours_phase · (P_AE,phase · SFC_AE + P_boiler,phase · SFC_boiler)
  FC_REEFER = N_reefer · kW_per_reefer · hours_total · SFC_AE           → allocated to reefer units only
  E_WtW     = Σ_fuel FC_fuel · EF_WtW(fuel, engine family, C_slip, GWP set) + refrigerant leakage
  I_TOC     = E_WtW(pool incl. ballast/empty) / Σ(cargo mass · SFD)   fuel on actual track, activity on SFD
  E_shipment = Σ_TCE I_TOC · m · SFD_TCE + Σ_HOC (hub intensity · m)
```

η_w = 0.867 offshore / 0.909 coastal and η_f = 0.917 are the starting values. Their product is then re-fitted per segment against MRV.

### Driver-to-tier mapping

| Driver | Default tier (how it is carried) | Modelled tier (inputs → parameters) | Primary tier | Data sources |
|---|---|---|---|---|
| Vessel type and size | TOC key; Clean Cargo lane factor (container) or GLEC v3.1 type × size bin (others) | Register: P_ref, v_ref, T_ref, MCR, TEU/dwt | Vessel identity plus carrier fuel and activity | IMO Table 61; GLEC v3.1 Tables 13–15; Clean Cargo 2025; S&P/IHS or Clarksons register |
| Lane, service, port pair | Lane factor by reporting year; port pairs as Clean Cargo publishes them | Service rotation and port calls from schedules or AIS | Carrier voyage records | Clean Cargo; carrier schedules; AIS |
| Speed | Embedded | AIS speed over ground per segment, or SFD/scheduled transit time; n = 3 | Measured fuel (implicit) | AIS provider; schedules |
| Draught and cargo load | Embedded (70% or actual) | AIS draught → (T/T_ref)^0.66 | Cargo manifest mass | AIS; carrier |
| Utilisation and t/TEU | Utilisation basis flag; 10 t/TEU (6/14.5 alternatives); empty tare about 1.9–2.0 t | Loaded TEU and empties per leg | Actual TEU-km and tonne-km | GLEC; [EcoTransIT v4](https://www.ecotransit.org/wp-content/uploads/EcoTransIT_World_Methodology_Report_Version_4_ISO14083.pdf); carrier |
| Ballast and empty legs | Embedded in lane or default pool | Round-trip pool with ballast legs | Voyage fuel including ballast | MRV; AIS; carrier |
| Distance, passage, DAF | SFD plus DAF status per factor | SFD graph; actual AIS track for fuel | Actual sailed distance (converted to SFD for reporting) | Sea-route graph; AIS; dated passage table |
| Transshipment | Separate TCE per leg plus HOC | Feeder-vessel size per leg | Carrier routing | Carrier bookings; GLEC hub values |
| Port and anchorage time | Embedded | Phase hours × auxiliary/boiler kW (IMO Table 17); shore-power switch | Berth fuel or grid kWh | IMO tables; AIS; port data |
| Reefer power | Clean Cargo or GLEC reefer factor | Reefer count × kW (about 2.7/TEU, setpoint-dependent) × hours | Metered reefer energy | Clean Cargo; Fitzgerald et al.; register plug count |
| Refrigerant leakage | Check whether included in reefer factor | 6 kg × 15%/yr × GWP per reefer-day | Refill records | IMO Fourth Study; GLEC Module 4 |
| Fuel type and WTT | Default VLSFO; framework-pinned table | Fuel per engine; bio-blend shares | Bunker delivery notes | GLEC v3.1; FuelEU Annex II; IMO LCA |
| Engine family and methane slip | GLEC LNG by engine family | C_slip by engine; FUMES sensitivity | Certified actual slip | GLEC v3.1; FuelEU; EU slip guideline |
| Age and vintage | Implicit | SFC_base by build era; optional design-era flag | Implicit | IMO Table 19; register build year |
| Low-load SFOC | Implicit | CF_L(load) after verification | Implicit | IMO Fourth Study Eq. 10 |
| Weather and waves | Embedded | η_w static, calibrated; later route- and season-specific | Implicit | IMO Fourth Study; MRV |
| Currents | Not modelled | Not modelled by default; speed-over-ground/through-water correction if needed | Implicit | — |
| Fouling | Embedded | η_f static; later drydock- and idle-SST-driven | ISO 19030 speed loss | Register/AIS drydock events; Uzun model |
| Devices and wind assist | Not applied | Technology flags with conservative central values | Implicit | Owner or charter data; LR/ICCT |
| Scrubber | HSFO factor | HSFO + 2% fuel | Implicit | GLEC; register scrubber flag |
| Trim | Not applied | Not applied | Implicit | — |
| N2O and black carbon | N2O in factor; BC reported separately | Black-carbon factors by fuel, engine and load | Measured (rare) | IMO Fourth Study; GLEC BC methodology |

The default tier should be built first because it covers every shipment immediately. Clean Cargo lane factors handle most container volume. The modelled tier earns its cost on feeder, transshipment, reefer-heavy and disrupted-routing shipments, where lane averages are weakest, and it needs register and AIS licences that the IMO and ICCT recipes assume ([ICCT 2017](https://theicct.org/wp-content/uploads/2021/06/Global-shipping-GHG-emissions-2013-2015_ICCT-Report_17102017_vF.pdf)). The modelled tier also lets the engine use primary data partially. A carrier that supplies vessel identity and fuel type but not fuel volume can move a shipment from the default to the modelled tier, and that upgrade must be visible in the reported data type.

## Open items to verify before coding

| # | Item | Status in the notes | Why it matters | Where to verify |
|---|---|---|---|---|
| 1 | SFOC load curve coefficients (0.455 / −0.710 / 1.280) | From memory; the PDF equation is an image; one note's +28% at 10% load is an arithmetic error (the formula gives +21%) | Low-load and waiting fuel | Fourth IMO Study Eq. 10, MEPC 75/7/15 |
| 2 | Scope of IMO Table 20 low-load factors (CO2 or pollutants only) | Unclear | Risk of double-counting the low-load penalty | Fourth IMO Study Table 20 |
| 3 | GLEC v3.2 container size splits (9.1 / 7.6 g/t-km) and the "20–40% reefer surcharge" | Low-reliability secondary sources; the surcharge contradicts the roughly 2× ratio | Default container factors | GLEC v3.2 PDF and SFC default spreadsheet |
| 4 | GLEC v3.2 licensing and reuse terms for v3.1 public tables | Spreadsheet limited to members and certified tools | Whether Nautilus can ship defaults | Smart Freight Centre |
| 5 | Sea DAF wording; v3.1 end-user/aggregate ratio of 1.14 rather than 1.15 | Direction reconciled; exact application unconfirmed | ±15% on every default-tier result | GLEC v3.2 text; ISO 14083 clause text |
| 6 | Clean Cargo 2025 lane table (corrected August 2026 copy) | Read by one researcher; another could not decode it | Container default values | Final Clean Cargo 2025 PDF |
| 7 | Clean Cargo conventions: empty TEU in the denominator, DAF inclusion, kWh per reefer plug-day, refrigerant inclusion, transshipment | Not found | Allocation, double-counting guards | Clean Cargo methods v4.0 and annexes |
| 8 | GLEC v3.2 WTT for VLSFO/MGO (0.61 against 0.68 kg/kg) | Secondary listing only | About 2% on WtW | GLEC v3.2 Module 1 |
| 9 | ISO 14083 Annex G size bins (Table G.4) and Annex K values and GWP set | Paywalled; Annex K reportedly AR5 | TOC keys; AR5 against AR6 choice | ISO 14083:2023 text |
| 10 | GLEC v3.2 10 t/TEU (6 / 14.5) | Cited through Climatiq; the GLEC PDF returned 403 to one researcher | 2.4× sensitivity per tonne | GLEC v3.2 text |
| 11 | IMO 2024 LCA default factors; fossil WTT defaults due at MEPC 85 | "Not formally approved" | WtW factor table versioning | MEPC 85 outcome (December 2026) |
| 12 | ICCT SAVE fouling and weather factor equations; Uzun growth model coefficients (t0, τ, logistic constants); Demirel 2019 diagrams | Not extracted | Dynamic fouling upgrade | ICCT 2017 supplement; Uzun et al. 2019 Tables 2–3 |
| 13 | IMO auxiliary/boiler phase tables for non-container types | Only the container table captured | Port-phase modelling for bulk and tankers | Fourth IMO Study Table 17 |
| 14 | Red Sea and Panama routing share as of the calculation date | 63% via Suez in mid-October 2026; volatile | Passage table default | Carrier advisories; Suez Canal Authority; Panama Canal Authority |
| 15 | Cape added distance for Asia–North Europe (+30–40%) | Unverified; UNCTAD's +7,000 km is the nearest sourced figure | Scenario factors | UNCTAD Review of Maritime Transport |
| 16 | Empty share of container TEU-miles (41%) | Trade press only | Allocation sensitivity | Sea-Intelligence primary |
| 17 | Typical operating speeds by segment | Only the fleet average of about 11 kn (2019) is sourced | Speed defaults when AIS is absent | Fourth IMO Study activity tables |
| 18 | Fifth IMO GHG Study status | Not located | Successor to the 2018 size-bin table | IMO |
| 19 | Independent scrubber energy penalty by system type | Industry-funded only | Scrubber flag value | Peer-reviewed literature |
| 20 | ECA application dates (Canadian Arctic and Norwegian Sea, 2026 against 2027) | Conflicting | Fuel-per-segment logic | MARPOL Annex VI amendment text |
| 21 | TR-D 2025, "Does a detailed freight emissions calculation really matter?" | 403 | Evidence on defaults against detailed calculation | [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1361920925001713) |

## Conclusion

The research moves the engineering question away from "which physical drivers are missing" and toward "which conventions are being silently mixed". Every factor Nautilus will receive at launch already contains the effects of speed, weather, fouling, port time and empty running from the year it was measured. For those effects, the most influential lines of code are not physics formulas but metadata guards: the distance basis, the utilisation basis, the GWP set, the TTW/WTW split and the routing date.

Physics belongs where averages break. Feeder and transshipment legs, reefer cargo, LNG ships with uncertain slip, tramp round trips with ballast, and shipments routed differently from the factor's source year are all cases where a lane average can be off by 30% to 2×. Fouling and weather, the drivers that sound most physical, are best treated as one calibrated constant until ship-specific drydock or performance data justify splitting them. LNG engine family and slip are the parameters most likely to be challenged in audits, and the most likely to move with MEPC 85 and EU ETS pricing.

The practical sequence follows from this. First ship a default tier with strict metadata. Then build a modelled tier calibrated against MRV, aimed at the four cases above. Upgrade fouling and weather to dynamic models only after that tier exists to test them against.
