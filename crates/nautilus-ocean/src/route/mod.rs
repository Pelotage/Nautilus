//! MARNET sea-route graph and shortest feasible distance (SFD).

mod passage;
pub use passage::{Passage, PassagePolicy};

use nautilus_core::{CoreError, DistanceModel, OriginDestination};
use nautilus_factors::{FactorError, Factorset, Table, parse_f64};
use nautilus_geo::{Graph, NO_TAG, great_circle};
use nautilus_model::{DataQuality, Location, Mode, SourceKind, Tier};
use nautilus_trace::{FactorRef, Traced};
use nautilus_units::Kilometres;
use std::fmt;

/// Largest allowed distance from a location to its nearest network node.
pub const MAX_SNAP_KM: f64 = 100.0;

/// Errors from building or querying the sea-route graph.
#[derive(Debug, Clone, PartialEq)]
pub enum OceanRouteError {
    /// Factorset loading or parsing failed.
    Factors(FactorError),
    /// Nearest network node is farther than [`MAX_SNAP_KM`].
    SnapTooFar {
        /// Id of the location that could not be snapped.
        location_id: String,
        /// Distance to the nearest node, km.
        km: f64,
    },
    /// No path under the passage policy.
    NoRoute {
        /// Origin location id.
        from: String,
        /// Destination location id.
        to: String,
    },
    /// The network files are inconsistent.
    BadNetwork(String),
}

impl fmt::Display for OceanRouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Factors(e) => write!(f, "factors: {e}"),
            Self::SnapTooFar { location_id, km } => write!(
                f,
                "{location_id} is {km:.1} km from the sea network (max {MAX_SNAP_KM} km)"
            ),
            Self::NoRoute { from, to } => write!(f, "no sea route from {from} to {to}"),
            Self::BadNetwork(m) => write!(f, "bad sea network: {m}"),
        }
    }
}

impl std::error::Error for OceanRouteError {}

impl From<FactorError> for OceanRouteError {
    fn from(e: FactorError) -> Self {
        Self::Factors(e)
    }
}

/// MARNET network: graph plus node coordinates.
#[derive(Debug, Clone)]
pub struct SeaRouteGraph {
    /// Weighted graph; edge tags are [`Passage::code`].
    pub graph: Graph,
    /// `(lat, lon)` in degrees per node id.
    pub nodes: Vec<(f64, f64)>,
    /// Factorset the network came from.
    pub factor: FactorRef,
}

/// Validated `(a, b, km, tag)` edges from `edges.csv`; `n` is the node count.
fn parse_edges(t: &Table, n: usize) -> Result<Vec<(usize, usize, f64, u32)>, OceanRouteError> {
    let (ca, cb, ck, cp) = (
        t.column("a")?,
        t.column("b")?,
        t.column("km")?,
        t.column("passage")?,
    );
    let mut out = Vec::with_capacity(t.rows.len());
    for (i, row) in t.rows.iter().enumerate() {
        let line = i + 2; // header is line 1
        let id = |c: usize| row[c].parse::<usize>().ok().filter(|v| *v < n);
        let (Some(a), Some(b)) = (id(ca), id(cb)) else {
            return Err(OceanRouteError::BadNetwork(format!(
                "bad endpoint on edge {line}"
            )));
        };
        let km = parse_f64(t, i, ck, &t.file)?;
        if km < 0.0 {
            return Err(OceanRouteError::BadNetwork(format!(
                "negative km on edge {line}"
            )));
        }
        let tag = match row[cp].as_str() {
            "" => NO_TAG,
            s => Passage::from_tag(s)
                .ok_or_else(|| {
                    OceanRouteError::BadNetwork(format!("unknown passage {s} on edge {line}"))
                })?
                .code(),
        };
        out.push((a, b, km, tag));
    }
    Ok(out)
}

impl SeaRouteGraph {
    /// Builds the graph from `nodes.csv` and `edges.csv` of a MARNET factorset.
    pub fn from_factorset(fs: &Factorset) -> Result<Self, OceanRouteError> {
        let nt = fs.table("nodes.csv")?;
        let (ci, clat, clon) = (nt.column("id")?, nt.column("lat")?, nt.column("lon")?);
        let mut nodes = Vec::with_capacity(nt.rows.len());
        for (i, row) in nt.rows.iter().enumerate() {
            if row[ci].parse::<usize>().ok() != Some(i) {
                return Err(OceanRouteError::BadNetwork(format!(
                    "node ids must be 0..n in order; line {} has id {}",
                    i + 2,
                    row[ci]
                )));
            }
            nodes.push((
                parse_f64(nt, i, clat, &nt.file)?,
                parse_f64(nt, i, clon, &nt.file)?,
            ));
        }
        let mut graph = Graph::new(nodes.len());
        for (a, b, km, tag) in parse_edges(fs.table("edges.csv")?, nodes.len())? {
            graph.add_undirected(a, b, km, tag);
        }
        Ok(Self {
            graph,
            nodes,
            factor: fs.factor_ref(),
        })
    }

