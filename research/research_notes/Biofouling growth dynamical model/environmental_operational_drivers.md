# Environmental and Operational Drivers of Ship Biofouling Growth, and Free Global Datasets for a Location- and Time-Dependent Model

Research date: 2026-11-05. Scope: global.

This note builds on `research_notes/Ocean freight emission drivers/biofouling_hull_condition.md` and does not repeat it. That earlier note already covers:
- penalty magnitudes;
- the Schultz/IMO rating scale;
- the Uzun et al. 2019 idle-time × SST model and its k_s mappings;
- the GloFouling 5-year scenarios;
- the I-Tech/Marine Benchmark "Fouling Idling" metric (≥14 days idle in ≥15 °C water; hotspots >25 °C);
- coating classes;
- regulation.

**[VENDOR]** marks coating or service company material. Statements marked *(my calculation)* or *(inference)* are mine, not the source's.

---

## 1. Temperature: settlement and growth rates of key fouling taxa vs sea temperature

### Takeaway
Temperature mainly sets the pace of larval development and growth. Within each species' tolerance window it rarely acts as an on/off switch. The exception is the cold-limit side, which works like a seasonal gate at higher latitudes.

- **Larval development rates:** they speed up about 1.8–2.2× per 10 °C (my calculation from published development times) for *Amphibalanus amphitrite* and *A. improvisus*.
- **Lower development limits:** about 12–15 °C. Below these, larvae mostly fail to complete development.
- **Warm species:** *A. amphitrite* and *Hydroides elegans* perform across roughly 15–30 °C.
- **Cold-water *Semibalanus balanoides*:** has the opposite requirement. Mean monthly water must fall below about 7 °C for breeding.
- **Practical regime thresholds:** commonly cited bands are <5 °C (minimal fouling), 5–20 °C (seasonal) and >20 °C (year-round). These come from a secondary or vendor source, not a fitted model.

### Cited Findings

