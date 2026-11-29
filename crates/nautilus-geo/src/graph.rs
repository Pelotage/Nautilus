//! Weighted undirected graph with deterministic Dijkstra.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Tag for edges without a passage/restriction tag.
pub const NO_TAG: u32 = 0;

/// Weighted undirected graph; edges carry a length in km and a `u32` tag.
#[derive(Debug, Clone)]
pub struct Graph {
    adj: Vec<Vec<(usize, f64, u32)>>,
}

/// A shortest path result.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    /// Total length in km, summed along the path in order.
    pub km: f64,
    /// Node ids from start to end inclusive.
    pub nodes: Vec<usize>,
    /// `tags[i]` is the tag of the edge `nodes[i]` -> `nodes[i + 1]`.
    pub tags: Vec<u32>,
}

#[derive(Clone, Copy)]
struct State {
    dist: f64,
    node: usize,
}

impl PartialEq for State {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for State {}
impl PartialOrd for State {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for State {
    // Reversed so the max-heap pops the smallest distance, then smallest node id.
    fn cmp(&self, o: &Self) -> Ordering {
        o.dist
            .total_cmp(&self.dist)
            .then_with(|| o.node.cmp(&self.node))
    }
}

impl Graph {
    /// Creates a graph with `n_nodes` nodes and no edges.
    pub fn new(n_nodes: usize) -> Self {
        Self {
            adj: vec![Vec::new(); n_nodes],
        }
    }

    /// Adds an undirected edge of `km` kilometres with `tag`.
    ///
    /// # Panics
    /// If `a` or `b` is out of range, or `km` is negative or non-finite
    /// (callers validate data first).
    pub fn add_undirected(&mut self, a: usize, b: usize, km: f64, tag: u32) {
        let n = self.adj.len();
        assert!(
            a < n && b < n,
            "edge node out of range: {a}-{b} with {n} nodes"
        );
        assert!(
            km.is_finite() && km >= 0.0,
            "edge length must be finite and >= 0, got {km}"
        );
        self.adj[a].push((b, km, tag));
        self.adj[b].push((a, km, tag));
    }

    /// Number of nodes.
    pub fn len(&self) -> usize {
        self.adj.len()
    }

    /// True if the graph has no nodes.
    pub fn is_empty(&self) -> bool {
        self.adj.is_empty()
    }

    /// Shortest path from `from` to `to` using only edges whose tag satisfies
    /// `allowed`. Ties break deterministically (smaller node ids win).
    /// Returns `None` if out of range or unreachable.
    pub fn shortest_path(
        &self,
        from: usize,
        to: usize,
        allowed: impl Fn(u32) -> bool,
    ) -> Option<Path> {
        let n = self.adj.len();
        if from >= n || to >= n {
            return None;
        }
        let mut best = vec![f64::INFINITY; n];
        let mut pred: Vec<Option<(usize, u32)>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        best[from] = 0.0;
        heap.push(State {
            dist: 0.0,
            node: from,
        });
        while let Some(State { dist, node }) = heap.pop() {
            if node == to {
                break;
            }
            if dist > best[node] {
                continue;
            }
            for &(next, km, tag) in &self.adj[node] {
                if !allowed(tag) {
                    continue;
                }
                let new = dist + km;
                let tie = new == best[next] && pred[next].is_some_and(|(p, _)| node < p);
                if new < best[next] || tie {
                    best[next] = new;
                    pred[next] = Some((node, tag));
                    heap.push(State {
                        dist: new,
                        node: next,
                    });
                }
            }
        }
        if best[to].is_infinite() {
            return None;
        }
        let (mut nodes, mut tags) = (vec![to], Vec::new());
        let mut cur = to;
        while let Some((p, t)) = pred[cur] {
            if cur == from {
                break;
            }
            nodes.push(p);
            tags.push(t);
            cur = p;
        }
        nodes.reverse();
        tags.reverse();
        Some(Path {
            km: best[to],
            nodes,
            tags,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn five() -> Graph {
        let mut g = Graph::new(5);
        g.add_undirected(0, 1, 1.0, NO_TAG);
        g.add_undirected(1, 4, 1.0, NO_TAG);
        g.add_undirected(0, 2, 0.5, NO_TAG);
        g.add_undirected(2, 3, 0.5, 7);
        g.add_undirected(3, 4, 0.5, NO_TAG);
        g
    }

    // Validates: the cheaper of two routes is chosen. Oracle: hand sums,
    // 0-1-4 = 2.0 km vs 0-2-3-4 = 1.5 km.
    #[test]
    fn picks_shorter_route() {
        let p = five().shortest_path(0, 4, |_| true).unwrap();
        assert_eq!(p.km, 1.5);
        assert_eq!(p.nodes, vec![0, 2, 3, 4]);
    }

    // Validates: a disallowed tag forces the detour. Oracle: hand sum 0-1-4 = 2.0 km.
    #[test]
    fn closed_tag_forces_detour() {
        let p = five().shortest_path(0, 4, |t| t != 7).unwrap();
        assert_eq!(p.km, 2.0);
        assert_eq!(p.nodes, vec![0, 1, 4]);
        assert!(!p.tags.contains(&7));
    }

    // Validates: unreachable target gives None. Oracle: node 2 has no edges.
    #[test]
    fn disconnected_is_none() {
        let mut g = Graph::new(3);
        g.add_undirected(0, 1, 1.0, NO_TAG);
        assert_eq!(g.shortest_path(0, 2, |_| true), None);
    }

    // Validates: from == to is a zero-length single-node path. Oracle: definition.
    #[test]
    fn same_node_is_zero() {
        let p = five().shortest_path(3, 3, |_| true).unwrap();
        assert_eq!(
            p,
            Path {
                km: 0.0,
                nodes: vec![3],
                tags: vec![]
            }
        );
    }

    // Validates: out-of-range endpoints give None. Oracle: graph has 5 nodes.
    #[test]
    fn out_of_range_is_none() {
        let g = five();
        assert_eq!(g.shortest_path(0, 5, |_| true), None);
        assert_eq!(g.shortest_path(9, 0, |_| true), None);
    }

    // Validates: exact ties resolve to the smaller predecessor id, every run.
    // Oracle: 0-1-3 and 0-2-3 are both 2 km; rule picks predecessor 1.
    #[test]
    fn ties_are_deterministic() {
        for _ in 0..100 {
            let mut g = Graph::new(4);
            g.add_undirected(0, 2, 1.0, NO_TAG);
            g.add_undirected(2, 3, 1.0, NO_TAG);
            g.add_undirected(0, 1, 1.0, NO_TAG);
            g.add_undirected(1, 3, 1.0, NO_TAG);
            assert_eq!(
                g.shortest_path(0, 3, |_| true).unwrap().nodes,
                vec![0, 1, 3]
            );
        }
    }

    // Validates: tags[i] belongs to edge nodes[i]->nodes[i+1]. Oracle: the tags
    // assigned at construction (3 on 0-1, 5 on 1-2).
    #[test]
    fn tags_align_with_edges() {
        let mut g = Graph::new(3);
        g.add_undirected(0, 1, 1.0, 3);
        g.add_undirected(1, 2, 1.0, 5);
        let p = g.shortest_path(0, 2, |_| true).unwrap();
        assert_eq!(p.tags.len(), p.nodes.len() - 1);
        assert_eq!(p.tags, vec![3, 5]);
    }
}
