# Metocean Conditions and Routing/Pathing as Ocean Freight GHG Emission Drivers

Research date: 2026-11-05. Scope: global. Purpose: inputs for an ISO 14083-compliant point-to-point ocean freight emissions estimator (how much weather and routing change fuel burn, and how distance and routing should be modelled).

Note on source quality: much of the quantitative material in this area comes from vendors (routing services, wind-propulsion OEMs), trade press, or secondary emissions-calculator sites. Where only secondary sources were found, this is flagged. Several primary documents (GLEC Framework v3.x PDF, ISO 15016/19030 texts, ITTC procedures, IMO 4th GHG Study) were **not** retrieved this session. The relevant items are listed under Gaps with background notes the report writer can verify.

---

## 1. Added resistance in wind and waves (sea margin, head-sea penalties, estimation methods)

### Takeaway
The industry design convention is a 15–20% "sea margin" over calm-water power to cover weather plus fouling. Added resistance in a seaway is typically 15–30% of total resistance, and the wave part dominates (the wind part is small on average). The margin is set by tradition, not ship-specific calculation, and it shrinks with speed. For a point-to-point estimator, a calm-water model plus a route/season-dependent weather uplift of roughly 10–20% is consistent with the literature. Engines that start from activity-based emission intensity factors (which already embed real-weather operation) should not add the margin again.

