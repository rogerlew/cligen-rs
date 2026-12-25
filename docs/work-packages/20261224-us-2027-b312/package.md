# B3.12 · Show grid agreement on the map

EXECUTED-COMPLETE · 24 December 2026

The coverage map gave 2,409 of 2,765 current records the same color.
Restore useful distinctions and familiar A–D marks. Continue the
notebook stack at 1aca834 on research/us-2027-b312. Current origin/main
329953b lacks it. Reuse verified categorical data only. No new science
inputs, fitting, generator changes or changes to the downloads.

Keep B3.11 physical cutoffs and separate time comparison. Use the
share of comparable cells within one existing scale as a descriptive
station index. Check the distribution in both windows and give the
user a way to compare a particular measure and month across stations.
Keep location and coverage filters. Verify on phone and desktop, check
archives, run repository gates and verify the private deployment.

## Decision 20

The [B3.11 evidence](../20261224-us-2027-b311/package.md) remains
unchanged. Display narrow, moderate, wide and very wide as A–D.
The [interface specification](../../specifications/SPEC-US-2027-B6.md)
defines copied codes and links. A dash means one grid, H retained
history and ? unresolved. None receives a grade.

Count comparable monthly cells equally, including measures with
correlated inputs. Report the fraction in A or B, showing numerator
and denominator. After looking at both distributions, choose round,
fixed display breaks for differentiation. Do not refit them by region,
window, filter or map extent.

| Station grade | Share in A or B | 1996–2025 | 1991–2020 |
|---|---|---:|---:|
| A | At least 70% | 718 | 293 |
| B | 60% to below 70% | 954 | 846 |
| C | 50% to below 60% | 764 | 1,136 |
| D | Below 50% | 185 | 346 |
| Ungraded | No comparisons | 144 | 144 |

In each window, 51 records have only one grid for estimates, one
uses only historical values and 92 are unresolved. All records appear
in counts, including eight with conflicting coordinates omitted from
the map. Dew point has no multi-grid comparison and stays in station
detail only.

A narrow range can reflect shared inputs. This display makes no
claim about prediction error or which climate fits a particular
site. Different coverage changes the mix of eligible cells. Use the
measure and month view for a specific concern. At Seligman the October
high has a 0.37 °C range (A) and a separate +1.13 °C shift. The old
F remains in the station archive.

## Replay and verification

Use the existing B3.11 review input and staged downloads with the
[B3.11 build and checks](../20261224-us-2027-b311/artifacts/replay.md).
Skip input regeneration, use this package's manifest in place of
the B3.11 site digest and check the [counts](artifacts/counts.json)
from the repository root.

```bash
set -eo pipefail
pkg=docs/work-packages/20261224-us-2027-b312/artifacts
node "$pkg/counts.cjs" "$r/review" | cmp - "$pkg/counts.json"
(cd "$r" && sha256sum --check "$OLDPWD/$pkg/manifest.sha256")
```

Compared all 796,320 positions across both periods to B3.11 and checked
grades again with only the stored bands. Verified 755,252 estimates,
including 685,004 multi-grid comparisons, and replayed chart and
seasonal checks. The catalog, comparison payloads and four downloads
matched B3.11 byte for byte. Only app.js, atlas.css, decisions.html
and the two index pages changed in the private build.

Public builds matched on repeat. Public, staged, private review and
full builds passed file and route checks. Ran four pages tests, six
model tests, Ruff, Prettier, Node syntax, actionlint, cargo fmt, Clippy
with warnings denied and cargo test (256 passed, 10 ignored).
No production crate changes.

Chromium 147 and axe passed at widths 1,366 and 390 in all four
modes. Exchanged only the private preview directory on tailnet port
8040 after verifying the previous manifest. Kept a B3.11 rollback
copy. Verified all 2,726 files over HTTPS, checked private route
exclusions, followed a marker to the selected cell at both widths
and checked copy, monthly tables and archived grades. The notebook
stack remains separate from public deployment and main integration.