**Amphibalanus (Balanus) amphitrite**, the dominant warm-water hull barnacle
- **Natural larval range:** a tropical/subtropical species "naturally exposed to sea temperatures of 16–27 °C throughout its larval development." [core.ac.uk record](https://core.ac.uk/download/11902173.pdf)
- **Naupliar development times (Anil et al. 2001, *JEMBE* 263:125–141):** 9–11 days at 20 °C and 5–6 days at 30 °C. [Search synthesis citing Anil et al. 2001](https://core.ac.uk/download/78493601.pdf); see also [IAS repository, Anil et al.](https://repository.ias.ac.in/99936)
- **Anil, Chiba, Okamoto & Kurokura (1995, *MEPS* 118:159–166):**
  - Larvae were reared at 15–30 °C and at salinities of 10, 20 and 30.
  - The species tolerated a wide salinity range.
  - Temperature mattered most during the second naupliar instar.
  - Mortality at 15 °C was 43–99%, depending on salinity.
  - [IAS repository](https://repository.ias.ac.in/99933)
- **Second-instar duration (Anil & Kurian 1996, *Mar. Biol.* 127:115–124):** averaged over 3 days at 20 °C. At 30 °C, total naupliar duration fell as salinity rose. [IAS repository](https://repository.ias.ac.in/99936)
- **Cyprid settlement vs incubation temperature:** cyprids incubated at 28 °C settled in a higher proportion than those at 25 °C or 20 °C (2012, *Int. Biodeterioration & Biodegradation*). [Search result, PANGAEA-linked record](https://doi.pangaea.de/10.1594/PANGAEA.832895)
- **Cyprid ageing (Univ. Portsmouth study):**
  - Settlement of cyprids aged at 6 °C and 23 °C rose with age from day 1 to day 10.
  - Competence was lost at day 14 at 6 °C and day 15 at 23 °C.
  - So the competent larval window is about 2 weeks.
  - [Portsmouth research portal](https://researchportal.port.ac.uk/en/publications/competence-and-discrimination-during-cyprid-settlement-in-amphiba/)
- **Year-round breeding:** *A. amphitrite* breeds year-round in Indian tropical waters, while *A. variegatus* settled only in winter there. [Evac summary of Gulf of Mannar studies](https://evac.com/article/seasonality-of-biofouling-on-ships/) **[VENDOR, secondary]**

**Amphibalanus (Balanus) improvisus**, the euryhaline bay barnacle common in brackish ports (Nasrolahi, Havenhand, Wrange & Pansch 2016, *Sci. Rep.* 6:32263; treatments of 12/20/28 °C × salinity 5/15/30) [PMC5007501](https://pmc.ncbi.nlm.nih.gov/articles/PMC5007501/)
- Naupliar duration fell from **21 days at 12 °C to 6 days at 28 °C**, regardless of salinity.
- Warming increased naupliar survival and sped up metamorphosis.
- **Very few larvae survived to settlement at 12 °C**, at any salinity.
- 28 °C showed no performance ceiling.
- Cyprid survival was over 95% for 26 days across all treatments.
- Cyprid settlement ranged from 5% to 80%. Salinity drove it; temperature did not.
- **Kiel/Baltic population (Nasrolahi et al. 2012):**
  - Highest settlement was at 20 °C and salinity 15.
  - Only extreme temperature–salinity combinations strongly reduced performance.
  - [Åbo Akademi record](https://research.abo.fi/en/publications/being-young-in-a-changing-world-how-temperature-and-salinity-chan/)
- **Recruitment season:** in the western Baltic, recruitment peaks in June–September. [Search synthesis, Wrange-related records](https://marineinfo.org/id/publication/261314)

**Semibalanus balanoides**, a boreal/arctic intertidal barnacle and a cold-water hull fouler
- Mean monthly sea temperature must fall **below 7.2 °C** for breeding. [MarLIN BIOTIC](https://biotic.marlin.ac.uk/data/species/4223); [Wikipedia](https://en.wikipedia.org/wiki/Semibalanus_balanoides)
- Wikipedia also states an "optimal [breeding] temperature of 14 °C." This appears inconsistent with the 7.2 °C figure, so treat it as unreliable. [Wikipedia](https://en.wikipedia.org/wiki/Semibalanus_balanoides)
- **Winter Cold Limitation of Reproduction Hypothesis (Wethey & Woodin):** the species' southern limit is set by intolerance of winter body temperatures **above about 10 °C**, which cause reproductive failure. [Search synthesis; Univ. Vigo record](https://portalcientifico.uvigo.gal/documentos/606d0008f03b0f3e32bedf0e)
- Warmer autumns reduce fertilization. [JMBA, Cambridge (proxy link)](https://www-cambridge-org.ezproxyberklee.flo.org/core/services/aop-cambridge-core/content/view/D5FADC4B8329A1370A156EE13DB6E0EC/S0025315417000364a.pdf/reproductive-physiology-temperature-and-biogeography-the-role-of-fertilization-in-determining-the-distribution-of-the-barnacle-semibalanus-balanoides.pdf)
- Larvae are released in spring, in sync with the spring phytoplankton bloom. Settlement correlates strongly and positively with cold winters. [Wikipedia](https://en.wikipedia.org/wiki/Semibalanus_balanoides)

**Hydroides elegans**, a calcareous tubeworm and major warm-water fouler
- **Qiu & Qian (1997, *MEPS*):** across 15–30 °C, temperature did not affect larval survival. Cooler water lengthened development. "Temperature does not seem to be a limiting factor for early development and settlement." [MEPS 168:127–134 abstract](https://int-res.com/abstracts/meps/v168/p127-134); [PDF](https://int-res.com/articles/meps/172/m168p127.pdf)
- **Qiu & Qian (1998):** low temperature and low salinity both slowed juvenile growth and lengthened time to maturation. Temperature did not change survivorship within the tested range. [HKU repository](https://hub.hku.hk/bitstream/10722/179303/1/content.pdf)
- **Hong Kong field pattern:**
  - Settlement and growth occur only from fall to early spring.
  - In summer there are no new recruits, because of low dissolved oxygen and summer freshening, despite high temperature.
  - Summer salinity decline "seems to override the benefits of high temperature."
  - [HKU repository](https://hub.hku.hk/bitstream/10722/190388/1/content.pdf); [MEPS](https://int-res.com/abstracts/meps/v168/p127-134)
- **Congener *H. dirampha*:** at 28 °C (vs 24 °C), embryos and larvae grow faster but larval mortality rises. [VLIZ PDF](https://www.vliz.be/imisdocs/publications/ocrd/408420.pdf)

**Ulva (green algae, the "weed" near the waterline)**
- ***U. fenestrata* (Sweden):** grown at 13 °C and 18 °C and at 50, 100 and 160 µmol photons m⁻² s⁻¹. **High light and low temperature (13 °C) gave the best growth.** Added nutrients and changes in pCO₂ did not raise growth. [Chalmers PDF](https://web-test.research.chalmers.se/publication/517352/file/517352_Fulltext.pdf)
- ***U. linza* (Yellow Sea):** growth-saturating irradiance about **136 µmol photons m⁻² s⁻¹**. This is a conference abstract with limited detail. [KOPRI repository](https://repository.kopri.re.kr/handle/201206/7999)
- ***U. pertusa*:** growth was a quadratic function of daily thermal amplitude. The optimum was ±3.69 °C around a 20 °C mean. [AGRIS record](https://agris.fao.org/search/en/records/65dfb1120f3e94b9e5db7441)

**Other barnacles, and growth vs mortality trade-off**
- ***Chthamalus fissus*:** reared at 14, 22 and 28 °C. Growth was fastest early at 28 °C, but animals held at ≥22 °C suffered high mortality. [Search result, Rev. Biol. Trop.](https://tropicalstudies.org/rbt/attachments/suppls/sup55-1%20crustacea/09-SKINNER.pdf)
- ***Tetraclita stalactifera* (Brazil):** mean growth 0.07 mm/day at a tropical site vs 0.06 mm/day at an upwelling-influenced site. The difference was not significant. [Rev. Biol. Trop.](https://revistas.ucr.ac.cr/index.php/rbt/article/view/5807)

**Biofilm and slime**
- **Thermal effluent study (India):** about 5 °C warmer water near a nuclear plant outfall gave a much thicker 5-day biofilm, **113 µm vs 22 µm** at the cooler site. Diatom counts rose sharply after about 96 h. [Search synthesis; HKU/marineinfo records](https://marineinfo.org/id/publication/196106)
- **Incheon Harbour:** attached diatom communities grew faster at 24–25 °C than at 2–3 °C. [Search synthesis](https://hub.hku.hk/handle/10722/92673)

**Regime thresholds (secondary)**
- Polar <5 °C: minimal fouling, short summer window.
- Temperate 5–20 °C: fouling peaks late spring to early autumn and slows in winter.
- Tropical >20 °C: continuous, no dormant season.
- Winter lay-up in European harbours yields relatively little new growth.
- [Evac, "Seasonality of biofouling on ships"](https://evac.com/article/seasonality-of-biofouling-on-ships/) **[VENDOR blog]**, citing [JMSE 8(7):495](https://www.mdpi.com/2077-1312/8/7/495) for continuous reproduction above about 20 °C.
- Tropical water "consistently above about 20 °C" allows year-round reproduction and faster growth. [JMSE 13(7):1363 (snippet; full text 403-blocked)](https://mdpi.com/2077-1312/13/7/1363)
- High temperature, nutrients and year-round light make tropical shipping lanes such as Malacca and Singapore "ideal conditions for rapid and severe biofouling growth." [Kim et al. 2026, *Ocean Engineering* 357:125590](https://research.chalmers.se/publication/551806)

**Tropical vs temperate panel biomass**
- **Gulf of Mannar (India):** test-panel biomass reached about 1.38 kg per panel in the warm southwest monsoon, much lower in the northeast monsoon.
- **Arabian Gulf (Aug 2017 – Jan 2018):** 6-month panels in Oman accumulated nearly 3× the biomass of panels in Kuwait.
- **Sources:** [Evac](https://evac.com/article/seasonality-of-biofouling-on-ships/) **[VENDOR, secondary]**, citing [Front. Mar. Sci. 10.3389/fmars.2021.787879](https://www.frontiersin.org/articles/10.3389/fmars.2021.787879)
- **Historical US Navy panels:** fouling was mainly seasonal. Penobscot Bay's higher fouling rate tracked its longer warm season. [DTIC AD0858367 record](https://openpolar.no/Record/ftdtic:AD0858367)

### Inferences
- **Q10 of larval development** *(my calculation)*, using Q10 = (r2/r1)^(10/ΔT):
  - *A. improvisus*: 21 d to 6 d over 12–28 °C gives Q10 ≈ 3.5^(10/16) ≈ **2.2**.
  - *A. amphitrite*: about 10 d to about 5.5 d over 20–30 °C gives Q10 ≈ **1.8**.
  - A Q10 of about 2 (Arrhenius-like) is a reasonable default for temperature scaling of hard-fouling growth within the tolerance window. It is consistent with the Royal Navy rule of +0.25%/day drag (temperate) vs +0.50%/day (tropical), a 2× ratio, cited in the prior note.
- **Recommended functional form** *(inference)*: a thermal performance curve per fouling class, g(T), rather than a single exponential.
  - Shape: zero below T_min; Q10≈2 rise to T_opt; steep decline above T_max.
  - Candidate parameters from the evidence above:

    | Fouling class | T_min | T_opt | T_max |
    |---|---|---|---|
    | Warm barnacles (*A. amphitrite*) | ≈ 12–15 °C | ≈ 28–30 °C | ≈ 32–35 °C |
    | Euryhaline brackish barnacle (*A. improvisus*) | ≈ 10–12 °C | ≈ 20–28 °C | – |
    | Tubeworms (*Hydroides*) | ≈ 15 °C | – | >30 °C, often oxygen-limited in summer |
    | Cold barnacles (*S. balanoides*) | – | – | – |
    | Ulva | – | ≈ 13–20 °C | – |
    | Biofilm/slime | ≈ 0 °C | – | – |

  - Additional shape notes:
    - *A. improvisus* has no observed upper ceiling at 28 °C.
    - *S. balanoides* is a seasonal recruitment pulse requiring winter <7–10 °C. It is mainly relevant in North Atlantic and North Pacific ports.
    - Biofilm/slime: Q10 about 2 with no practical lower cutoff.
  - The T_max values are not directly measured for hull species. They are extrapolated from 30–32 °C larval survival differences and the *Chthamalus* mortality result.
- **Recruitment vs growth:** recruitment should be modulated by temperature through larval supply and seasonality, in addition to growth. In temperate ports, settlement is concentrated in about 4–6 warm months; in the tropics it is year-round.
- **Tropical caveat:** the *Hydroides* and Gulf of Mannar evidence shows tropical recruitment is not always maximal at the warmest time. Monsoon freshening and hypoxia can suppress it.

### Gaps
- I found no fitted thermal performance curve (T_opt, CT_max, Sharpe–Schoolfield parameters) for adult barnacle growth rate (basal diameter per day) for any hull-fouling species. The Thai thesis on *A. amphitrite* at 30 vs 32 °C was seen only as a partial abstract.
- I found no published Q10 for barnacle shell growth on hulls. The Q10 above is for larval development only.
- The Uzun et al. 2019 per-region coefficients were still not extracted: the PDF download timed out or arrived truncated twice.

---

## 2. Salinity: freshwater and brackish exposure (Panama Canal, river ports)

### Takeaway
Salinity is at least as strong a spatial control as temperature where both vary (European ports). Freshwater exposure kills or arrests most marine macrofouling.

- **Soft-bodied fouling:** tunicates die within about 3–4 h in freshwater.
- **Mixed sea-chest fouling:** most dies after 2 h at salinity 7 (assessed one week later).
- **Barnacles and bivalves:** more resistant, because they seal their shells. About 25% of a canal-fouling bivalve survived 12 h in Gatun Lake water.
- **Euryhaline exceptions:** *A. improvisus* and *A. amphitrite* tolerate very low salinity. *A. improvisus* survives below 0.3 PSU for months.

Freshwater ports and the Panama Canal transit should therefore cause partial die-off of stenohaline fouling and arrest of new marine recruitment. They should not be modelled as a full reset of hard fouling. Dead barnacle shells keep their roughness.

### Cited Findings

**Spatial dominance of salinity**
- **Kim, Lagerström, Ytreberg & Granhag (2026), *Marine Pollution Bulletin* 225:119290 (doi 10.1016/j.marpolbul.2026.119290):**
  - 35 sites across the Baltic (17), Northeast Atlantic (14), Mediterranean (3) and Black Sea, using compiled 2014–2024 fouling ratings.
  - **Salinity was the dominant factor (R² = 0.39–0.40).** Dissolved oxygen, phosphate and temperature were weaker (R² ≤ 0.2).
  - The Mediterranean had the highest indicative fouling intensity.
  - [Chalmers record](https://research.chalmers.se/en/publication/550324)
- **Baltic Fouling Index (Wrange et al. 2020):** the fall in FI from the south-western to the north-eastern Baltic "was partially explained by the concomitant decrease in salinity." The mixed model used mean annual sea-surface salinity and mean boating-season SST. [GEOMAR supplement](https://oceanrep.geomar.de/id/eprint/49342/2/1-s2.0-S0301479720303819-mmc1.pdf); [AGRIS record](https://agris.fao.org/search/zh/records/67486c763006440c3ff653f7)

**Freshwater-tolerant barnacles**
- **Low-salinity-tolerant species:** *A. improvisus*, *B. subalbidus*, *A. eburneus*, *Verruca stroemia*, *B. glandula* and *A. amphitrite*. *A. amphitrite* tolerates estuarine low salinity but appears to need higher salinity to breed.
- **Short-term coping:** intertidal barnacles survive short low-salinity exposure by closing their valves (Foster 1970).
- **Reported minimum tolerance for *A. improvisus*:** 0.3–9.5 PSU across studies. It completes its life cycle from about 3 to 35 PSU.
- **Long-term freshwater survival:** one report describes active feeding and moulting after more than 8 months at about 7 mOsm kg⁻¹ (<0.3 PSU).
- [Frontiers in Physiology 2019, 10:877 (PMC6712927)](https://pmc.ncbi.nlm.nih.gov/articles/PMC6712927); [Wikipedia, A. amphitrite](https://en.wikipedia.org/wiki/Amphibalanus_amphitrite)
- **Salinity effect on *A. improvisus* larvae:** larvae perform best at salinity 5–15 and worst at 30. [PMC5007501](https://pmc.ncbi.nlm.nih.gov/articles/PMC5007501/)

**Freshwater kill times (treatment trials)**
- ***Didemnum vexillum* (Sitka, Alaska):** 100% mortality after **4 h** in freshwater, against 2 min in acetic acid and 10 min in bleach. [VLIZ PDF](https://www.vliz.be/imisdocs/publications/ocrd/315982.pdf)
- ***Ciona intestinalis* (Canada):** all freshwater exposures of **≥3 h** gave 100% adult mortality; shorter exposures did not kill. 24 h immersion remains the recommended colonial-tunicate treatment. [Gov. of PEI/Canada advisory AIN 26-2015](https://qatauth.gpei.ca/sites/default/files/publications/af_ain262015.pdf)
- ***Styela clava*:** 100% mortality at 3, 6, 12 and 24 h freshwater. [AIN 27-2015](https://qatauth.gpei.ca/sites/default/files/publications/af_ain272015.pdf)
- **Sea-chest fouling (Plymouth, *Ocean Science* 14:661, 2018):**
  - Mature fouling panels were held at salinity 7, 20 and 33 for 2 h.
  - **Salinity 7 killed all macrobenthos except the ascidian *Dendrodoa grossularia* (assessed after 1 week).**
  - Salinity 20 was not effective.
  - The authors propose flushing sea chests with freshwater for at least 2 h before departure.
  - [Ocean Science article](https://os.copernicus.org/articles/14/661/2018/)

**Panama Canal and Gatun Lake**
- **Gatun Lake salinity:**
  - 0.05 ppt before the Neopanamax locks opened (2016).
  - 0.35 ppt around 2020.
  - Still rising in 2024 (STRI monitoring).
  - [Phys.org / Bloomberg 2024](https://phys.org/news/2024-03-panama-canal-averts-crisis.pdf)
- **Earlier modelling (2013, IMARES):** salinity <0.5 ppt, up to 0.7 ppt near the locks in the dry season. "Too low for marine and brackish species to survive." [WUR eDepot](https://edepot.wur.nl/288785)
- **Bivalve survival in transit:** about 25% of *Anomia peruviana* (jingle shell, a fouling bivalve) survived **12 h** in Gatun Lake water, which is about the longest a canal transit takes. Bivalves that seal their shells may survive transits. [DICYT 2014](https://dicyt.com/news/introduction-through-panama-canal-pacific-jingle-shell-found-in-caribbean)
- **Marine fish in the lake:** 11 new marine fish species were recorded in Gatun Lake, taking the total from 18 to 29. This suggests the freshwater barrier is weakening. [Leibniz-ZMT](https://leibniz-zmt.de/en/news-at-zmt/news/news-archive/hotspots-for-invasive-alien-species.html); [EurekAlert](https://www.eurekalert.org/news-releases/555005)

**Historical and anecdotal evidence**
- **USS Constitution (1810):** ordered up the Delaware River "where the fresh water would kill the salt water marine growth." It "succeeded in killing most," and the rest was scrubbed off. [USS Constitution Museum](https://ussconstitutionmuseum.org/collection-items/letter-from-paul-hamilton-to-isaac-hull-july-27-1810/)
- **1942 US Navy docking manual:** "fresh water will kill most of the marine fouling." No duration is given. [Internet Archive](https://www.archive.org/download/dockingreportman00unit/dockingreportman00unit_bw.pdf)
- **Boaters:** fouling dies and drops off within "a couple of days" in fresh water. **[ANECDOTAL]** [YBW forum](https://forums.ybw.com/threads/urban-myth-or.501884)

### Inferences
- **Salinity response for a model** *(inference)*:
  - **Stenohaline (soft fouling, most algae, tunicates, most barnacle larvae):**
    - growth multiplier s(S) ≈ 1 for S ≳ 25;
    - ramps down over about 25–10;
    - ≈ 0 below about 5–7;
    - at S < 5, add a mortality term with a time constant of hours (3–4 h for tunicates; 1-week die-off after ≥2 h at S=7 for mixed fouling).
  - **Euryhaline barnacles (*A. improvisus*, *A. amphitrite*):** s(S) stays near 1 down to about 5. *A. improvisus* performs best at 5–15 and has no lethal effect even below 1.
- **Mortality ≠ roughness reset.** Dead barnacle shells and tubeworm tubes remain cemented. The calcareous roughness state should persist after freshwater kill, and only further growth should stop. Soft fouling (algae, tunicates, hydroids) should be partially removed or decayed.
- **Panama Canal:** a single transit (≤12 h, of which only part is in Gatun Lake) is probably too short to kill sealed barnacles or bivalves. It is enough to kill or arrest some soft fouling. A modest soft-fouling decrement per transit and no hard-fouling change is a defensible default.
- **River ports:** a multi-day stay at a genuinely fresh berth is a stronger effect, consistent with the 1810 and 1942 claims. Examples include upper Elbe at Hamburg, inland Yangtze ports, Rhine/Scheldt inland berths, Amazon river ports, Great Lakes and Saint Lawrence. These berth salinities are not sourced here; obtain them from GLORYS or the data in section 7.
- **Brackish ports (salinity about 5–15):** these may *increase* fouling by euryhaline barnacles such as *A. improvisus*. Lowered salinity is not always protective.

### Gaps
- I found no experimental freshwater-survival time course for adult hull barnacles (*A. amphitrite*, *Balanus* spp.) at 0–1 PSU. Foster (1970) was not retrieved.
- I found no sourced Panama Canal transit-time breakdown (hours in Gatun Lake). The "≈12 h maximum transit" comes only from the DICYT article.
- No quantitative salinity values were sourced for Antwerp, Rotterdam, Hamburg or Shanghai berths. The model should take them from GLORYS/SMAP (section 7), noting coastal-pixel limitations.

---

## 3. Nutrients and primary productivity (chlorophyll-a), light, depth and turbidity

### Takeaway
- **Chlorophyll-a and nutrients:** they co-vary with fouling *biomass* seasonally (they are food for filter-feeding barnacles and tubeworms, and they drive biofilm), but the evidence is site-specific correlation, not a transferable functional form. In the European compilation, phosphate explained R² ≤ 0.2.
- **Light:** it controls algae ("weed") strongly. *Ulva* saturates at about 136 µmol photons m⁻² s⁻¹, so it concentrates in the top metres near the waterline.
- **Barnacles:** these prefer the shaded, low-shear flat bottom.
- **Depth and turbidity:** I found no quantitative hull-specific attenuation models. Depth matters mainly because larval supply is shallow and coastal (see section 4).

### Cited Findings
- **Alexandria harbours (Ramadan et al. 2006, *Mediterranean Marine Science*), polystyrene panels and PCA:**
  - At Abu Qir, water temperature and salinity controlled fouling *density*, while **water temperature and chlorophyll-a controlled fouling *biomass***.
  - At El-Dekheila, density and biomass were inversely correlated with zooplankton.
  - At the Eastern Harbour, ammonia and phosphate were key.
  - [Article page](https://ejournals.epublishing.ekt.gr/index.php/hcmr-med-mar-sc/article/view/12140)
- **Baltic biofilms (Oceanologia 2023), 3 years of panels:** a biofilm photosynthetic energy-storage index correlated positively with chlorophyll-a (R = 0.82) and primary production (0.39), and negatively with nutrients (P −0.81, N −0.76). This concerns biofilm physiology, not accumulation rate. [DOAJ record](https://doaj.org/article/937295d2d2fd4e008fa9149467e40853)
- **Caspian ports:** the inorganic-to-organic ratio of fouling followed temperature and chlorophyll-a seasonally. Immersion period was a significant factor for cover and biomass. [SBU journal](https://envs.sbu.ac.ir/article/view/16925)
- **European compilation:** phosphate, oxygen and temperature were each R² ≤ 0.2 against fouling intensity, while salinity was R² ≈ 0.4. [Kim et al. 2026](https://research.chalmers.se/en/publication/550324)
- **Ulva light:** growth was best at the highest irradiance tested (160 µmol m⁻² s⁻¹) for *U. fenestrata* [Chalmers](https://web-test.research.chalmers.se/publication/517352/file/517352_Fulltext.pdf). Saturation was about 136 µmol m⁻² s⁻¹ for *U. linza* [KOPRI](https://repository.kopri.re.kr/handle/201206/7999).
- **Hull location:** barnacle biofouling is "more prevalent on the flat bottom area, compared with vertical sides or boot top." Lower-activity vessels are at greater risk (Safinah/I-Tech 685-ship analysis). [Riviera](https://www.rivieramm.com/news-content-hub/study-confirms-barnacle-biofouling-is-a-big-burden-84628) **[VENDOR-commissioned]**
- **NZ hull survey zones:** hull survey protocols stratify bow, waterline, hull below waterline, flat bottom and keel, docking strips, bilge keels, sea-chest gratings, stern and shaft. Surface observation can only resolve assemblages to about 75 cm below the waterline. [NRC Level of Fouling protocol](https://www.nrc.govt.nz/media/ud2pwmzs/leveloffoulingprotocol2004.pdf)

### Inferences
- **Hull zones** *(inference)*: split the hull into at least two zones with different driver weights.
  - **Waterline/boot-top band:** a few metres deep. Light-driven algae dominate there. Growth weight is about f(PAR at depth), which can use a global PAR/Kd490 product (section 7), and is temperature-scaled.
  - **Sides and flat bottom:** shaded. Barnacles, tubeworms and slime dominate. Growth weight is temperature × salinity × larval supply × food.
  - Weight the zones by wetted-area fractions.
- **Chlorophyll-a** is best used as an optional *food/productivity multiplier* on hard-fouling growth, saturating with concentration, e.g. Monod chl/(chl+K). It is also a proxy for coastal or eutrophic port waters. There is no published coefficient to give it the weight of temperature or salinity.

### Gaps
- No quantitative barnacle growth vs chlorophyll-a (food) relationship for hull species was found.
- No study quantified fouling vs depth on ship hulls (draft-dependent light), or a turbidity (Kd490) effect on hull algae.

---

## 4. Larval supply and propagule pressure: coast and port vs open ocean

### Takeaway
Barnacle larvae (especially competent cyprids) are retained close to shore, and settlement varies by orders of magnitude over hundreds of metres. Practically all hard-fouling *recruitment* onto ships happens in ports, anchorages and coastal waters.

The exception is pelagic goose barnacles (*Lepas*), which recruit offshore on floating or slow objects. They can grow about 1–1.45 mm/day on ships and buoys.

Recruitment should therefore be gated by "in port/anchorage/coastal and slow." Growth of already-settled organisms continues offshore.

### Cited Findings
- **Larval distribution off La Jolla, California:** early nauplii were more abundant inshore and later stages more offshore. **Cyprids were consistently more abundant at the inshore station**, implying "limited dispersal of barnacle larvae in nearshore waters." [Search synthesis; eScholarship](https://escholarship.org/content/qt5sm0s24s/qt5sm0s24s.pdf?t=oytvm4)
- **Accumulation zone:** larvae accumulate in a zone between offshore water and the surf zone, and shore settlement tracks abundance in that zone.
  - Surf-zone width explained 30–50% of the variability in *Balanus* recruit densities.
  - Settlement "even over short distances (hundreds of meters) can vary by orders of magnitude."
  - [BCO-DMO award OCE-1357327](https://bco-dmo.org/award/505564); [Hagerty et al., MEPS (WHOI)](https://www2.whoi.edu/site/pinedalab/wp-content/uploads/sites/125/2021/03/Hagerty_et_al_MEPS.pdf)
- **Stratification:** thermal stratification elicits behaviour that keeps cyprids close to shore. [BCO-DMO OCE-1357290](https://bco-dmo.org/award/505563)
- **Regional exceptions:** larvae may be carried far offshore in upwelling systems, e.g. the South African west coast. [AJOL](https://ajol.info/index.php/ajms/article/view/66282/53997)
- **Shallow habitat:** 75% of barnacle species live shallower than 100 m (I-Tech, cited in the prior note). **[VENDOR]**
- **Lepas (goose barnacles), the pelagic exception:**
  - *L. anserifera* growth averaged 1.05 mm/day, with a maximum of 1.45 mm/day, in coastal eastern Australian waters (UNSW 2021).
  - 1940s–50s ship and buoy data gave about 1 mm/day, e.g. +8 mm in 8 days, 21 mm in 40 days and 25 mm in 107 days. These are minimum rates.
  - [UNSW](https://www.unsw.edu.au/news/2021/02/could-a-common-barnacle-help-find-missing-persons-lost-at-sea-); [marineinfo record](https://marineinfo.org/doc/publication/240888)
  - New Zealand's CRMS tolerates goose barnacles even on long-stay vessels (prior note), which implicitly recognises them as an offshore-acquired, low-risk fouling class.
- **Visit history:** fouling *species richness* rose with the number of biogeographic realms visited (≥3 realms: mean 42 taxa) and with port residence (≥20 days: mean 30 taxa). This is consistent with propagule exposure accumulating in port. [Chan et al. 2022, Front. Mar. Sci. 9:808055](https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2022.808055/full)

### Inferences
- **Recruitment gate** *(inference)*: R(x, t) = R_max · g_T(T) · s(S) · P(x) · A(v).
  - P(x) is propagule pressure, about 1 within port or anchorage polygons and within roughly 10–20 km of the coast. It decays toward a small floor (Lepas only) beyond the shelf, i.e. beyond about 50–100 km or depth >200 m.
  - A(v) is the speed-dependent settlement gate (section 5).
  - The distance thresholds are my assumption, motivated by nearshore larval retention. No hull-specific offshore-decay study was found.
  - Distance-to-coast (NASA OBPG grid) and port polygons (WPI) give P(x) globally (section 7).
- **Port quality:** port/anchorage water is likely to be *higher* in propagule pressure than open coast, because ports concentrate artificial hard substrate (piers, pilings, other hulls). No quantitative source was found for this.

### Gaps
- I found no quantitative measurement of barnacle larval concentration or recruitment as a function of distance offshore (km) suitable for a decay constant.
- I found no study comparing fouling recruitment on ships at anchorage (a few km offshore) vs alongside berth.

---

## 5. Ship activity: settlement while stationary vs underway, shear thresholds, self-cleaning, growth while sailing, idle and lay-up

### Takeaway
- **Settlement while underway:**
  - Barnacle cyprids attach only during brief lulls when local near-wall flow is below about **2 cm/s**, equivalent to bed shear stress of about **0.05–0.06 Pa**.
  - Scaling to a ship's turbulent boundary layer *(my calculation)* implies that settlement on a hull is essentially limited to speeds below about **0.5–1 kn**, i.e. alongside, at anchor or drifting.
  - This is far below the "about 6 kn" vendor rule of thumb in the prior note.
- **Foul-release (FR) self-cleaning:**
  - Fresh cyprids and young *Ulva* sporelings are removed at **10–20 kn**.
  - Most macrofouling releases above about **12–15 kn**, with some systems working from 8–10 kn.
  - Metamorphosed barnacles need considerably higher speed.
  - **Slime can persist above 30 kn.**
- **Coating age and idle time:** across ships, coating age is the strongest statistical predictor of fouling cover. Static immersion beyond about 10 days produces a rapid increase in colonisation.
- **Growth while sailing:** established organisms keep growing underway (Lepas evidence; drag increases while at sea are documented in the prior note).

### Cited Findings

**Cyprid attachment vs flow (Larsson, Granhag & Jonsson 2016, *PLoS ONE* 11:e0158957, *A. improvisus*)**
- **Test conditions:** free-stream speeds 0.05–0.20 m/s; friction velocity u* = 0.0021–0.0083 m/s (about 4–5% of U∞).
- **Attachment rule:** temporary attachment probability fell with local flow speed. Data fit a **settling window ≥0.1 s with maximum local speed 1.9–2.4 cm/s**. Best fit was 0.019 m/s (or 0.024 normalised) for a 0.14 s minimum duration.
- **Stress thresholds:** best-fit bed shear stress thresholds were **0.053–0.062 Pa**. Local velocity predicted attachment better than total stress.
- **Cyprid swimming:** 1.8 ± 0.4 cm/s; 93% swam against the current just before attaching.
- **Forces:** drag/lift at threshold is about 9.3×10⁻⁸ N, about 2 orders of magnitude below the mean dislodgement force of attached *B. amphitrite* cyprids (6.0×10⁻⁶ N, Eckman et al. 1990). Settlement is therefore limited by the brief lull needed to make contact, not by detachment.
- **Faster-swimming species:** *S. balanoides* swims about 0.05 m/s, more than 2× *B. improvisus* (Crisp 1955), and up to 0.072 m/s in bursts (DiBacco 2011). It may settle at somewhat higher flows.
- [PMC4963079](https://pmc.ncbi.nlm.nih.gov/articles/PMC4963079/)

**Other flow results**
- **Mullineaux & Butman (1991):** *B. amphitrite* cyprids rejected surfaces more often at 10 cm/s than at 5 cm/s free-stream flow. [Search synthesis](https://folk.uib.no/nfiof/NMA/Lectures/Jonsson%202%20-%20Larval%20settlement.pdf)
- **Field (*A. improvisus*):** settlement and recruitment fell with increasing local flow speed, even though modelled larval contact rate rose. [GUP Gothenburg](https://gup.ub.gu.se/file/200982)

**Release from foul-release coatings and self-cleaning speeds**
- **Granhag (2012, ICMCF Seattle), silicone FR on a ship hull:**
  - At **20 kn**, significantly more newly settled cyprids were removed than metamorphosed barnacles.
  - *Ulva* spores (12 h old) were hard to remove even at 20 kn.
  - **3-week *Ulva* sporelings were largely removed at 10 kn.**
  - "Ships spending only short periods in port may be self-cleaned of barnacle-larvae," but metamorphosed barnacles need "considerably higher speed."
  - [Chalmers record](https://research.chalmers.se/en/publication/162881)
- **US Navy/DTIC:**
  - Organisms on a towed FR plate began releasing above **12 kn**.
  - "Speeds in excess of 15 knots will prevent most types of fouling from settling."
  - In-port fouling means FR coatings will still need cleaning.
  - [DTIC ADA341101](https://apps.dtic.mil/sti/pdfs/ADA341101.pdf)
- **EU FOUL-X-SPEL project:** foul-release systems need vessel speeds above **10 kn and 8 kn** for its two systems. [CORDIS final report](https://cordis.europa.eu/docs/results/285/285552/final1-foul-x-spel-final-report.pdf)
- **Patent:** effective release for one polymer type can require ≥14 kn. [Justia patent 20200024462](https://patents.justia.com/patent/20200024462)
- **Newcastle University:** **slime can remain attached on FR coatings at speeds over 30 kn.** [Newcastle eprints](https://eprints.ncl.ac.uk/8060)
- **ASTM D4939 dynamic test:** typically alternates 30-day static and dynamic blocks, with a rotating drum at **15 kn** peripheral speed. Static phases are included "because no ship is underway continually." [ASTM D4939 sample](https://cdn.standards.iteh.ai/samples/107004/5ec96333bfd14fa9830b2cffd04d2f8e/ASTM-D4939-89-2020-.pdf)

**Coating age, port residence and idle time**
- **Chan, Ogilvie, Sylvester & Bailey (2022), *Front. Mar. Sci.* 9:808055 (53 ships at Halifax, Vancouver and Churchill):**
  - **Coating age (days since dry-dock) was the only significant predictor of % fouling cover (R² 33%)** and of invertebrate abundance (R² 19%).
  - Ships with coatings >630 days old had a mean of 9.3% cover; those >354 days had a mean of 6,692 individuals.
  - Port residence time (≥20 d) predicted richness only.
  - **Sailing speed was not significant**, possibly because of small sample size.
  - Models explained only 15–33% of variance.
  - [Frontiers](https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2022.808055/full)
- **Static immersion:** an experimental study reports a "rapid increase in biofouling colonization after 10 days of static immersion." [Biofouling 2020, doi 10.1080/08927014.2020.1769612](https://www.tandfonline.com/doi/pdf/10.1080/08927014.2020.1769612). This is from a search snippet; I did not read the full text, so treat it with caution.
- **Arctic voyages:** fouling organisms "generally have poor survivorship during Arctic voyages," but temperate barnacles have survived transit to Canadian Arctic ports on hulls. [Chan et al. 2019, *Global Change Biology* 25:25–38 (PMC7379606)](https://pmc.ncbi.nlm.nih.gov/articles/PMC7379606/)

### Inferences
- **Settlement speed gate** *(my calculation)*:
  - **Assumption:** a ship hull's turbulent boundary layer has u* ≈ 0.03·U, from skin-friction coefficient C_f ≈ 0.0015–0.002, with u*/U = √(C_f/2).
  - **Shear-stress route:** the Larsson stress threshold τ ≈ 0.055 Pa gives u* ≈ √(0.055/1025) ≈ 0.0073 m/s, so U ≈ 0.25 m/s ≈ **0.5 kn**.
  - **Local-velocity route:** with the viscous-sublayer profile u = u*²·y/ν, the velocity at cyprid height (y ≈ 0.25 mm, ν ≈ 1.05×10⁻⁶ m²/s) equals 2.4 cm/s at u* ≈ 0.010 m/s, so U ≈ 0.33 m/s ≈ **0.65 kn**.
  - **Proposed gate function:** A(v) ≈ 1 for v < 0.5 kn and ≈ 0 for v > 2 kn, with a smooth logistic transition between. Turbulent lulls permit some settlement slightly above the mean threshold.
  - **Tidal currents:** at a berth or anchorage, tidal currents (often 0.2–1 m/s) also pass over a "stationary" hull, so A should use speed through water, not speed over ground. This argues for including ocean/tidal current data (e.g. GLORYS) or simply treating port and anchor time as A ≈ 1.
  - **Conflict:** the "barnacle larvae settle mainly when stationary or below about 6 kn" claim in I-Tech's white paper (prior note) is about 10× higher than this lab-derived estimate. I found no primary source for the 6 kn figure.
- **Removal rates while sailing** *(inference)*: model a detachment term D(v, coating, stage).
  - **Foul-release coatings:** remove young soft fouling (sporelings, fresh cyprids) at rate k_rel·max(0, v − v_c), with v_c ≈ 8–12 kn. Remove adult barnacles only above about 15–20 kn, partially. Never remove slime (slime persists above 30 kn).
  - **Biocidal SPC/hybrid:** the main effect of sailing is *polishing* (biocide renewal) and prevention of settlement, not mechanical release. Static immersion lets settled fouling survive.
- **Growth while sailing** *(inference)*: growth of established hard fouling should continue while sailing, temperature-scaled by the SST along track. Settlement is gated off.
  - Lepas grow about 1 mm/day on ships and buoys.
  - Uzun's validation (prior note) shows ΔCF step increases following idle periods, then continued but slower increase while trading.
  - Whether hull barnacles grow faster underway (more food flux) or slower (feeding inhibited at high flow) was not resolved.
- **Idle and lay-up** *(inference)*: long idle periods in warm coastal water are the main hard-fouling "dose."
  - A ≈ 1, P ≈ 1 and g_T high.
  - A threshold of about 10–14 days static (the onset of rapid colonisation, plus the I-Tech 14-day metric) is consistent with larval competence (about 14 days) and early growth.
  - An exposure integral is a reasonable model driver: E = ∫ A(v)·P(x)·g_T(T)·s(S) dt.
  - Lay-up in cold European winter harbours produces little new growth (Evac, vendor, section 1), which supports multiplying by g_T.

### Gaps
- I found no primary source measuring barnacle settlement on full-scale ships vs speed (only lab/flume and panel data), and no source for the vendor "6 kn" threshold.
- I found no data on whether established hull barnacles grow faster or slower while the ship is underway.
- The "10-day static immersion" finding was not read in full text.
- I found no controlled study of fouling accrued during anchorage waiting vs alongside berth.

---

## 6. Published fouling pressure maps or indices

### Takeaway
I found **no free, published, global gridded map of ship-fouling pressure**, academic or from IMO GloFouling. What exists:

| Kind | Examples | How derived |
|---|---|---|
| Regional empirical indices | European waters (Kim et al. 2026); Baltic Fouling Index (Wrange et al. 2020) | Panel or boat fouling ratings regressed on salinity and SST |
| Historical atlas | US Navy *World Atlas of Coastal Biological Fouling* (Part I: Americas, Iceland, Greenland) | Field fouling records |
| Single-variable proxies | Australian species risk (SST provinces vs species tolerance); I-Tech/Marine Benchmark "Fouling Idling" (≥15 °C, ≥14 days; hotspots >25 °C) | Thresholds on SST and idle time |
| Proprietary manufacturer tools | AkzoNobel International "Intertrac Vision" | Big-data forecasting; inputs and maps not public |
| SST-interpolation model | Uzun et al. 2019 | Interpolates panel-test parameters between equatorial and Mediterranean sites by SST |

A global fouling-pressure field for Nautilus would have to be **constructed** from SST, salinity, chlorophyll and coast/port proximity using the functional forms in sections 1–5.

### Cited Findings
- **Kim et al. 2026 (European):** a compiled dataset and "spatial assessment" of biofouling intensity at 35 European sites. Salinity was the dominant predictor (R² ≈ 0.4); temperature, oxygen and phosphate were R² ≤ 0.2. The Mediterranean had the highest intensity. It is intended as a management baseline for ports and marinas. [Chalmers](https://research.chalmers.se/en/publication/550324)
- **Wrange et al. 2020, *J. Environ. Manage.*:** the Baltic Fouling Index, modelled with mean annual SSS and boating-season SST over 2014–2016. [GEOMAR supplement](https://oceanrep.geomar.de/id/eprint/49342/2/1-s2.0-S0301479720303819-mmc1.pdf)
- **US Navy *World Atlas of Coastal Biological Fouling*, Part I:** North America, South America, Iceland and Greenland. A historical (DTIC) atlas; the content was not reviewed. [OpenPolar/DTIC AD0876324](https://openpolar.no/Record/ftdtic:AD0876324)
- **Australian DAFF species biofouling risk assessment:** compares SST ranges of Australian marine provinces with species' thermal tolerances. [DAFF PDF](https://www.agriculture.gov.au/sites/default/files/sitecollectiondocuments/animal-plant/pests-diseases/marine-pests/biofouling-consult/species-biofouling-risk-assessment.pdf)
- **AkzoNobel International "Intertrac Vision":** predicted the speed loss of a globally trading VLCC over 5 years. A separate case projected 1.4% speed loss over 60 months, "in line with actual vessel performance." Inputs and maps are not public. **[VENDOR]** [PCI Magazine](https://www.pcimag.com/articles/112375-big-data-technology-accurately-predicts-realized-vessel-performance-over-five-years)
- **Kim, Liu, Lagerström, Granhag & Ytreberg (2026), *Ocean Engineering* 357:125590:**
  - A semi-empirical tropical framework with three modules: roughness change from tropical coating field tests; resistance and propulsion; maintenance.
  - It predicts roughness, energy penalty and CII.
  - The authors state it is scenario-based and "not a fully validated predictive model."
  - The full text could not be retrieved (download truncated).
  - [Chalmers](https://research.chalmers.se/publication/551806)
- **I-Tech/Safinah (May 2026) white paper:** argues rising SST accelerates barnacle growth, extends fouling seasons and expands high-risk regions. **[VENDOR]** [AJOT](https://www.ajot.com/news/new-research-shows-growing-impact-of-biofouling-as-waters-warm-and-ships-idle-for-longer)
- **AIS-based risk scoring:** I-Tech's idling white paper describes calculating fouling risk from "AIS data, speed, activity, water temperature, length of idling and the location of idling." Vessels operating in waters above 25 °C are at "acute risk of hard fouling." **[VENDOR]** [Selektope idling white paper](https://selektope.com/wp-content/uploads/2021/10/Idling-study-Whitepaper-knowledge-hub.pdf)
- **Regional coating fit:** a study of Indonesian shipping argues that coatings developed for temperate markets underperform in high-productivity tropical waters. [ITS journal](https://journal.its.ac.id/index.php/ijmeir/article/download/9641/8054/26699)

### Inferences
- **Constructed pressure field** *(inference)*: a defensible static "fouling pressure" field (per day of exposure) is
  Π(x, t) = g_T(SST) · s(SSS) · P(dist-to-coast, port) · (1 + α·chl/(chl+K)).
  - Π is evaluated daily on a 0.25° grid with a finer coastal mask.
  - It is then integrated along AIS tracks with the speed gate A(v) for recruitment, and without the gate for growth.
- **Calibration options:**
  - against Uzun's equatorial (about 25 °C) and Mediterranean (about 17 °C) curves;
  - against Kim et al. 2026's European site ratings (salinity-dominated);
  - against fleet observations (Chan et al. 2022: 9.3% mean cover for coating age >630 days at Canadian ports).

### Gaps
- I did not find whether IMO GloFouling published any global risk map. None surfaced in searches, and GloFouling 2022 (prior note) uses only two climate regions.
- I did not find whether Jotun, Hempel or PPG publish public fouling-challenge maps. Their tools (HullKeeper, Hempaguard guarantees) are proprietary.
- The Kim et al. 2026 rating method, data sources and any map figure were not extracted, because full-text PDFs were truncated on download.

---

## 7. Free global datasets for SST, salinity, chlorophyll, coast and ports

### Takeaway
All required drivers are available free:
- **SST:** NOAA OISST v2.1 (0.25°, daily, 1981–present) and Copernicus Marine OSTIA (from 1981 reprocessed; NRT from 2007), plus ERA5 (CC-BY 4.0).
- **Salinity and 3-D T/S/currents:** Copernicus Marine GLORYS12 reanalysis (1/12°, daily, 1993–present). Salinity is also available from SMAP L3 (70 km, 8-day), but satellite salinity is poor within about 40–100 km of land.
- **Chlorophyll:** Copernicus-GlobColour L4 (4 km, daily gap-free or monthly, 1997–present).
- **Distance to coast:** NASA OBPG 0.01° grid (CC0, derived from GSHHS).
- **Coastline:** GSHHG v2.3.7 (LGPL).
- **Ports:** NGA World Port Index (Pub 150, about 3,700 ports, US-government public domain).

Copernicus products require attribution and are free, including for commercial use.

### Cited Findings

| Driver | Dataset | Resolution / period | Access | Licence | Source |
|---|---|---|---|---|---|
| SST | **NOAA OISST v2.1** | 0.25°, daily, **1 Sep 1981 – present**, updated daily. v2.1 replaced v2 on 1 Apr 2020. Inputs: AVHRR/AMSR satellite, ships and buoys, Argo, sea-ice proxy. | NetCDF via HTTPS (NCEI), THREDDS, ERDDAP (no FTP) | Not stated on the product page. NOAA data are customarily US-government public domain; not verified here. | [NCEI OISST](https://www.ncei.noaa.gov/products/optimum-interpolation-sst) |
| SST | **OSTIA reprocessed** (SST_GLO_SST_L4_REP_OBSERVATIONS_010_011, DOI 10.48670/moi-00168) and **OSTIA NRT** (SST_GLO_SST_L4_NRT_OBSERVATIONS_010_001) | REP from **1 Oct 1981**; NRT from **2007**. Daily, gap-filled foundation SST (diurnal signal removed) on a **1/20° (0.05°, about 6 km)** grid. NCEI metadata says "0.054 degree", a minor discrepancy. System described in Good et al. 2020, *Remote Sensing* 12(4):720. NRT DOI 10.48670/moi-00165. | Copernicus Marine Data Store (toolbox/API) | Copernicus Marine licence (free; attribution) | [CMEMS help: OSTIA access](https://help.marine.copernicus.eu/en/articles/4453363-how-to-access-ostia-data-sst); [OpenPolar DOI record](https://openpolar.no/Record/ftdatacite:10.48670%2Fmoi-00168/Details); [CMEMS NRT product](https://data.marine.copernicus.eu/product/SST_GLO_SST_L4_NRT_OBSERVATIONS_010_001/description); [Ifremer Sextant record](https://sextant.ifremer.fr/record/9bee0cb0-343d-421a-9a19-150dd07fb0e5/); [Good et al. 2020](https://www.mdpi.com/2072-4292/12/4/720) |
| SST (+ met) | **ERA5** (hourly single levels, 1940–present) | Hourly. The 0.25° grid was not confirmed for SST in this session. | Copernicus Climate Data Store API | **CC BY 4.0**; attribution to Copernicus required | [ECMWF Confluence](https://confluence.ecmwf.int/x/l-xCDQ); [Purdue RCAC](https://docs.rcac.purdue.edu/datasets/meteorological/ERA5) |
| Salinity, T(z), currents | **GLORYS12 reanalysis** (GLOBAL_MULTIYEAR_PHY_001_030) | **1/12° (0.083°), 50 levels, from 1993**. Daily means of temperature, salinity and currents (dataset cmems_mod_glo_phy_my_0.083deg_P1D-m). The end date is extended periodically: the English page said 16 Sep 2025 and the Spanish mirror said 24 Feb 2026. An "interim" extension exists, which is not verified here. | Copernicus Marine toolbox/API; also mirrored at NCAR GDEX d010049 | Copernicus Marine licence | [CMEMS product](https://data.marine.copernicus.eu/product/GLOBAL_MULTIYEAR_PHY_001_030/description); [PUM](https://documentation.marine.copernicus.eu/PUM/CMEMS-GLO-PUM-001-030.pdf); [NCAR GDEX](https://gdex.ucar.edu/datasets/d010049/) |
| Salinity (satellite) | **RSS SMAP L3 SSS V5.3** (8-day running mean; also monthly) | **About 70 km** (lower noise) plus a 40 km variable; global coverage about every 3 days, 8-day repeat. JPL vs RSS land corrections differ. At 40–100 km from land, SD vs saildrone was 0.51 psu (JPL V5) and 0.56 psu (RSS V4 70 km). | NASA PO.DAAC | NASA open data | [data.gov RSS SMAP V5.3](https://catalog.data.gov/dataset/rss-smap-level-3-sea-surface-salinity-standard-mapped-image-8-day-running-mean-v5-3-valida); [salinity.oceansciences.org](https://salinity.oceansciences.org/data-salinity-05a.htm); [IEEE JSTARS 2022 (DOAJ)](https://doaj.org/article/04dd139a398246d492ed3690fa6b6ef5) |
| Chlorophyll-a | **Copernicus-GlobColour L4** (OCEANCOLOUR_GLO_BGC_L4_MY_009_104) | **4 km**, from **1 Sep 1997**, NetCDF-4. Monthly, plus daily gap-free (space-time interpolated) for some variables. Multi-sensor (SeaWiFS, MODIS, OLCI, …). End dates differ by mirror (Jan 2025 / Jan 2026); NRT companion products extend to present. | Copernicus Marine; Google Earth Engine (daily gap-free 4 km collection, 2023–2025 there) | Copernicus Marine licence | [CMEMS product](https://data.marine.copernicus.eu/product/OCEANCOLOUR_GLO_BGC_L4_MY_009_104); [GEE catalog](https://developers.google.com/earth-engine/datasets/catalog/COPERNICUS_MARINE_OC_GLO_BGC_PLANKTON_MULTI_4KM) |
| Distance to coast | **NASA OBPG "Distance to Nearest Coastline"** | Computed at 0.04° with GMT from GSHHS, bilinearly interpolated to **0.01°**. Units km; **negative over land** (including land-locked water), positive over ocean. Uncertainty up to 1 km. Static (nominal 2009). | GeoTIFF from NASA/GSFC; NetCDF via PacIOOS / NOAA ERDDAP (dist2coast_1deg) | data.gov lists **CC0**. ERDDAP says it is free to use and redistribute, but not for legal use. | [data.gov](https://catalog.data.gov/dataset/distance-to-nearest-coastline-0-01-degree-grid); [PacIOOS ERDDAP](https://pae-paha.pacioos.hawaii.edu/erddap/griddap/dist2coast_1deg.html) |
| Coastline | **GSHHG v2.3.7** (15 Jun 2017) | Five resolutions (full to crude); includes rivers and borders | Download from SOEST/Hawaii; packaged with GMT | **LGPL** (since v2.2.2) | [GSHHG home](https://www.soest.hawaii.edu/pwessel/gshhg) |
| Ports | **NGA World Port Index (Pub 150)** | About 3,700 ports with latitude/longitude and attributes (harbour size, type, etc.). The 27th edition (2019) appears in retailer listings; the current edition was not verified (NGA site returned 503). | msi.nga.mil/Publications/WPI (Access database, shapefile, CSV); archived shapefiles to 2010; ArcGIS feature service mirrors | US-government work, **public domain** ("no copyright claimed under Title 17 U.S.C." on the 2009 edition). One clearinghouse lists "Copyright", which conflicts. | [Wikipedia](https://en.wikipedia.org/wiki/World_Port_Index); [DTIC Pub 150 (2009)](https://apps.dtic.mil/sti/pdfs/ADA510220.pdf); [ArcGIS layer](https://services-eu1.arcgis.com/BuS9rtTsYEV5C0xh/ArcGIS/rest/services/World_Port_Index/FeatureServer/layers) |

**Copernicus Marine licence terms**
- Products are free of charge. Costs are covered "until the end of the service (planned on 30 June 2028)."
- A planned Terms-of-Use update states that users applying the correct acknowledgement "will always be free of charge for any purposes (commercial or not)." I could not confirm whether that update has been published.
- Attribution wording: "Generated using E.U. Copernicus Marine Service Information." Credits must be visible where the data are accessed or redistributed.
- [CMEMS help FAQ](https://help.marine.copernicus.eu/en/articles/4220312-i-just-opened-my-account-but-will-it-still-be-free-in-2-3-or-5-years); [CMEMS licence](https://eds.hub.copernicus.eu/licences/CMEMS-licence)
- **General Copernicus licence:** "free of charge, worldwide, non-exclusive, royalty free and perpetual," with attribution required. [ECMWF Copernicus licence](https://apps.ecmwf.int/datasets/licences/copernicus/)

### Inferences
- **Recommended stack for Nautilus** *(inference)*:
  1. **SST:** OISST v2.1 daily 0.25° as the primary along-track SST. It is simple, long and public-domain-like. OSTIA can be added where finer coastal detail matters.
  2. **Salinity:** GLORYS12 surface (and draft-depth) salinity, daily at 1/12°. It is better than SMAP near coasts and in estuaries, where port calls happen. Caveat: even 1/12° does not resolve inner estuaries such as Antwerp, Hamburg or Shanghai inland berths. Use a port-level override table (fresh/brackish/marine class) keyed to WPI port IDs.
  3. **Chlorophyll:** GlobColour L4 4 km monthly climatology as an optional food/productivity factor.
  4. **Coast and ports:** the NASA 0.01° distance-to-coast grid plus WPI port points (buffered) for the propagule gate P(x).
- **Climatology vs history:** for a forward simulation, daily climatologies (e.g. a 1991–2020 OISST day-of-year mean) are sufficient and cheap. Historical re-runs (e.g. 2019–2025 AIS) should use actual daily fields.
- **Licensing:** all of the above are compatible with an open-source engine, provided Copernicus attribution is shown. GSHHG's LGPL applies if coastline geometry is redistributed. The derived distance grid is CC0.

### Gaps
- The ERA5 SST grid (believed 0.25°) was not confirmed from a primary page in this session. OSTIA's 1/20° grid comes from Copernicus and Ifremer metadata, not from the Good et al. paper text.
- The SMOS L4 (CATDS/BEC) salinity product and NASA OceanColor MODIS-Aqua/VIIRS L3 chlorophyll (4 km/9 km) specifics were not retrieved. Both are free NASA/ESA products and alternatives to GlobColour.
- OISST's explicit licence statement was not found on the product page.
- The current WPI edition and exact port count were not verified (NGA site unavailable, HTTP 503).
- A global *port-polygon* or *anchorage* dataset, which would be better than WPI points for defining "in port/at anchor", was not researched.
