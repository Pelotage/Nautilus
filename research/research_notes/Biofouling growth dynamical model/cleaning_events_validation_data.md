# Cleaning/Maintenance Events, Event Inference from Free Data, and Validation Data for a Biofouling Growth Model

Research date: 2026-11-05. These notes extend `research_notes/Ocean freight emission drivers/biofouling_hull_condition.md` (called "prior notes" below) and do not repeat what it already establishes. The prior notes already cover:
- Schultz severity scales.
- The GloFouling 2022 proactive vs reactive scenarios.
- The Uzun 2019 model form.
- Townsin AHR (new ship about 113–129 µm; about 20–40 µm/yr deterioration).
- ISO 20679 and the existence of the BIMCO standard.
- The qualitative Adland 2018 result.
- The regional regulations.

Several fetches failed (the Uzun 2019 PDF tables and a Frontiers grooming paper both timed out), so some gaps carry over.

---

## (a) Effect of each maintenance event type on model state

### Takeaway
No event resets the hull to "hydraulically smooth".
- **Dry-docking with full blast and recoat:** recovers the most performance. Adland et al. 2018 measured about 17% lower daily fuel, against about 9% for underwater hull cleaning, on eight identical Aframax tankers.
- **What a fresh coat leaves behind:** a large residual penalty from as-applied paint, weld seams and docking-block areas. One full-scale measurement found about 26% skin-friction drag above smooth for 2.5 years after a sand-blast and full recoat, with no fouling present.
- **In-water cleaning:** removes fouling but leaves coating roughness, and can leave calcareous remnants. Gentle, frequent cleaning has been shown not to damage coatings. High-force reactive cleaning is reported to risk damage.

### Cited Findings