### Cited Findings
- A typical sea margin is 15–20% of calm-water power. Its value is "set according to tradition and some practical experience" rather than calculated for the specific ship. — [NTNU thesis, "Calculation of Service and Sea Margins"](https://ntnuopen.ntnu.no/ntnu-xmlui/handle/11250/2350635); [full text PDF](https://ntnuopen.ntnu.no/ntnu-xmlui/bitstream/handle/11250/2350635/13896_FULLTEXT.pdf?sequence=1)
- From noon-report analysis, the same thesis found that the total sea margin and its wave component both fall as speed rises, and that the wind component "seems to be negligible on average". The fouling part was modelled as a constant 15–20%, which underestimated it at low speeds. — [NTNU thesis](https://ntnuopen.ntnu.no/ntnu-xmlui/handle/11250/2350635)
- Literature reviews put added resistance in a seaway at about 15–30% of total resistance, caused mainly by added resistance in waves. — [Journal of Mechanical Engineering and Sciences (UMP) review](https://journal.ump.edu.my/jmes/article/download/10286/3466/45889); [JMSE 8(9):696](https://mdpi-res.com/d_attachment/jmse/jmse-08-00696/article_deploy/jmse-08-00696.pdf)
- A full-scale unsteady RANS (CFD) study of the KRISO Container Ship (KCS) in regular head waves quantified added resistance, speed loss and the rise in effective power and fuel consumption, at both design and slow-steaming speeds. This shows the penalty depends on speed. — [Univ. of Strathclyde / SDEWES, "Increase of Ship Fuel Consumption Due to the Added Resistance in Waves"](https://www.sdewes.org/jsdewes/pid5.0129)
- Weather-dependent fuel effects are larger on long open-ocean crossings than on short or sheltered routes. An Indonesian regional study found only about 1.39% efficiency improvement from accounting for wave height, attributed to short sailing distances. — [summary via StormGeo/Shipxy search results; see weather-routing section](https://news.shipxy.com/maritime-insights/ai-weather-routing-fuel-savings) (secondary)

### Inferences
- A defensible default for an estimator using calm-water physics (e.g. bottom-up power-curve models) is a weather/sea-state uplift of about 10–15% on fuel for open-ocean legs. A higher uplift (15–20%+) fits winter North Atlantic/North Pacific westbound legs, and a lower one (≤5–10%) fits sheltered or short-sea legs. Because the margin falls with speed, a fixed percentage likely overstates the penalty at design speed and understates it during slow steaming.
- If the engine uses GLEC/ISO 14083 default intensity factors or carrier-reported (e.g. Clean Cargo) intensities, those come from real voyages and already include average weather. An extra weather uplift would double-count unless the engine models a specific forecast or season.

### Gaps
- No primary-source numbers were retrieved for measured fuel penalties in head seas versus calm water on specific lanes, or for seasonal/regional variation (North Atlantic winter, Indian Ocean SW monsoon). Background (unverified this session): the Indian Ocean SW monsoon (June–September) produces Beaufort 6–8 conditions in the Arabian Sea and is a known cause of large speed losses on Gulf–India–Red Sea legs. Winter North Atlantic westbound passages are commonly cited as the worst case for added resistance.
- Estimation methods were not verified from primary texts this session. Background for the writer to confirm:
  - **ISO 15016:2015**: speed/power trial analysis, with corrections for wind (wind resistance coefficients), waves, current, water temperature/density, displacement and shallow water.
  - **STAWAVE-1/STAWAVE-2**: ITTC/ISO wave-added-resistance formulas. STAWAVE-1 is a simplified formula for head waves within ±45° using wave height and ship dimensions. STAWAVE-2 is a parametric method that needs the ship's main particulars and speed.
  - **ITTC 7.5-04-01-01.1**: the speed/power trials procedure, harmonised with ISO 15016.
  - **ISO 19030 (2016)**: measuring changes in hull and propeller performance from in-service data, with filtering and normalisation for wind/waves.
  - **Kwon's method (2008)**: an empirical speed-loss formula as a function of Beaufort number, heading angle, block coefficient and Froude number. It is often used in weather-routing and voyage-emission models.
  The ITTC Recommended Procedures site (ittc.info) and ISO catalogue pages should be cited directly.

---

## 2. Ocean currents (Gulf Stream, Kuroshio, Agulhas) and current-aware routing

### Takeaway
Peer-reviewed Gulf Stream studies find current-aware routing saves about 4.5–7.5% fuel at about 16 kn. Model studies on the US East Coast–Mediterranean route attribute only about 1–4% to currents, out of 2–12% total routing savings. Vendor claims for the Kuroshio are much higher (18%) but bundle currents with weather routing.

### Cited Findings
- Lo and McCord (1995): with fine-resolution Gulf Stream current estimates, average fuel savings were about 7.5% when riding favourable currents and about 4.5% when avoiding unfavourable currents, for vessels averaging 16 kn. — cited in [Chang et al. 2013, J. Navigation, "Ship routing utilizing strong ocean currents" (NPS PDF)](https://faculty.nps.edu/pcchu/web_paper/Chang_2013_JN.pdf); original: [Lo & McCord, "Routing through dynamic ocean currents: general heuristics and empirical results in the Gulf Stream region" (EconBiz record)](https://www.econbiz.de/Record/routing-through-dynamic-ocean-currents-general-heuristics-and-empirical-results-in-the-gulf-stream-region/10005115149)
- A later simulation of 96 Gulf Stream voyages reported average fuel savings of 7.4% eastbound and 4.5% westbound. — [Chang et al. 2013 (NPS PDF)](https://faculty.nps.edu/pcchu/web_paper/Chang_2013_JN.pdf)
- Chang et al. (2013) showed the Kuroshio can be exploited for time gains on transits off Taiwan/Japan. No fuel percentage was extracted from the retrieved snippets. — [Chang et al. 2013](https://faculty.nps.edu/pcchu/web_paper/Chang_2013_JN.pdf)
- VISIR model (Mannarini & Carelli, Geoscientific Model Development 2019), Chesapeake Bay–Mediterranean route: total monthly-mean least-CO2 routing savings were 2–12%, of which ocean currents contributed 1–4%. — [GMD 12, 3449–3480 (2019)](https://gmd.copernicus.org/articles/12/3449/2019/)
- NAPA (vendor) analysed a year of trans-Pacific tanker voyages and estimated an average of about 18% fuel savings per voyage from more northerly routes exploiting the Kuroshio. This combines current and weather optimisation and is not peer-reviewed. — [NAPA](https://www.napa.fi/?p=3333283)

### Inferences
- A deterministic point-to-point estimator should not model currents by default. Their effect is about ±1–8% per leg, depends on direction, and roughly averages out over round trips. Directional asymmetry (e.g. eastbound vs westbound North Atlantic, northbound Agulhas avoidance) could be an optional refinement for lane-direction factors.
- Speed through water and speed over ground differ by the current. With AIS speed-over-ground data, fuel models need current correction (as ISO 15016 does), or fuel will be under- or over-estimated on current-dominated legs.

### Gaps
- No quantitative Agulhas Current figures were found. Background: southbound/westbound ships off South Africa traditionally ride the Agulhas inshore, and northbound/eastbound ships keep offshore to avoid it (up to about 4–5 kn). This matters more since the Cape diversions (section 7), but no fuel study was retrieved.
- No peer-reviewed Kuroshio fuel percentage was retrieved.

---

## 3. Weather routing: documented savings, services, limitations

### Takeaway
Weather routing alone typically saves about 2–5% fuel on ocean crossings (up to about 10% for some container ships and voyages), and less (about 1–2%) on coastal or short routes. Most figures come from vendors or class societies, not controlled peer-reviewed trials. Combined with wind-assist, routing can contribute about 10–12 percentage points of a larger saving.

### Cited Findings
- StormGeo states that the IMO "has publicly stated that weather routing saves at least 3% in fuel consumption", and that for some vessels, such as container ships, savings rise to up to 10%. (Vendor citing IMO; the original IMO document was not retrieved.) — [StormGeo, "Is weather routing really worth it?"](https://origin-www.stormgeo.com/solutions/shipping/articles/is-weather-routing-really-worth-it/)
- Pole Star FleetWeather (vendor) case study on Suezmax tankers: savings on cross-ocean routes were roughly double those on coastal routes, with nearly 2% on coastal routes alone. — [Pole Star case study](https://www.polestarglobal.com/?p=1389)
- ABS Tier 4 case study, "Optimum Weather Routing, Evaluation of Fuel Savings": a single-voyage evaluation with an estimated saving of roughly 8–12%. The retrieved excerpt was internally inconsistent, so treat it with caution. — [ABS PDF](https://ww2.eagle.org/content/dam/eagle/publications/ship-energy-case-studies/Tier%204%20Case%20Study%20%E2%80%94%20Optimum%20Weather%20Routing,%20Evaluation%20of%20Fuel%20Savings.pdf)
- An AI-routing claim of an average 8% saving across 500 voyages (up to 15%) could not be traced to an original study. — [Shipxy](https://news.shipxy.com/maritime-insights/ai-weather-routing-fuel-savings) (low reliability)
- VISIR model, Atlantic case: 2–12% monthly-mean savings including currents. — [GMD 2019](https://gmd.copernicus.org/articles/12/3449/2019/)
- NAPA/Norsepower/Sumitomo study (2023): on North Atlantic routes, routing plus rotor sails gave a 28% efficiency improvement, of which about 12% came from routing. Across six routes the combined average CO2 cut was 19%, with routing contributing about 10%. — [Maritime Executive](https://maritime-executive.com/article/study-rotor-sails-and-routing-can-cut-emissions-by-one-quarter)
- Commentators caution that headline percentages depend heavily on route, ship type and weather, so comparisons across studies need care. — [ShipUniverse](https://www.shipuniverse.com/tech/a-wind-system-promises-8-fuel-savings-what-happens-on-the-wrong-route-wrong-ship-and-wrong-weather/)
- Commercial providers referenced in the sources: StormGeo, Pole Star FleetWeather, NAPA Voyage Optimization, Syroco. — sources above

### Inferences
- Limitations: savings are measured against a counterfactual baseline (often the great-circle route at constant speed) that ships rarely sail, so vendor savings are probably overstated relative to typical practice. Liner schedules and port windows limit how far a ship can deviate. Short-sea routes see little benefit. Routing can also add distance: the least-fuel route is often longer than the great circle.
- For an estimator, weather routing matters mainly as one reason actual sailed distance exceeds SFD (see section 6). Fleet-average intensity factors already reflect whatever routing is used.

### Gaps
- No peer-reviewed controlled before/after fleet trial of weather-routing savings was retrieved.
- The IMO's original "at least 3%" statement was not located (possibly MEPC.1/Circ.684 or the SEEMP guidelines).

---

## 4. Wind-assisted propulsion (WAPS) and its interaction with wind conditions by route

### Takeaway
Independently verified rotor-sail savings average about 9–10% net propulsion fuel on a Kamsarmax bulker, with route-level results up to about 21% on windy North Pacific voyages. Early single-rotor trials gave about 2.6%. Savings depend strongly on route and season: windy high-latitude beam-wind lanes give the most, and trade lanes with weak or head winds give little.

### Cited Findings
- Lloyd's Register Advisory verified Anemoi's performance model on the Kamsarmax TR Lady (three 24 m rotor sails). Over eight voyages, savings averaged 1.9 t fuel/day and 7.0 t CO2/day (well-to-wake), equal to a 9.1% average net propulsion fuel and emissions saving. Anemoi had predicted about 10%. — [Lloyd's Register press release (2025)](https://www.lr.org/en/knowledge/press-room/press-listing/press-release/2025/lloyds-register-advisory-verifies-the-performance-of-anemoi-rotor-sails-on-tr-lady-kamsarmax/); [Ship & Bunker](https://shipandbunker.com/news/world/400576-lr-verifies-anemois-wind-propulsion-saving-19-mtday-of-bunkers)
- On the same ship, one 22-day North Pacific voyage averaged about 21% net propulsion fuel savings, showing strong route dependence. — [Lloyd's Register](https://www.lr.org/en/knowledge/press-room/press-listing/press-release/2025/lloyds-register-advisory-verifies-the-performance-of-anemoi-rotor-sails-on-tr-lady-kamsarmax/)
- Norsepower's 2015 trial on the Ro-Ro Estraden (one small rotor, North Sea) measured 2.6% fuel savings, with the rotor switched on and off at random intervals for validation. — [Marine Log](https://www.marinelog.com/?p=7560)
- Norsepower and Syroco (2025, vendor claim) reported savings of up to 21% per voyage. — [Riviera / search results](https://www.rivieramm.com/news-content-hub/a-year-of-testing-shows-9-average-fuel-and-emissions-savings-for-rotor-sails-84919) (vendor)
- NAPA/Norsepower/Sumitomo: rotor sails plus routing gave 28% on North Atlantic routes and 19% on average across six routes (about 9 points from the sails). — [Maritime Executive](https://maritime-executive.com/article/study-rotor-sails-and-routing-can-cut-emissions-by-one-quarter)
- "Wrong route, wrong ship, wrong weather" can sharply erode claimed savings. — [ShipUniverse](https://www.shipuniverse.com/tech/a-wind-system-promises-8-fuel-savings-what-happens-on-the-wrong-route-wrong-ship-and-wrong-weather/)

### Inferences
- For ISO 14083 estimates, WAPS effects should come in through vessel-specific or carrier-specific intensity data, not a generic factor. Few container ships have WAPS, and savings vary from about 0% to 20%+ by lane and season.

### Gaps
- No IWSA fleet statistics or bound4blue/suction-wing or kite measured savings were found this session.
- No container-ship-specific measured WAPS data was found. Container ships are high-speed with limited deck space, so savings are expected to be lower.

---

## 5. Shallow water, canals (squat), and ice navigation

### Takeaway
Shallow and restricted water increases resistance and squat, both of which scale strongly with speed. Ships slow down in canals (e.g. about 8–9 kn in Suez), which limits the fuel penalty. For voyage-level estimates these are second-order effects compared with distance and speed. Ice adds resistance and constrains speed, but no robust fuel figures were found.

### Cited Findings
- Squat is roughly proportional to the square of speed: halving speed cuts squat to about 25%. — [Marine Insight](https://www.marineinsight.com/?p=1862104)
- Model tests found squat insensitive to depth-to-draft ratio for depth Froude number Fnh < 0.4, and increasing with H/T above that. — [TransNav](https://www.transnav.eu/html,789.html)
- Restricted depth increases frictional resistance because flow around the hull is constrained, so more power is needed for a given speed. — [Marine Insight, Schlichting's method](https://www.marineinsight.com/marine-navigation/schlichtings-method-shallow-water-effect-on-ship-resistance/)
- A Pomeranian Bay study links shallow-water added resistance to speed reduction and higher fuel consumption. — [Jurnal Teknologi (UTM)](https://journals.utm.my/jurnalteknologi/article/download/2477/1919/6062)
- New Suez Canal CFD/model study: speeds up to 9 kn could be used with no adverse effects. — [Univ. of Strathclyde thesis](https://stax.strath.ac.uk/concern/theses/hq37vn641)
- Northern Sea Route operations need ice class, experienced crew, routing and possibly icebreaker escort, which adds cost and complexity. Delays can erase the distance advantage. — [ShipUniverse, "Northern Sea Route 2025: more voyages, same hard limits"](https://www.shipuniverse.com/news/northern-sea-route-2025-more-voyages-same-hard-limits/)

### Inferences
- Shallow-water and canal effects are small relative to total voyage fuel for deep-sea legs, because canal transits are short and slow. A canal adds waiting/anchorage time (auxiliary engine and boiler fuel) more than propulsion fuel. Port/canal waiting time is a more material modelling item than squat.

### Gaps
- No quantitative percentage for shallow-water fuel penalties or for ice-navigation fuel increase was found from reliable sources. A calculator site's "10–20% more fuel in ice" was discarded as unsourced. Background: ISO 15016 includes a shallow-water correction (Lackenby/Raven method), and the Finnish-Swedish Ice Class Rules define the power requirements behind ice-class ships' heavier hulls and higher installed power.

---

## 6. Route/pathing: actual sailed distance vs great-circle, sea-route tools, GLEC/ISO 14083 distance guidance

### Takeaway
ISO 14083 and GLEC v3.x use Shortest Feasible Distance (SFD) for sea transport, not great-circle distance (GCD, used only for air), normally computed with route-planning software over a sea-route network. GLEC-based sources describe a 15% gap between planned/SFD and actual sailed distance. Default GLEC sea intensity factors are tied to planned distance, with a −15% adjustment (×0.85) when applied to actual distances. Secondary sources disagree on the direction of the 15%, so the primary GLEC v3.2 text must be checked.

### Cited Findings
- GLEC v3.1 (p. 22, quoted by Climatiq): "SFD represents the shortest practical route between two places taking into account the real operating conditions". SFD is "typically found using route planning software". GCD is used for air and SFD for all other modes. — [Climatiq freightv3 ISO 14083 guide](https://www.climatiq.io/docs/guides/understanding/freightv3-ISO14083)
- Where an actual distance is supplied, it must be converted to SFD "using an appropriate Distance Adjustment Factor (DAF)". — [Climatiq freightv2 ISO 14083 guide](https://www.climatiq.io/docs/guides/understanding/freightv2-ISO14083)
- GLEC-based maritime DAF: SFD = route (actual) distance × 0.85. Road is × 0.95 and air is GCD − 95 km. — [Dcycle GLEC tutorial](https://code.dcycle.io/guides/emissions/glec-tutorial) (secondary)
- Climatiq container-ship factors (citing GLEC): "This factor is based on planned distances and a -15% distance adjustment should be applied if actual distances are used." — [Climatiq emission factor example](https://www.climatiq.io/data/emission-factor/cca54b44-835f-4f61-ae53-a3698a0c0442)
- Contradiction/possible confusion: a calculator site says GLEC publishes a distance-adjusted value with "a roughly 15% uplift for out-of-route sailing" over great-circle port-to-port distance. Its provenance is weak. — [Green Calculus](https://greencalculus.com/calculators/scope-3-cat-4-sea-freight-calculator/)
- The current GLEC Framework version is v3.2 (October 2025), per a secondary source. — [FleetRabbit](https://fleetrabbit.com/article/logistics-scope-3-emissions-oem-top-5-tips) (secondary; verify at smartfreightcentre.org)
- Sea-route network tools distinguish route types, e.g. Searoutes' API documentation on route types, including options to avoid certain passages and areas. — [Searoutes developer docs, "Understanding route types"](https://developer.searoutes.com/docs/understanding-route-types)
- Geometry: in one example, the rhumb line is 3,932 nm versus 3,804 nm great circle, a 3.4% difference. — [Eniram dev blog](https://eniramltd.github.io/devblog/2015/01/12/geodetic_calculations.html)
- Great-circle routes are the usual reference for ocean-crossing voyage planning, but weather routing departs from them. — [TransNav 2020 (DOAJ)](https://doaj.org/article/61c8b5ac1c434c20a4abd97ffc235790)
- Arctic example: the NSR is "frequently presented as a 30–40% shorter alternative to Suez based on great-circle geometry". A 2025 paper benchmarking corridor routes questions this. — [arXiv 2512.01076](https://arxiv.org/html/2512.01076v1)

### Inferences
- Recommended engine design:
  - Compute SFD port-to-port on a sea-route network graph, not GCD. Open-source tools include the `searoute` Python/JS package (a Eurostat-derived marine network), Searoutes API, Dataloy, BLM-Shipping, Netpas and AtoBviaC.
  - Carry explicit passage choices (Suez/Cape, Panama/Cape Horn, NSR, Malacca/Sunda/Lombok, Kiel, ECA-aware).
  - If using GLEC default intensities, which are tied to planned distance/SFD, do not apply a further uplift.
  - If the user supplies actual AIS sailed distance with GLEC default factors, apply ×0.85.
  - If using bottom-up fuel models on SFD, an uplift of about 1.15 (actual/SFD ≈ 1/0.85 ≈ 1.18) approximates real sailed distance. This interpretation is consistent with both "directions" of the 15% once the baseline is clear.
- GCD understates SFD substantially on lanes that must go around continents (Asia–Europe via Suez or Cape). A GCD fallback should never be used for sea.

### Gaps
- The primary GLEC Framework v3.x PDF was not retrieved this session. The exact DAF wording and value for sea (and whether v3.2 changed it) must be confirmed from smartfreightcentre.org. ISO 14083:2023 clause text on distance (SFD/GCD, and the requirement to state the distance method) was also not retrieved.
- No AIS-based study of trade-lane "detour ratios" (actual sailed / SFD or / GCD) was found. The Transport Canada AIS distance table might be a lead: [Transport Canada M12 table](https://tdih-cdit.tc.canada.ca/en/addendum-tables-2024/M12).

---

## 7. Chokepoints and diversions (Red Sea/Suez vs Cape, Panama drought, Arctic NSR)

### Takeaway
The 2024–2025 Red Sea crisis rerouted most Asia–Europe container capacity via the Cape. For Asia–Mediterranean this added about 5,800 nm (+about 60%), and for Asia–North Europe about 3,000–3,500 nm (about +30–40%). Higher speeds and smaller, less efficient ships raised voyage GHG by 23% (Asia–North Europe) to 63% (Asia–Med) in Xeneta's index, and by over 70% per round trip in UNCTAD's Singapore–Rotterdam example. As of September–October 2026, carriers are returning to Suez: about 63% of Far East–Europe capacity was on Red Sea loops by mid-October 2026. The return is partial, the security situation is deteriorating (Houthi–Saudi conflict, renewed attacks advisory of 23 September 2026), and reversal is possible. Panama had drought restrictions in 2023–2024 and again from September 2026. The NSR saved about 24–30% distance for Shanghai–Rotterdam, but it remains a niche summer route.

### Cited Findings — Red Sea/Suez vs Cape (2024 impacts)
- Xeneta Carbon Emissions Index (Q1 2024): 107.5 points (Q1 2018 = 100), up 15.2% QoQ. Far East–Mediterranean emissions rose 63% YoY and Far East–North Europe 23%. — [Maritime Executive, 24 Apr 2024](https://maritime-executive.com/index.php/article/red-sea-diversions-surge-container-shipping-emissions-reports-xeneta)
- Xeneta: the Far East–Mediterranean average voyage was 9,400 nm in Q4 2023. The Cape diversion adds about 5,800 nm (stated as +60.7%; the arithmetic is actually +61.7%), to about 15,200 nm. Global average ocean distance per container rose 11% vs the start of 2023. — [Maritime Executive](https://maritime-executive.com/index.php/article/red-sea-diversions-surge-container-shipping-emissions-reports-xeneta)
- Average speed rose 9.8% QoQ in Q1 2024. 12,000–17,000 TEU ships averaged 15.4 kn in January 2024, the highest since June 2022. The global average was still above 15 kn in mid-April 2024. Average vessel size on the trade fell 5.1% to 15,160 TEU. — [Maritime Executive](https://maritime-executive.com/index.php/article/red-sea-diversions-surge-container-shipping-emissions-reports-xeneta)
- Clarksons Research: the average speed of the largest container ships jumped above 16 kn after mass diversions began in mid-December 2023. — [Lloyd's List / search results](https://lloydslist.com/LL1148016/Diversions-drive-increased-emissions)
- UNCTAD (Feb 2024): a Singapore–Rotterdam round trip via the Cape could raise GHG emissions by over 70% vs Suez. The Cape adds about 7,000 km (14–24 days). For a large container ship, a 1% speed increase raises fuel consumption by 2.2%. — [Engine Online, 27 Feb 2024](https://engine.online/news/red-sea-disruptions-can-raise-vessels-ghg-emissions-by-more-than-70-pc-unctad-585c)
- Sea-Intelligence: going from 16 to 17 kn raises CO2 by about 14%. Some smaller vessels deployed on the route emit up to 141% more CO2 per TEU than ULCVs. Combined worst-case factors could raise CO2 by 260% (North Europe) and 354% (Mediterranean). These are scenario upper bounds. — [Engine Online](https://engine.online/news/red-sea-disruptions-can-raise-vessels-ghg-emissions-by-more-than-70-pc-unctad-585c)
- OceanScore AIS analysis: Cape routing roughly tripled bunker consumption on some voyages, citing speed rises from 16 to 20 kn. This is an extreme case. — [Splash247](https://splash247.com/?p=199726)
- INVERTO: about 13.6 Mt of extra CO2 over four months (equal to about 9 million cars). — [AJOT](https://www.ajot.com/news/red-sea-diversions-spew-carbon-emissions-equal-to-9-million-cars)

### Cited Findings — Red Sea/Suez current status (as of Nov 2026)
- Maersk made its first "structural" Suez return on 15 January 2026. Some services were pulled back to the Cape in January and March 2026. — [Carra Globe](https://carraglobe.com/red-sea-carrier-return-2026/)
- March 2026: after a US-Israel strike campaign on Iran, analysts judged a large-scale 2026 return unlikely. — [Air Cargo News, Mar 2026](https://www.aircargonews.net/supply-chains/2026/03/box-lines-unlikely-to-return-to-suez-canal-in-2026-following-middle-east-strikes/)
- In its Q2 2026 results, Maersk's CEO said conditions for a full 2026 return were in place, conditional on stability. — [Kuehne+Nagel news](https://mykn.kuehne-nagel.com/news/article/maersk-sees-full-suez-canal-return-by-2026-as)
- Suez Canal Authority: container-ship net tonnage for January–August 2026 was 72.1 Mt, up 54.2% from 46.7 Mt in January–August 2025. — [gCaptain](https://gcaptain.com/container-shipping-returns-to-suez-despite-rising-red-sea-risks/)
- September 2026: Maersk and Hapag-Lloyd (Gemini) moved AE5, AE11, AE12 and ME2 from the Cape back to Suez, joining AE15 and AE19, for six Gemini services via Suez. — [gCaptain](https://gcaptain.com/container-shipping-returns-to-suez-despite-rising-red-sea-risks/)
- 16 September 2026: COSCO's 24,188 TEU OOCL Portugal (Ocean Alliance NEU2) made COSCO's first southbound Suez transit since the crisis began. 39 ships (2.3 Mt net) transited that day. The SCA says CMA CGM, Maersk, MSC, Hapag-Lloyd and COSCO have all returned "to varying degrees". — [gCaptain](https://gcaptain.com/container-shipping-returns-to-suez-despite-rising-red-sea-risks/)
- 15 September–15 October 2026 survey: 63% of Far East–Europe capacity (5.5M of 8.7M TEU) was deployed on loops transiting the Red Sea. Five of the top-10 carriers resumed in that month. Evergreen and ZIM were the main holdouts. Another source also lists ONE, HMM and Yang Ming as not returned (as of its writing). — [The Loadstar](https://theloadstar.com/shippers-stressing-over-risks-from-suez-canal-and-red-sea-transits/); [Carra Globe](https://carraglobe.com/red-sea-carrier-return-2026/)
- Security: in early September 2026, Houthi forces captured Mocha and moved onto islands around Bab el-Mandeb. Their declared blockade has so far been limited to Saudi vessels. A US advisory of 23 September 2026 said attacks on commercial ships had resumed. Escalating Houthi–Saudi conflict was reported around 12–18 October 2026. — [gCaptain](https://gcaptain.com/container-shipping-returns-to-suez-despite-rising-red-sea-risks/); [Carra Globe](https://carraglobe.com/red-sea-carrier-return-2026/); [ForwarderNews, 18 Oct 2026](https://www.forwardernews.com/news/2026-10-18-red-sea-houthis-and-egypt-s-saudi-vote)
- Conflicting figure: a June 2026 report said container transits were still about 60% below pre-attack levels. This predates the September return wave. — [GoSShips](https://www.gosships.com/p/container-lines-still-refuse-to-sail)
- Early 2026 context: S&P Global research (20 Feb 2026) on Red Sea shipping reopening. — [S&P Global](https://www.spglobal.com/market-intelligence/en/news-insights/research/2026/02/red-sea-shipping-reopens)

### Cited Findings — Panama Canal
- The drought forced daily transit restrictions from July 2023 (an average of 32/day at first). Draft limits were tightened, with 44 ft kept for most ships during the crisis. — [gCaptain](https://gcaptain.com/severe-drought-forces-panama-canal-to-restrict-number-of-daily-vessel-transits); [Engine Online](https://engine.online/news/panama-canal-suspends-special-and-daily-auctions-amid-severe-drought-52dc)
- Restrictions eased in mid-2024: daily slots rose to 35 and maximum draft returned to 48 ft (Neopanamax). — [Green Worldwide](https://www.greenworldwide.com/panama-canal-authority-increases-transit-volume/); [Splash247](https://splash247.com/?p=204498)
- 2026: the Panama Canal Authority announced a new El Niño-linked cut from about 36 to 32 average daily transits: Neopanamax slots to 9 and Panamax slots to 25 from 3 September 2026, then 23 from 15 September. Implementation of the 48 ft maximum draft was postponed to 2 September 2026. — [Container News](https://container-news.com/panama-canal-cuts-daily-transit-slots-amid-reduced-rainfall/); [Fruit Today](https://fruittoday.com/en/panama-canal-to-cut-daily-vessel-transits-from-september-amid-el-nino-related-drought/)

### Cited Findings — Arctic / Northern Sea Route
- 2025 season: about 103 full transits by 88 vessels and about 3.2 Mt of cargo. The season was about three weeks shorter than 2024 because ice formed early in the east. There were about 15 container-ship transits (mostly Chinese operators). — [ShipUniverse](https://www.shipuniverse.com/news/northern-sea-route-2025-more-voyages-same-hard-limits/); [Cyprus Shipping News, 25 Sep 2026](https://cyprusshippingnews.com/2026/09/25/record-year-on-the-northeast-passage-but-arctic-shipping-remains-very-limited/); [India Shipping News](https://indiashippingnews.com/?p=79954)
- Distance saving Shanghai–Rotterdam: about 2,750 miles and about 7 days shorter, per PBS. A German source puts NSR Rotterdam–Shanghai 24% shorter than via Suez. Industry outlets cite about 3,000 nm and about 15 days. — [PBS NewsHour](https://www.pbs.org/newshour/science/china-has-a-new-short-cut-thanks-to-melting-arctic-ice); [trans.info](https://trans.info/de/noerdliche-seeroute-2025-416944)
- Major Western carriers (e.g. Maersk after its one-off Venta Maersk trial) avoid the NSR. — [gCaptain](https://gcaptain.com/china-turns-to-arctic-shortcut-while-major-carriers-steer-clear)

### Inferences
- The estimator should treat the Suez/Cape choice as an explicit, date-stamped routing parameter per service, not a global default. As of November 2026 the correct default for Asia–Europe container cargo is mixed: about 60–65% of capacity via Suez, with the rest via the Cape (carrier-dependent). It may change abruptly given the Bab el-Mandeb escalation.
- Per-TEU emissions for Cape routing rise more than the distance alone suggests (+30–60%), because of speed-ups (fuel roughly scales with speed², i.e. about 2.2% per 1% speed per UNCTAD) and smaller, older tonnage. Intensity factors measured on pre-2024 Suez routings understate Cape-routed shipments.
- For Panama-restricted periods, route alternatives (Suez for Asia–US East Coast, US land bridge via West Coast ports + rail, or Cape Horn) should be scenario options. No quantitative emission figures for Panama diversions were retrieved.

### Gaps
- No primary Clarksons/Drewry/Sea-Intelligence 2026 data on the share of Asia–Europe tonnage still on the Cape at end-October/November 2026 was retrieved beyond the 63% figure. No November 2026 carrier advisories were found.
- No quantification of emissions from Panama drought diversions (e.g. LPG/container ships rerouting via Suez/Cape) was retrieved.
- Asia–North Europe added distance (about 3,000–3,500 nm, about +30–40%) is widely cited but was not confirmed from a primary source this session. UNCTAD's "about 7,000 km" (about 3,800 nm) for Asia–Europe is the closest sourced figure.

---

## 8. Emission Control Areas and ECA-avoidance routing

### Takeaway
ECA avoidance (sailing longer routes to minimise distance inside ECAs and burn cheaper HSFO outside) is common in the literature. On the North American ECA, ships used evasion strategies on about 39% of 420 modelled routes (falling to about 29% after IMO 2020). This raises total fuel and CO2. New ECAs: Mediterranean SOx ECA effective 1 May 2025; Canadian Arctic and Norwegian Sea ECAs adopted at MEPC 82 (entry into force 1 March 2026, limits likely from 1 March 2027); North-East Atlantic ECA adopted at MEPC 84 (entry into force 1 September 2027, SOx limit likely from 1 September 2028).

### Cited Findings
- Fagerholt et al. (Transportation Research Part C, 2015): operators "will often choose to sail longer distances to avoid sailing time within ECAs", which on some routes "might give a considerable increase in the total amount of fuel consumed and the CO2 emissions". — [DTU Orbit PDF](https://backend.orbit.dtu.dk/ws/files/127119667/Maritime_routing_and_speed_optimization_with_emission_control_area_regulations_revised_Dec_22_2014.pdf); [SINTEF](https://sintef.brage.unit.no/sintef-xmlui/handle/11250/2474461)
- North American ECA study (TR Part E): across 420 routes covering 21 ports, ships adopted an evasion strategy on 39.05% of routes, declining to 29.05% after 2020 (IMO 2020 global 0.5% cap narrowed the price gap). Evasion increases total pollutant emissions. — [TRID record](https://trid.trb.org/View/1500755)
- Tan et al. (TR Part E, 2022): modelled a coastal ship's "evasion strategy" detour, which shortens distance inside the ECA and lengthens it outside. — [IDEAS/RePEc](https://ideas.repec.org/a/eee/transe/v164y2022ics1366554522002058.html)
- Li et al. (Marine Development, 2024): sailing-pattern optimisation between ports inside and outside ECAs is economically beneficial on over 76% of 204 routes. The key drivers are the share of distance inside the ECA and the fuel price ratio. Longer distances partly offset ECA benefits. — [AlphaGalileo](https://www.alphagalileo.org/en-gb/Item-Display/ItemId/259271); [EurekAlert, 4 Jun 2025](https://www.eurekalert.org/news-releases/1086273)
- Asia–Europe liner study: if a Mediterranean ECA is established, a considerable share of ships would reroute around it, with smaller ships more likely to do so. — [search result summary; Peeref record](https://peeref.com/works/19906946)
- Mediterranean SOx ECA in effect from 1 May 2025 (0.10% S limit, or an equivalent scrubber). — [ABS ECA page](https://ww2.eagle.org/en/rules-and-resources/regulatory-updates/emission-control-areas.html); [Manifold Times FOBAS update](https://www.manifoldtimes.com/news/fobas-update-on-mediterranean-sulphur-oxides-emission-control-area-eca-sox/)
- Canadian Arctic and Norwegian Sea ECAs (MEPC.392(82)): entry into force 1 March 2026, 0.10% S. Some sources give 1 March 2027 for the SOx/PM requirements taking effect, a date conflict likely explained by the 12-month gap between entry into force and application. The Norwegian Sea ECA starts at 62°N and covers the Norwegian EEZ. — [DNV](https://www.dnv.com/news/2025/new-ecas-for-the-canadian-arctic-norwegian-sea-and-north-east-atlantic-ocean/); [ABS](https://ww2.eagle.org/en/rules-and-resources/regulatory-updates/emission-control-areas.html); [Manifold Times](https://www.manifoldtimes.com/news/dnv-new-ecas-for-the-canadian-arctic-norwegian-sea-and-north-east-atlantic-ocean/)
- North-East Atlantic ECA (MEPC.407(84)): entry into force 1 September 2027, with the 0.10% SOx limit applying from 1 September 2028. — [ABS](https://ww2.eagle.org/en/rules-and-resources/regulatory-updates/emission-control-areas.html); [Manifold Times](https://www.manifoldtimes.com/?p=70046)

### Inferences
- ECA boundaries matter to an emissions engine in two ways.
  1. **Fuel type per leg segment.** Inside an ECA, ships use 0.10% S fuel (MGO/ULSFO, or HSFO with a scrubber). The GHG difference is small, but it matters for well-to-tank factors and for SOx/PM if reported.
  2. **Detours.** These are mostly relevant for short-sea and coastal legs that border ECAs. As ECAs spread (Med 2025, Norwegian Sea/Canadian Arctic 2026–27, NE Atlantic 2027–28), European waters become almost continuously ECA, which removes the incentive to evade.
- An SFD-based engine should not model ECA evasion by default (SFD is the shortest feasible route). It could flag that real sailed distance on US East/Gulf coast or Baltic/North Sea legs may be longer for non-scrubber ships.

### Gaps
- No primary MARPOL Annex VI amendment text was retrieved to resolve the 2026/2027 date conflict for the Canadian Arctic/Norwegian Sea application dates.
- No quantified per-route distance or CO2 penalty of ECA evasion (e.g. % extra distance) was retrieved beyond route counts.

---

## 9. Transshipment and hub-and-spoke routing

### Takeaway
No study was found that directly compares per-TEU CO2 for hub-and-spoke (with transshipment) versus direct services. The evidence is indirect. Direct services are faster but can be "significantly less environmentally friendly" when they use smaller ships with low utilisation. Hub-and-spoke concentrates cargo on large, efficient mainliners but adds feeder legs, extra distance and extra port handling. Terminal handling is about 16–19 kg CO2/TEU per move in one terminal-layout study.

### Cited Findings
- Golnar and Beškovnik (2023), Asia–Northern Adriatic: direct dedicated container services are time-efficient but "significantly less environmentally friendly". Smaller ships and lower speed raise CO2 per transported TEU, especially at low cargo-space utilisation. — [Hrčak](https://hrcak.srce.hr/en/308890); [PDF](https://hrcak.srce.hr/file/445870)
- Tran and Lam (2022), CO2 in a global container shipping network: most emissions occur in a small number of key hubs that attract many vessel calls. — [IDEAS/HAL](https://ideas.repec.org/p/hal/journl/hal-04444812.html)
- Container terminal operations: about 16–19 kg CO2/TEU depending on layout (parallel vs perpendicular). — [Budiyanto et al. 2021, PMC](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7970895/)
- A supply-chain-wide study evaluates total costs and CO2 across deep-sea, port, feeder and inland legs for regional-port vs hub routing (Liverpool/Asia–Europe case). Per-TEU figures were not extracted. — [MDPI Logistics 9(3):103](https://mdpi.com/2305-6290/9/3/103)
- Pearl River Delta hub-and-spoke: using barge feeders between feeder and hub ports is promoted as a CO2 reduction. — [TU Delft repository](https://repository.tudelft.nl/file/File_e64d34bc-a601-4552-9465-8694219df2ed)

### Inferences
- ISO 14083 handles this through transport chain elements (TCEs) and hub operation categories. A transshipped container should be modelled as two or more sea TCEs (mainline + feeder, each with its own vessel-size-dependent intensity and its own SFD) plus a hub/terminal emission per transshipment move. A single port-to-port SFD with one mainliner intensity would understate emissions on feeder-dependent lanes.
- Extra distance from hub routing comes from geometric deviation (e.g. Rotterdam→Algeciras→US Gulf vs direct). The engine should compute SFD per leg via the actual hub rather than origin–destination SFD.
- The Gemini Cooperation's hub-and-spoke design (2025-) is a live example. Carriers claim it offers better schedule reliability; no emissions data was found.

### Gaps
- No quantitative per-TEU comparison of hub-and-spoke vs direct service, and no global average transshipment incidence or extra-distance factor, was found. Background (unverified): about 25–30% of global port container throughput is transshipment (Drewry/UNCTAD figures typically cited); confirm against UNCTAD Review of Maritime Transport.
- UNCTAD Review of Maritime Transport 2024/2025, Clarksons, Drewry and DNV reports were not retrieved directly. Their data on tonne-mile growth due to diversions (e.g. Clarksons' estimate of the tonne-mile uplift from Red Sea/Panama in 2024) should be pulled for the final report.
