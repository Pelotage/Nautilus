//! Loads the committed MARNET sea-network factorset.

use nautilus_factors::Factorset;
use std::path::Path;

#[test]
fn marnet_factorset_loads() {
    // Validates the committed factorset: digests verify and row counts match.
    // Oracle: the counts printed by tools/marnet/convert.py (nodes: 9692, edges: 15862).
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../factorsets/marnet/searoute-py-2026-11-29");
    let fs = Factorset::load(&dir).unwrap();
    assert_eq!(fs.table("nodes.csv").unwrap().rows.len(), 9692);
    assert_eq!(fs.table("edges.csv").unwrap().rows.len(), 15862);
}