**Recovery by event type: Adland, Cariou, Jia & Wolff (2018)**
- *J. Cleaner Production*, DOI 10.1016/j.jclepro.2017.12.247.
- Data: noon reports from 2012–2016, eight identical Aframax crude tankers.
- Method: before–after and difference-in-differences estimators.
- Result: dry-docking reduced daily fuel consumption by about 17% and underwater hull cleaning by about 9%. The two effects are statistically different.
- The efficiency gain was larger in laden than in ballast condition.
- Sources: [IDEAS/RePEc abstract (HAL hal-03732129)](https://ideas.repec.org/p/hal/journl/hal-03732129.html); [SNF](https://snf.no/en/publications/2018/the-energy-efficiency-effects-of-periodic-ship-hull-cleaning/)
- A 2026 MDPI JMSE article summarises this study as a "9% to 17%" fuel reduction depending on cleaning type. [MDPI JMSE 14(2):160](https://www.mdpi.com/2077-1312/14/2/160)
- **Conflict:** the prior notes cite 2.1–3.2% savings per additional cleaning from an NHH thesis, and roughly 7% for combined hull and propeller cleaning on an Aframax (Riviera). Adland's 9%/17% are fleet-specific, before/after effects that include accumulated fouling, so they are not a universal per-event constant.

**Combined hull and propeller cleaning, Aframax case (Riviera)**
- Three propeller cleanings plus one hull cleaning cut mean added resistance from 44% to 31% over the docking interval.
- Nine propeller cleanings plus one hull cleaning gave about US$2.4M in savings over five years.
- [Riviera](https://www.rivieramm.com/news-content-hub/how-to-achieve-a-lsquocleanrsquo-fuel-saving-of-us2m-between-dry-dockings-56269)

**Residual roughness after a full dry-dock (Hutchins et al., MARINE 2025)**
- Authors: Univ. Melbourne, ITS Surabaya, PT Samudera, USNA/Schultz.
- Hull sand-blasted and fully recoated in March 2022. A measurement window was installed 69 m from the bow, and five campaigns have been run.
- Result: about 26% skin-friction drag penalty against an ideal smooth hull, nearly constant over the first 2.5 years after re-entry.
- Dive inspections and surface scans showed no fouling build-up.
- The penalty is attributed to baseline roughness from paint application (dominant), docking-block areas and weld seams.
- [MARINE 2025 abstract](https://marine2025.cimne.com/event/contribution/d56a1bba-ce56-11ef-94cb-000c29ddfc0c)

**AHR across docking cycles (AkzoNobel, via Maritime Executive)**
- AHR increases during dry-docking cycles depend on several factors, with substrate preparation (whether the vessel is blasted) a key one.
- AkzoNobel's newer method predicts AHR at out-docking after a coating scheme is applied, and over the following cycle.
- One AkzoNobel case gave averages of about 70 µm at out-docking and 85 µm at in-docking, about 3 µm/yr degradation.
- These figures came from a search snippet; the full page fetch timed out. **[VENDOR]** [Maritime Executive](https://maritime-executive.com/corporate/new-predictions-for-hull-roughness)
- This is far below Townsin's historical 20–40 µm/yr (prior notes). Modern coatings on a well-managed hull may accumulate much less roughness than the 1980s data imply.

**In-water cleaning effect on coatings: Oliveira & Granhag (2020)**
- *Biofouling* 36(3):332–350, DOI 10.1080/08927014.2020.1762079.
- Tested a biocidal antifouling (AF) coating and a biocide-free foul-release (FR) coating for one year with an immersed waterjet.
- Cleaning was monthly or bi-monthly, at maximum wall shear stress up to 1.3 kPa and jet stagnation pressure 0.17 MPa.
- Neither coating showed apparent damage or wear.
- The AF coating needed bi-monthly cleaning to stay at incipient slime. The FR coating stayed at a similar fouling level even without cleaning.
- [Chalmers record](https://research.chalmers.se/en/publication/517294); [full text](https://research.chalmers.se/publication/517294/file/517294_Fulltext.pdf)

**Grooming vs high-force cleaning (Swain et al., Frontiers in Marine Science 2022)**
- Argues for routine rather than reactive cleaning.
- High-force removal may damage the coating, and calcareous shells can become trapped in the cleaning device and cause further damage.
- [Frontiers in Marine Science (fmars.2021.808549)](https://frontiersin.org/articles/10.3389/fmars.2021.808549/pdf). Only the search snippet was read; the full-text fetch failed.

**Quantifying cleaning damage: SERDP-funded test method**
- Aims to quantify how underwater hull-cleaning tools affect paint thickness, and therefore service life.
- Also measures copper and zinc biocide release and solids loading during cleaning. No results were found.
- [SERDP-ESTCP project](https://serdp-estcp.mil/projects/details/8c767146-5030-438d-aebf-f2ee2cc25798); related test device patent: [US 11313846 B1](https://mtec-sc.org/patents/US-11313846-B1)

**Coating renewal on a Great Lakes vessel**
- Prior notes cite Transport Canada 2022: about 5% fuel reduction from coating renewal.

### Inferences
- **Proposed state vector for the dynamical model:**
  - R_coat: coating and substrate roughness, as AHR or k_s.
  - F_hull: biofouling severity or coverage.
  - F_prop: propeller roughness or fouling.
  - B: biocide or coating "age" that modulates the growth rate.
- **Suggested event mapping** (my synthesis; parameter values are judgement anchored to the citations above):
  - **Full blast and recoat (dry-dock):**
    - F_hull goes to 0.
    - R_coat resets to an as-applied value. This is not zero: about 70–150 µm AHR, or k_s about 30 µm on the Schultz "as-applied" scale. The Hutchins result shows the residual drag can still be large.
    - B resets to new.
    - Usually F_prop resets too (polished in dock).
  - **Spot repair or partial repaint (dry-dock without full blast):**
    - F_hull goes to 0.
    - R_coat only partially resets: it keeps the inherited roughness and adds a fraction of new paint layers. AkzoNobel identifies blasting as a key influence.
    - B is partially renewed.
  - **Reactive in-water cleaning:**
    - F_hull drops to a residual, for example the remaining barnacle base plates noted in prior notes.
    - R_coat is unchanged, or increases slightly if cleaning forces are high.
    - B may be reduced. I found no quantified data.
  - **Proactive grooming:** F_hull returns to near slime level, with no coating damage at low forces (Oliveira & Granhag).
  - **Propeller polishing:** F_prop resets to a "well-polished" level. This leaves blade-edge damage and cavitation erosion, which are not modelled here.
- **Calibrating the reset magnitude:** Adland's 9% vs 17% suggests in-water cleaning recovers roughly half of what dry-docking recovers on tankers.

### Gaps
- I found no published measurement of in-water cleaning *accelerating* later fouling through biocide-layer removal. Oliveira & Granhag found no damage at low forces. The SERDP project results were not found.
- I found no quantitative split of residual post-cleaning penalty between barnacle base plates and coating roughness.
- I did not retrieve a full-text AHR-per-docking-cycle dataset for full blast vs spot blast. The AkzoNobel numbers come from a search snippet.

---

## (b) Typical event schedules and regulatory constraints

### Takeaway
- **Class requirement (IACS UR Z3):** at least two bottom examinations in each 5-year special survey period, one at the special survey, with no more than 36 months between examinations. A 3-month extension is allowed in exceptional circumstances.
- **In-water survey:** an in-water survey (IWS) may replace one of the two dockings, generally only where a suitable high-resistance paint is applied, and subject to age limits.
- **Resulting docking patterns:** either about 30-month docking (both examinations in dock) or about 60-month docking (IWS at the intermediate).
- **In-water cleaning:** increasingly needs capture and local permission (BIMCO/ICS standard).

### Cited Findings
**Bottom examinations (IACS UR Z3)**
- UR Z3.1.2: at least two examinations of the outside of the bottom in each 5-year special survey period, one concurrent with the special survey. The interval between examinations must not exceed 36 months.
- A 3-month extension is allowed in "exceptional circumstances", such as unavailable dry-dock facilities.
- UR Z3.1.4 allows longer intervals for ships in fresh water and certain harbour or non-self-propelled craft.
- Sources: [Türk Loydu IACS UR Z compilation, Jan 2023](https://turkloydu.org/pdf-files/turk-loydu-kurallari/Requirements/TL-R-Z-JAN%202023.pdf); [UR Z3 rev7 (Deutsche Flagge)](https://www.deutsche-flagge.de/de/redaktion/dokumente/dokumente-sonstige/ur-z3rev7.pdf)

**In-water survey in lieu of docking**
- UR Z3.3.1: the IWS is to provide the information normally obtained from a docking survey. It is generally considered only where a suitable high-resistance paint has been applied. [UR Z3 rev7](https://www.deutsche-flagge.de/de/redaktion/dokumente/dokumente-sonstige/ur-z3rev7.pdf)
- IMO MSC.1/Circ.1348 gives guidelines for an IWS in lieu of a dry-dock examination. [IIMS on RMI requirements](https://www.iims.org.uk/?p=30775)
- **Age and type limits (vary by flag):**
  - Germany: an in-water diving survey in lieu of dry-docking is not permitted for vessels over 30 years old. [Deutsche Flagge FI-S-001](https://www.deutsche-flagge.de/de/redaktion/dokumente/dokumente-dienststelle/fi_s_001_2020_00-e.pdf)
  - Passenger ships (Bahamas): an IWS may be permitted for ships aged 15 years or less. [Bahamas MN075](https://bahamasmaritime.com/wp-content/uploads/2024/10/MN075-Passenger-Ship-Bottom-Inspections.pdf); see also [Malta TN SLS.20](https://transport.gov.mt/maritime/merchant-shipping-notices/technical-notices/technical-notice-sls-20-periodical-bottom-inspection-of-passenger-ships-other-than-ro-ro-passenger-ships-2546)
- **Cargo-ship bottom survey instructions** (flag-state example): [Barbados MC 022025](https://barbadosmaritime.org/?p=62363)

**Propeller and hull cleaning frequencies**
- No authoritative per-segment schedule was found. Sources tie hull cleaning frequency to antifouling performance and operating area. Long idling and slow steaming in warm water raise the needed frequency. [Dry Cargo Mag](https://www.drycargomag.com/improving-efficiency-through-hull-and-propeller-maintenance); [Transport Canada 2022](https://publications.gc.ca/collections/collection_2023/tc/T89-19-2022-eng.pdf)
- The Sohio programme used quarterly to semi-annual propeller polishing (prior notes). [TRID 432378](https://trid.trb.org/View/432378)
- The Riviera Aframax case modelled up to 9 propeller cleanings per 5-year docking interval, about one every 6–7 months. [Riviera](https://www.rivieramm.com/news-content-hub/how-to-achieve-a-lsquocleanrsquo-fuel-saving-of-us2m-between-dry-dockings-56269)
- IMO's GreenVoyage2050 technology pages cover hull cleaning and propeller polishing as measures. [Hull cleaning](https://greenvoyage2050.imo.org/technology/hull-cleaning/); [Propeller polishing](https://greenvoyage2050.imo.org/technology/propeller-polishing/)

**BIMCO/ICS Industry Standard on In-Water Cleaning with Capture (2021)**
- Requires capture of at least 90% of macrofouling, and filtering of effluent to remove organisms larger than 10 µm.
- Cleaning systems are approved by an independent approval body.
- An approved company still needs local permission from the port or authority, which may add requirements.
- Sources: [BIMCO 2021 news](https://bimco.org/News/Priority%20news/20210402%20Shipping%20industry%20takes%20new%20step%20to%20protect%20marine%20environments); [Standard PDF](https://bi-cd02.bimco.org/-/media/bimco/ships-ports-and-voyage-planning/environment-protection/biofouling/2021-industry-standard-in-water-cleaning-final.ashx); [Seatrade](https://www.seatrade-maritime.com/regulations/launch-of-in-water-cleaning-standard-to-reduce-biofouling); [IIMS on approvals](https://www.iims.org.uk/?p=32557)

### Inferences
- **Docking intervals:** model them as about 60 months for ships under roughly 15 years old with high-resistance coatings (IWS at the intermediate), and about 30 months otherwise, for example older ships or those where flag or class requires two dockings. Draw a ±3-month jitter, plus extensions for yard availability. Without a docking-history source, the age-dependent switch is a reasonable prior.
- **Fouling-rate regimes:** because in-water cleaning depends on port permission, model cleaning availability as a port attribute. Ships trading in regions with restrictive permissions should rely more on docking resets.

### Gaps
- I did not find an open, sourced list of ports that ban or restrict in-water cleaning, or that permit it only with capture.
- I found no peer-reviewed statistics on actual docking-interval distributions (30 vs 60 months) by segment.
- A US Navy fouling-zone guideline (up to 6 propeller and 3 hull cleanings per year in the warmest zones) appeared only in an unattributed search snippet. It is unverified, so I have not cited it as a finding.

---

## (c) Inferring activity and maintenance events from free data

### Takeaway
- **Free AIS coverage is regional:**
  - Norway: Kystverket, NLOD licence, from 2005.
  - Denmark: DMA, from 2006.
  - United States: MarineCadastre, from 2015, 1-minute sampling.
- **Global Fishing Watch** provides global derived products: port visits through its API, and a 160,000-point named anchorage set.
- **Dry-dock polygons:** exist openly for US waters (USACE IENC and NOAA ENC layers). The World Port Index (US public domain) gives global port facility attributes.
- **Detecting dry-dock visits:** geofencing those polygons, or AIS gaps and stationary periods of more than about 7–20 days at known yards. Global coverage is the main limitation.
- **EU MRV annual data:** includes per-ship fuel per distance and time at sea. That could support a coarse docking-year inference, but I found no published method.

### Cited Findings
**Norway: Kystverket AIS**
- Free and universally accessible under the Norwegian Licence for Open Government Data (NLOD), with no registration required.
- The Historic AIS (HAIS) dataset has full-resolution history back to 2005, with better coverage from 2010 and 2016.
- Coverage is the Norwegian EEZ plus the Jan Mayen and Svalbard zones.
- Fishing vessels under 15 m and recreational vessels under 45 m are withheld.
- Sources: [Kystverket access to AIS](https://kystverket.no/en/navigation-and-monitoring/ais/access-to-ais-data); [Geonorge HAIS](https://geonorge.no:/geonetworktest/srv/api/records/6a58c9e5-302c-454b-b229-2a317b1ac902); [BarentsWatch live AIS API](https://developer.barentswatch.no/docs/AIS/live-ais-api)

**Denmark: Danish Maritime Authority (DMA)**
- Historical AIS for 2006–2014 was added to the earlier 2014–2016 files, and all are free on the DMA website. [Safety4Sea](https://safety4sea.com/more-historical-danish-ais-data-available)
- A MarineLink report says an application was required, so the access terms are inconsistent across reports. [MarineLink](https://www.marinelink.com/news/available-denmark-makes423497)

**United States: MarineCadastre**
- Data from 2015 onward at 1-minute sampling, for predefined dates and areas. Kress & Mitchell (2023, US Army ERDC CHETN-IX-62) give an overview of free AIS sources.
- [ERDC 2023 PDF](https://www.cmts.gov/Portals/75/Documents/page_maritime_data/2023_Kress_Mitchell_AIS%20data%20an%20overview%20of%20free%20sources_ERDC-CHL_CHETN-IX-62.pdf)
- I did not verify the licence text; it is US federal data.

**Global Fishing Watch**
- AIS-derived data is near real time, with a 72-hour delay. Some datasets are static (no longer updated). [GFW data availability](https://globalfishingwatch.org/global-fishing-watch-data-availability/)
- **Anchorages dataset:** more than 160,000 anchorage points associated with about 32,000 ports.
  - Points within 4 km of a World Port Index port take its name; others take the top AIS destination name.
  - Port visits are a separate dataset with a confidence score, accessed through the Events API, the gfwr R package and the Python package.
  - [GFW anchorages/ports/voyages](https://globalfishingwatch.org/datasets-and-code-anchorages/); [GFW technical docs](https://globalfishingwatch.github.io/GFW_technical_documentation/Anchorages-and-voyages.html); [Port-visit updates FAQ](https://globalfishingwatch.org/faqs/port-visit-data-updates/)
  - Licence not confirmed in the pages read.
- Note: GFW's public API focuses on fishing-related events. Whether port visits for non-fishing cargo vessels are exposed was not verified.

**Open dry-dock geometry**
- **USACE IENC dry docks:** polygon layer `dry_docks_usace_ienc`, queryable as GeoJSON, with "no special restrictions" stated. [NASA NCCS HIFLD-open mirror](https://maps.nccs.nasa.gov/mapping/rest/services/hifld_open/transportation_water/MapServer/79)
- **NOAA ENC Direct:** `Approach.Dry_Dock_area` polygon layer. [NOAA ENC Direct](https://encdirect.noaa.gov/arcgis/rest/services/encdirect/enc_approach/MapServer/179)
- **HIFLD Open Docks:** archived on DataLumos. The HIFLD Open repository was deactivated on 26 Aug 2025. [DataLumos 239049](https://www.datalumos.org/datalumos/project/239049)
- **South Korea:** a Ministry of Oceans and Fisheries dry-dock spatial dataset exists. Format and licence were not verified. [data.go.kr 15147364](https://www.data.go.kr/biz/dcat/metadata/15147364.do)

**World Port Index (NGA Pub 150)**
- Gives the location, characteristics, facilities and services of ports worldwide. It is a US government work with no copyright claimed.
- The 2009 (19th) edition PDF is on DTIC. Its "Explanation of Data Columns" section defines the facility codes; I did not verify the repair and dry-dock fields.
- [DTIC Pub 150 (2009)](https://apps.dtic.mil/sti/pdfs/ADA510220.pdf)

**EU MRV (THETIS-MRV)**
- The Commission publishes reported per-ship annual data through a public search engine and a free downloadable file "to serve researchers". [EMSA THETIS-MRV press release](https://www.emsa.europa.eu/images/mrv-img/PRESS_RELEASE_THETIS_MRV.pdf); [public site](https://mrv.emsa.europa.eu/#public/emission-report)
- Reported annual data includes:
  - total distance travelled;
  - total time spent at sea (excluding anchoring);
  - efficiency indicators, including fuel consumption per distance and CO2 per transport work.
  - [Lloyd's Register EU MRV](https://www.lr.org/en/services/statutory-compliance/eu-ets-and-eu-mrv/eu-mrv-regulation/); UK equivalent: [MGN 662 Annex II](https://www.gov.uk/government/publications/mgn-662-m-united-kingdom-monitoring-reporting-and-verification-uk-mrv-regime/mgn-662-m-annex-ii-uk-monitoring-reporting-and-verification-uk-mrv-regime)
- I did not find the licence or reuse terms for the download.

**Vendor precedent for AIS idle-exposure metrics**
- Covered in prior notes (I-Tech/Marine Benchmark "Fouling Idling" metric).

### Inferences
- **Activity history from AIS:** segment tracks into underway (SOG above about 6 kn), slow (below 6 kn), anchored or drifting (below 0.5 kn outside port), moored (below 0.5 kn inside a port polygon or near a GFW anchorage), and yard. For each idle or slow segment, record duration and location, then attach SST from a free SST product (not researched here; see sibling notes).
- **Dry-dock detection heuristic:**
  1. A stationary period of more than about 7 days (typical docking stays are 1–4 weeks; this is unverified, as I found no source).
  2. Inside a dry-dock polygon, or within about 1 km of a known shipyard.
  3. Often accompanied by an AIS gap, since transponders may be off in dock.
  4. Consistent with the 30/36/60-month rule cycle from (b).

  Outside US waters, shipyard locations must come from WPI repair codes, OpenStreetMap (not verified), or manual lists.
- **Coverage problem:** free terrestrial AIS (Norway, Denmark, US) sees ships only near those coasts. Global Fishing Watch has global satellite-derived products, but free access to raw tracks of cargo ships is restricted. For globally trading ships, the most realistic free approach is:
  - GFW port visits or anchorage events where available;
  - an MRV-based annual signal;
  - docking rule priors.
- **MRV docking-year signal:** a year containing a dry-dock should show:
  - lower time at sea and distance;
  - lower fuel per distance in the following year, against the year before, if the Adland ~17% effect holds.

  A step-change detector on the ratio of fuel per distance (normalised by speed, estimated as distance ÷ time at sea, and a cubic speed law) could flag candidate docking years. This is an untested inference, confounded by slow-steaming changes and mixed laden/ballast share.

### Gaps
- I found no open global list of dry docks or shipyards with coordinates and a clear licence. OpenStreetMap `man_made=dry_dock` coverage was not checked.
- I found no published study that uses EU MRV data to detect docking or cleaning events.
- I did not find licences for MarineCadastre, the DMA files, GFW anchorages or the MRV download, so each should be checked before redistribution.
- AISHub was not researched. It is a data-sharing exchange that requires contributing a receiver, so it is not freely open.

---

## (d) Free validation datasets and validation strategies

### Takeaway
- **Raw open time series are scarce.** I found no open, multi-year speed–power time series of a merchant ship with labelled cleaning events.
- **Usable free material is mostly:**
  - CC BY papers with figures (e.g. Themelis/NTUA on Zenodo) for digitising;
  - published effect sizes (Adland 9%/17%);
  - EU MRV annual per-ship data;
  - static-immersion panel studies (seven-site comparisons; Florida and Singapore seasonal work) for growth-rate calibration.
- **Published model validation** compares predicted ΔPower or ΔCF with onboard or noon-report data, and compares against ISO 19030 speed loss.

### Cited Findings
**Zenodo record 14713197 (CC BY 4.0)**
- Themelis, Nikolaidis & Zagkas (NTUA), "Assessment of Hull and Propeller Degradation Due to Biofouling Using Tree-Based Models", *Applied Sciences* 14:9363.
- Bulk carrier, 2.5 years of operation. The KPI compares expected shaft power against measured power under the same operating conditions.
- Results: an average +11.3% power on advanced-fouling data, and +20.5% on synthetic data at 300 days since hull cleaning.
- The record holds only the paper PDF, with no raw data. [Zenodo 14713197](https://zenodo.org/records/14713197)
- Companion record 14713313 contains "results related to the Graphs" in the publication, not raw logs. [Zenodo 14713313](https://zenodo.org/records/14713313)

**Coraddu et al. (2019), two papers**
- **Digital twin for fouling speed loss.** *Ocean Eng.* 186:106063, DOI 10.1016/j.oceaneng.2019.05.045. Validated on two Handymax chemical/product tankers against ISO 19030; it gave better speed-loss prediction accuracy than ISO 19030. The data are proprietary. [Strathprints 69284](https://strathprints.strath.ac.uk/69284); [TU Delft](https://research.tudelft.nl/en/publications/data-driven-ship-digital-twin-for-estimating-the-speed-loss-cause)
- **Novelty detection of hull and propeller fouling.** *Ocean Eng.* 176:65–73, DOI 10.1016/j.oceaneng.2019.01.054. Unsupervised SVM and k-NN anomaly detection, validated on the research vessel *The Princess Royal* (Newcastle University). [Strathprints PDF](https://strathprints.strath.ac.uk/68761/1/Coraddu_etal_OE_2019_A_novelty_detection_approach_to_diagnosing_hull.pdf)

**Other sources with possible digitisable data**
- **Chalmers supplementary file:** a fouling-cost tool supplement containing time series of hull fouling rating (intermediate output). [Chalmers supplement 530281](https://web-test.research.chalmers.se/publication/530281/file/530281_AdditionalFile_0a19c8df.pdf)
- **Hutchins et al. (MARINE 2025):** five campaigns of full-scale in-situ skin-friction measurement on a container/cargo ship (PT Samudera) after recoating. This is the only full-scale direct drag time series found, but data access is not stated. [MARINE 2025](https://marine2025.cimne.com/event/contribution/d56a1bba-ce56-11ef-94cb-000c29ddfc0c); press: [Science in Public](https://www.scienceinpublic.com.au/?p=20717)
- **Smart Maritime Council Standardised Vessel Dataset:** an open noon-report data-point *standard*, not data. Useful for schema design. [Stolt-Nielsen news](https://www.stolt-nielsen.com/news-insights/news/stolt-tankers-and-partners-help-bring-transparency-to-shipping/)
- **ISO 19030 on Chevron noon reports (AkzoNobel, HullPIC 2018):** the methods paper uses proprietary data, but its figures are digitisable. **[VENDOR]** [Kidd HullPIC 2018](https://eu-assets.contentstack.com/v3/assets/bltdcfe6aab5515629e/blt38d6134c7262fe97/668ea90ca9cce9a44f76b863/kidd_hullpic-2018-paper.pdf)
- **Grigoropoulos (2026), "Speed-Dependent Performance of Ships: The Effect of Fouling":** a Preprints.org manuscript, not peer reviewed. [Preprints 202601.1901](https://www.preprints.org/manuscript/202601.1901)

**Static immersion panel studies (growth-rate calibration)**
- **Seven-site study:** silicone foul-release coatings and an epoxy control at California, Florida, Hawaii, Hong Kong, India, Italy and Singapore. The authors stress testing at more than one site. [IAS repository record](https://repository.ias.ac.in/99961)
- **Earlier multi-site silicone study:** inter-site differences in coverage and community structure were observed for each coating. Intra-site variation and temporal change in coverage were minimal. This suggests site matters more than season for coverage on those coatings (snippet-level evidence). [DTIC ADA341101](https://apps.dtic.mil/sti/pdfs/ADA341101.pdf)
- **Singapore:** four control coatings over five immersion periods in a year. Fouling occurs year-round, but composition and settlement rates vary with hydrological factors. [J. Coat. Technol. Res. (Springer)](https://link.springer.com/article/10.1007%2Fs11998-018-00153-7)
- **Florida, Port Canaveral (Florida Tech CCBC):** one-month panel exposures show more active fouling in summer than in winter. The site runs static immersion testing to ASTM-type protocols. [Maritime Reporter May 2020](https://magazines.marinelink.com/Magazines/MaritimeReporter/202005/page/49); [FIT static immersion testing](https://research.fit.edu/ccbc/testing-procedures/static-immersion-testing/)
- **Field panel data in the Uzun model:** Uzun et al. (2019) calibrated t0 and τ to field panel tests in equatorial and Mediterranean waters (prior notes). [Strathprints 70041](https://strathprints.strath.ac.uk/70041/)

**Published growth-model validation approaches**
- **Uzun 2019:** predicted ΔCF and ΔPE compared with onboard power data (tanker) and noon reports (VLCC-class carrier); see prior notes.
- **Coraddu 2019:** speed-loss prediction accuracy compared against ISO 19030 on two tankers. [Strathprints 69284](https://strathprints.strath.ac.uk/69284)
- **Themelis 2024:** KPI of expected vs measured shaft power, with model error metrics against a clean baseline. [Zenodo 14713197](https://zenodo.org/records/14713197)
- **Adland 2018:** econometric before/after and difference-in-differences estimators on noon reports around cleaning dates. [IDEAS](https://ideas.repec.org/p/hal/journl/hal-03732129.html)
- **Demirel et al. (2019) added-resistance diagrams** (prior notes' gap) are on Strathprints. [Strathprints 68297](https://strathprints.strath.ac.uk/68297)

### Inferences
**Recommended validation stack for Nautilus, using free data only:**
1. **Component calibration:** fit growth-rate versus SST and season to static panel coverage curves (seven-site, Singapore, Florida). Map to k_s with the Uzun/Schultz relations.
2. **Event-effect checks:** the model should reproduce:
   - the Adland ratio of about 9% (in-water cleaning) vs about 17% (dry-dock) fuel drop for tanker-like profiles;
   - Riviera's change from 44% to 31% added resistance with propeller cleanings;
   - a non-zero residual after recoating, per Hutchins.
3. **Trajectory checks:** digitise published curves (Themelis 2024, Coraddu 2019, Uzun 2019, Ballegooijen 2016 in prior notes). Compare % power increase vs days since cleaning, and % speed loss per year in ISO 19030-style terms.
4. **Fleet-level check:** compare predicted year-over-year changes in fuel per distance with EU MRV for ships whose docking years can be inferred. Use a hold-out set of years.
5. **Metrics:**
   - MAE or RMSE of % ΔP over time;
   - error in predicted per-event recovery (pp);
   - bias in annual mean % speed loss;
   - detection precision and recall for inferred docking events, where truth exists (e.g. from MRV step changes or Norwegian/US AIS yard visits).

### Gaps
- No open raw high-frequency or noon-report dataset with cleaning labels was found on Zenodo, Mendeley or Kaggle. A direct Kaggle or Mendeley search was not performed in this session.
- I found no open DTU or NTNU vessel performance datasets. The requested "Laurie (Nautilus Labs/DTU)" paper could not be identified.
- Numeric panel coverage tables (percent cover over time by site and season) were not extracted. They are in the paywalled or long-PDF sources above.
- Uzun Table 2 and 3 coefficients are still unextracted; the PDF fetch timed out again.