    /// Nearest node to `(lat, lon)` and its great-circle distance in km; ties go to the lower id.
    pub fn nearest_node(&self, lat: f64, lon: f64) -> (usize, f64) {
        let p = Location {
            id: String::new(),
            lat_deg: lat,
            lon_deg: lon,
        };
        let mut q = Location {
            id: String::new(),
            lat_deg: 0.0,
            lon_deg: 0.0,
        };
        let mut best = (0, f64::INFINITY);
        for (i, &(la, lo)) in self.nodes.iter().enumerate() {
            (q.lat_deg, q.lon_deg) = (la, lo);
            let d = great_circle(&p, &q).0;
            if d < best.1 {
                best = (i, d);
            }
        }
        best
    }

    fn snap(&self, loc: &Location) -> Result<(usize, f64), OceanRouteError> {
        let (n, km) = self.nearest_node(loc.lat_deg, loc.lon_deg);
        if km > MAX_SNAP_KM {
            return Err(OceanRouteError::SnapTooFar {
                location_id: loc.id.clone(),
                km,
            });
        }
        Ok((n, km))
    }

    /// Shortest feasible distance: snap to the network, route avoiding closed passages, snap out.
    pub fn sfd(
        &self,
        from: &Location,
        to: &Location,
        policy: &PassagePolicy,
    ) -> Result<Traced<Kilometres>, OceanRouteError> {
        let (n_o, snap_o) = self.snap(from)?;
        let (n_d, snap_d) = self.snap(to)?;
        let path = self
            .graph
            .shortest_path(n_o, n_d, |t| {
                Passage::from_code(t).is_none_or(|p| !policy.closed.contains(&p))
            })
            .ok_or_else(|| OceanRouteError::NoRoute {
                from: from.id.clone(),
                to: to.id.clone(),
            })?;

        let mut used: Vec<&str> = Vec::new();
        for p in path.tags.iter().filter_map(|t| Passage::from_code(*t)) {
            if used.last() != Some(&p.tag()) {
                used.push(p.tag());
            }
        }
        let mut label = if used.is_empty() {
            "network path (no passage)".to_string()
        } else {
            format!("network path via {}", used.join(", "))
        };
        if !policy.closed.is_empty() {
            let mut closed: Vec<&str> = policy.closed.iter().map(|p| p.tag()).collect();
            closed.sort_unstable();
            label.push_str(&format!("; closed: {}", closed.join(", ")));
        }

        let q = DataQuality {
            tier: Tier::Modelled,
            source_kind: SourceKind::Secondary,
        };
        let leaf = |km: f64, l: &str| Traced::leaf(Kilometres(km), l).with_quality(q);
        let (o, p, d) = (
            leaf(snap_o, "snap origin"),
            leaf(path.km, &label).with_factor(self.factor.clone()),
            leaf(snap_d, "snap destination"),
        );
        Ok(Traced::derived(
            Kilometres(snap_o + path.km + snap_d),
            "sea distance (SFD)",
            &[&o.node, &p.node, &d.node],
        )
        .with_quality(q)
        .with_factor(self.factor.clone()))
    }
}

/// Ocean [`DistanceModel`]: SFD over the MARNET network.
#[derive(Debug, Clone)]
pub struct SfdDistance {
    /// Sea network.
    pub graph: SeaRouteGraph,
    /// Closed passages.
    pub policy: PassagePolicy,
}

impl DistanceModel for SfdDistance {
    /// `m` is ignored: this model is ocean-only.
    fn distance(&self, od: &OriginDestination, _m: Mode) -> Result<Traced<Kilometres>, CoreError> {
        self.graph
            .sfd(&od.origin, &od.destination, &self.policy)
            .map_err(|e| CoreError::Distance(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Validates: an edge with a passage tag outside the 14 MARNET tags is rejected with the
    /// documented message. Oracle: hand-built two-row table; tag "atlantis" is not in the list.
    #[test]
    fn unknown_passage_tag_rejected() {
        let t = Table {
            file: "edges.csv".into(),
            header: ["a", "b", "km", "passage"].map(String::from).to_vec(),
            rows: vec![
                ["0", "1", "1.0", "suez"].map(String::from).to_vec(),
                ["1", "2", "1.0", "atlantis"].map(String::from).to_vec(),
            ],
        };
        assert_eq!(
            parse_edges(&t, 3),
            Err(OceanRouteError::BadNetwork(
                "unknown passage atlantis on edge 3".into()
            ))
        );
    }

    /// Validates: a negative edge length is rejected. Oracle: hand-built one-row table.
    #[test]
    fn negative_km_rejected() {
        let t = Table {
            file: "edges.csv".into(),
            header: ["a", "b", "km", "passage"].map(String::from).to_vec(),
            rows: vec![["0", "1", "-1.0", ""].map(String::from).to_vec()],
        };
        assert!(matches!(
            parse_edges(&t, 2),
            Err(OceanRouteError::BadNetwork(_))
        ));
    }
}
