# Factorsets

Versioned, content-addressed emission-factor data. Layout: `<source>/<vintage>/manifest.toml`
plus the CSV files it lists (plain comma-separated, no quoting; `#` lines are comments).

```toml
id = "demo"
publisher = "Nautilus test fixture"
vintage = 2025
license = "CC0-1.0"
redistributable = "yes"   # yes | no | unconfirmed
source_url = "https://example.invalid/demo"
notes = "Synthetic values for tests."

[metadata]                # string values only
unit = "gCO2e/t-km"

[files]
"factors.csv" = "sha256:<hex>"
```

Digest rule: each file's SHA-256 is recorded in `[files]` and checked on load. The factorset
digest is the SHA-256 of `manifest.toml` itself, so it pins every file too; callers may pin it.
Regenerate a file digest with `sha256sum <file>` (prefix the hex with `sha256:`).

## Licensing and redistribution

Record per source whether it may be redistributed. Some sources (Clean Cargo, IATA CO2
Connect, ecoinvent) are not freely redistributable: commit only open data here and load
customer-licensed data from outside the repository.

| Source | Vintage | License | Redistributable |
| --- | --- | --- | --- |
| marnet (searoute-py) | 2026-11-29 | EUPL-1.2 | yes |
| glec v3.1-container | 2024 (Clean Cargo RY2023) | GLEC v3.1, acknowledgement, non-commercial | yes (conditions in manifest) |
