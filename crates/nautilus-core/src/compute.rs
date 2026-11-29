//! The ISO 14083 computation: legs, hub stays and whole chains.

use crate::{
    CoreError, Ctx, ElementResult, EmissionIntensity, MethodProfile, OriginDestination, Scope,
};
use nautilus_model::{
    ChainElement, Consignment, DataQuality, HubStay, Leg, LegSource, SourceKind, Tier,
    TransportChain,
};
use nautilus_trace::{MethodId, Provenance, Traced};
use nautilus_units::{GramsCO2e, GramsCO2ePerTonne, GramsCO2ePerTonneKm, Kilometres};
use serde::Serialize;

/// Result of a whole chain.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChainResult {
    /// Method that produced the result.
    pub method: MethodId,
    /// GWP set identifier.
    pub gwp: String,
    /// Reported scope.
    pub scope: Scope,
    /// Per-element results, in chain order.
    pub elements: Vec<ElementResult>,
    /// Total tank-to-wheel emissions.
    pub co2e_ttw: Traced<GramsCO2e>,
    /// Total well-to-tank emissions.
    pub co2e_wtt: Traced<GramsCO2e>,
    /// Total well-to-wheel emissions (TTW + WTT).
    pub co2e_wtw: Traced<GramsCO2e>,
    /// Non-CO2 aviation effects; not computed yet.
    pub non_co2_aviation: Option<Traced<GramsCO2e>>,
}

impl ChainResult {
    /// The total for the reported scope.
    pub fn headline(&self) -> &Traced<GramsCO2e> {
        match self.scope {
            Scope::Ttw => &self.co2e_ttw,
            Scope::Wtt => &self.co2e_wtt,
            Scope::Wtw => &self.co2e_wtw,
        }
    }
}

fn finish(
    element_id: &str,
    mode: Option<nautilus_model::Mode>,
    ttw: f64,
    wtt: f64,
    inputs: [&Provenance; 2],
    p: &dyn MethodProfile,
    what: &'static str,
) -> Result<ElementResult, CoreError> {
    let m = p.id();
    let ttw = Traced::derived(GramsCO2e(ttw), "TTW emissions", &inputs).with_method(m.clone());
    let wtt = Traced::derived(GramsCO2e(wtt), "WTT emissions", &inputs).with_method(m.clone());
    let wtw = Traced::derived(
        ttw.value + wtt.value,
        "WTW emissions",
        &[&ttw.node, &wtt.node],
    )
    .with_method(m);
    if ![ttw.value, wtt.value, wtw.value]
        .iter()
        .all(|g| g.0.is_finite())
    {
        return Err(CoreError::NonFinite(what));
    }
    Ok(ElementResult {
        element_id: element_id.to_string(),
        mode,
        ttw,
        wtt,
        wtw,
    })
}

/// Computes one leg: mass x distance x TOC intensity, split into TTW, WTT and WTW.
pub fn compute_leg(
    leg: &Leg,
    c: &Consignment,
    p: &dyn MethodProfile,
    ctx: &Ctx,
) -> Result<ElementResult, CoreError> {
    let distance: Traced<Kilometres> = match (leg.distance, &leg.source) {
        (Some(d), LegSource::Supplied { quality }) => {
            Traced::leaf(d, "supplied distance").with_quality(*quality)
        }
        (Some(d), LegSource::Inferred { rule_id }) => {
            Traced::leaf(d, format!("inferred distance (rule {rule_id})")).with_quality(
                DataQuality {
                    tier: Tier::Default,
                    source_kind: SourceKind::Secondary,
                },
            )
        }
        (None, _) => p.distance_model().distance(
            &OriginDestination {
                origin: leg.origin.clone(),
                destination: leg.destination.clone(),
            },
            leg.mode,
        )?,
    };
    let mass = Traced::leaf(c.mass, "consignment mass");
    let activity = Traced::derived(
        mass.value * distance.value,
        "transport activity",
        &[&mass.node, &distance.node],
    );
    let i: Traced<EmissionIntensity> = p.toc_provider().intensity(&leg.toc, ctx)?;
    let g = p.gwp();
    let ttw = activity.value * GramsCO2ePerTonneKm(g.co2e(&i.value.ttw));
    let wtt = activity.value * GramsCO2ePerTonneKm(g.co2e(&i.value.wtt));
    finish(
        &leg.id,
        Some(leg.mode),
        ttw.0,
        wtt.0,
        [&activity.node, &i.node],
        p,
        "leg emissions",
    )
}

/// Computes one hub stay: mass x HOC intensity, split into TTW, WTT and WTW.
pub fn compute_hub(
    h: &HubStay,
    c: &Consignment,
    p: &dyn MethodProfile,
    ctx: &Ctx,
) -> Result<ElementResult, CoreError> {
    let mass = Traced::leaf(c.mass, "consignment mass");
    let i = p.hoc_provider().intensity(&h.hoc, ctx)?;
    let g = p.gwp();
    let ttw = mass.value * GramsCO2ePerTonne(g.co2e(&i.value.ttw));
    let wtt = mass.value * GramsCO2ePerTonne(g.co2e(&i.value.wtt));
    finish(
        &h.id,
        None,
        ttw.0,
        wtt.0,
        [&mass.node, &i.node],
        p,
        "hub emissions",
    )
}

/// Computes a validated chain; totals are sequential folds over the elements in order.
pub fn compute_chain(
    chain: &TransportChain,
    p: &dyn MethodProfile,
    ctx: &Ctx,
) -> Result<ChainResult, CoreError> {
    chain.validate()?;
    let c = &chain.consignment;
    let elements = chain
        .elements
        .iter()
        .map(|e| match e {
            ChainElement::Leg(l) => compute_leg(l, c, p, ctx),
            ChainElement::Hub(h) => compute_hub(h, c, p, ctx),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let ttw_nodes: Vec<&Provenance> = elements.iter().map(|e| &e.ttw.node).collect();
    let wtt_nodes: Vec<&Provenance> = elements.iter().map(|e| &e.wtt.node).collect();
    let co2e_ttw = Traced::derived(
        elements.iter().map(|e| e.ttw.value).sum::<GramsCO2e>(),
        "chain TTW total",
        &ttw_nodes,
    )
    .with_method(p.id());
    let co2e_wtt = Traced::derived(
        elements.iter().map(|e| e.wtt.value).sum::<GramsCO2e>(),
        "chain WTT total",
        &wtt_nodes,
    )
    .with_method(p.id());
    let co2e_wtw = Traced::derived(
        co2e_ttw.value + co2e_wtt.value,
        "chain WTW total",
        &[&co2e_ttw.node, &co2e_wtt.node],
    )
    .with_method(p.id());
    Ok(ChainResult {
        method: p.id(),
        gwp: p.gwp().id().to_string(),
        scope: p.scope(),
        elements,
        co2e_ttw,
        co2e_wtt,
        co2e_wtw,
        non_co2_aviation: None,
    })
}
