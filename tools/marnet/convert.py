"""Convert the MARNET sea-network GeoJSON (searoute-py) into a Nautilus factorset.

Usage:
    python3 -I tools/marnet/convert.py <in.geojson> <out_dir> --source-url <url> --retrieved <YYYY-MM-DD>
    python3 -I tools/marnet/convert.py --self-test

Writes nodes.csv, edges.csv and manifest.toml into <out_dir>; output is byte-deterministic.
Licence of the output data: EUPL-1.2 (Eurostat MARNET, via searoute-py).
"""
import argparse
import collections
import hashlib
import json
import math
import sys
import tempfile
from pathlib import Path

R_KM = 6371.0088  # must match nautilus_geo::EARTH_MEAN_RADIUS_KM


def wrap_lon(lon):
    lon = (lon + 180.0) % 360.0 - 180.0
    return 180.0 if lon == -180.0 else lon


def rnd(x):
    return round(x, 6) + 0.0  # + 0.0 turns -0.0 into 0.0


def haversine_km(a, b):
    p1, p2 = math.radians(a[0]), math.radians(b[0])
    dl = math.radians(b[1] - a[1])
    h = math.sin((p2 - p1) / 2) ** 2 + math.cos(p1) * math.cos(p2) * math.sin(dl / 2) ** 2
    return 2 * R_KM * math.asin(math.sqrt(h))


def sha(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def convert(raw, out_dir, source_url, retrieved):
    """Converts GeoJSON bytes; writes files to out_dir; returns the summary dict."""
    feats = json.loads(raw)["features"]
    lines, skipped = [], 0  # lines: (passage, [(lat, lon), ...])
    for f in feats:
        g = f.get("geometry") or {}
        if g.get("type") != "LineString":
            skipped += 1
            print(f"warning: skipping non-LineString feature ({g.get('type')})", file=sys.stderr)
            continue
        pts = [(rnd(y), rnd(wrap_lon(x))) for x, y, *_ in g["coordinates"]]
        pts = [(la, 180.0 if lo == -180.0 else lo) for la, lo in pts]
        lines.append(((f.get("properties") or {}).get("passage") or "", pts))

    nodes = sorted({p for _, pts in lines for p in pts})
    ids = {p: i for i, p in enumerate(nodes)}
    edges, dups, conflicts, zero = {}, 0, 0, 0
    for passage, pts in lines:
        for p, q in zip(pts, pts[1:]):
            a, b = sorted((ids[p], ids[q]))
            if a == b:
                zero += 1
                continue
            if (a, b) not in edges:
                edges[(a, b)] = passage
                continue
            dups += 1
            old = edges[(a, b)]
            if old and passage and old != passage:
                raise SystemExit(f"error: edge {a}-{b} has passages {old!r} and {passage!r}")
            if old != passage:
                conflicts += 1
                edges[(a, b)] = old or passage

    nodes_csv = "id,lat,lon\n" + "".join(
        f"{i},{la:.6f},{lo:.6f}\n" for i, (la, lo) in enumerate(nodes)
    )
    keys = sorted(edges)
    edges_csv = "a,b,km,passage\n" + "".join(
        f"{a},{b},{haversine_km(nodes[a], nodes[b]):.6f},{edges[(a, b)]}\n" for a, b in keys
    )
    manifest = f'''id = "marnet-searoute-py"
publisher = "Eurostat (MARNET) via searoute-py"
vintage = 2026
license = "EUPL-1.2"
redistributable = "yes"
source_url = "{source_url}"
notes = "Network origin: Oak Ridge National Laboratory CTA Global Shipping Lane Network 2000, enriched by Eurostat with AIS-based lines around Europe; converted by tools/marnet/convert.py."

[metadata]
upstream_sha256 = "{sha(raw)}"
distance_unit = "km"
earth_radius_km = "{R_KM}"
retrieved = "{retrieved}"
converter = "tools/marnet/convert.py"

[files]
"nodes.csv" = "{sha(nodes_csv.encode())}"
"edges.csv" = "{sha(edges_csv.encode())}"
'''
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    for name, text in (("nodes.csv", nodes_csv), ("edges.csv", edges_csv), ("manifest.toml", manifest)):
        (out / name).write_bytes(text.encode())  # bytes: no newline translation

    parent = list(range(len(nodes)))

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for a, b in keys:
        parent[find(a)] = find(b)
    sizes = collections.Counter(find(i) for i in range(len(nodes)))
    return {
        "features read": len(feats),
        "features skipped": skipped,
        "nodes": len(nodes),
        "edges": len(edges),
        "duplicate edges merged": dups,
        "passage conflicts": conflicts,
        "zero-length dropped": zero,
        "components": len(sizes),
        "largest component sizes": sorted(sizes.values(), reverse=True)[:10],
        "nodes on lon 180": sum(1 for _, lo in nodes if lo == 180.0),
        "edges per passage": dict(sorted(collections.Counter(v for v in edges.values() if v).items())),
    }


def self_test():
    ls = lambda c, p=None: {"type": "Feature", "properties": {"passage": p},
                            "geometry": {"type": "LineString", "coordinates": c}}
    gj = {"type": "FeatureCollection", "features": [
        ls([[178.0, 0.0], [180.0, 0.0]], "suez"),
        ls([[-180.0, 0.0], [-179.0, 0.0]]),
        ls([[-179.0, 0.0], [-180.0, 0.0]]),  # duplicate of the previous edge, reversed
        ls([[0.0, 0.0], [1.0, 0.0]]),
    ]}
    with tempfile.TemporaryDirectory() as d:
        s = convert(json.dumps(gj).encode(), d, "https://example.invalid", "2026-01-01")
        edges = (Path(d) / "edges.csv").read_text().splitlines()[1:]
    assert s["components"] == 2, s  # the antimeridian chain and the 0-1 degree edge
    assert s["nodes on lon 180"] == 1, s
    assert s["nodes"] == 5 and s["edges"] == 3, s  # lons 178, 180, -179, 0, 1
    assert s["duplicate edges merged"] == 1, s
    assert s["edges per passage"] == {"suez": 1}, s
    assert any(e.endswith(",suez") for e in edges), edges
    # Oracle: 1 degree of arc on the equator = R * pi / 180.
    km = [float(e.split(",")[2]) for e in edges if e.endswith(",")]
    assert any(abs(k - 111.195) <= 0.001 for k in km), km
    assert abs(haversine_km((0, 0), (0, 1)) - R_KM * math.pi / 180) < 1e-9
    print("self-test ok")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("input", nargs="?")
    ap.add_argument("out_dir", nargs="?")
    ap.add_argument("--source-url")
    ap.add_argument("--retrieved")
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not (a.input and a.out_dir and a.source_url and a.retrieved):
        ap.error("input, out_dir, --source-url and --retrieved are required")
    for k, v in convert(Path(a.input).read_bytes(), a.out_dir, a.source_url, a.retrieved).items():
        print(f"{k}: {v}")


if __name__ == "__main__":
    main()
