#!/usr/bin/env python3
"""Enforce crate layering: a nautilus-* crate may only depend on lower-ranked
nautilus-* crates, and the rank-5 mode crates must not depend on each other.
plans/0001-engine-architecture.md defines the layering.

Usage: check_architecture.py [metadata.json]  (default: cargo metadata --no-deps)
"""
import json
import subprocess
import sys

RANKS = {
    "nautilus-units": 0, "nautilus-model": 1, "nautilus-trace": 2,
    "nautilus-factors": 3, "nautilus-geo": 3, "nautilus-core": 4,
    "nautilus-ocean": 5, "nautilus-air": 5, "nautilus-road": 5,
    "nautilus-parcel": 5, "nautilus-spend": 5, "nautilus-chain": 6,
    "nautilus-uncertainty": 7, "nautilus-io": 7, "nautilus-cli": 8,
}


def main():
    if len(sys.argv) > 1:
        with open(sys.argv[1]) as f:
            meta = json.load(f)
    else:
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps"],
            check=True, capture_output=True, text=True).stdout
        meta = json.loads(out)
    bad, n = [], 0
    for pkg in meta["packages"]:
        a = pkg["name"]
        if not a.startswith("nautilus-"):
            continue
        n += 1
        for dep in pkg["dependencies"]:
            b = dep["name"]
            if not b.startswith("nautilus-") or dep.get("kind") == "dev":
                continue
            if a not in RANKS or b not in RANKS:
                reason = "unknown crate, add it to the rank table"
            elif RANKS[a] == 5 and RANKS[b] == 5:
                reason = "mode isolation"
            elif RANKS[b] >= RANKS[a]:
                reason = f"layering (rank {RANKS[a]} -> rank {RANKS[b]})"
            else:
                continue
            bad.append(f"{a} -> {b}: {reason}")
    if bad:
        print("\n".join(bad))
        sys.exit(1)
    print(f"architecture ok ({n} crates)")


if __name__ == "__main__":
    main()
