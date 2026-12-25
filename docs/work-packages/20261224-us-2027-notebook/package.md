# US 2027 · Integrate the observations, weights and Daymet preview

Status: EXECUTED-COMPLETE · 2026-12-24

The operator requested integration of the B33-notebook preview into the
active US notebook. The supplied notebook.patch was built at 248a5dc.
Its SHA-256 is 16fbc03cec3551cd4e7a5833ea8035fecf9d16d85ed292fb4fe1a2ec7f61c737.
Integrate into research/us-2027-b35 at d0c6466. Main 329953b lacks the
parent packages. Preserve the earlier builds and station archives.

1. Apply the patch at its base in a temporary index, merge into B3.5
   and resolve the notebook, style and Daymet overlaps. Preserve the
   [notebook contract](../../specifications/SPEC-US-2027-B6.md), all four
   investigations and all eleven decisions.
2. Check the observation and release tables against the public B3
   evidence. Verify map boundaries and filtered counts without changing
   the scientific thresholds or data. No new climate analysis.
3. Check public reproducibility, staged downloads, full local preview,
   browser behavior, accessibility and repository gates. Push the
   integrated changes only to the active topic.

## Integration evidence

The page builder retains the Methods navigation state for Observations
and the Investigations state for B3.3 through B3.5. The merged style
sheet includes both the persistence tables and the new responsive tables.
The Daymet page links to all three later investigations. The release
notes also identify B3.4 and the B3.5 3-to-4 PRISM to Daymet ratio for
wet after wet as development work. No station release decision changed.

Static review matched the table to the [B3 results](../20261224-us-2027-b3a-b3b/artifacts/results.md),
[scales and weights](../20261224-us-2027-b3a-b3b/artifacts/climate.py)
and [B3.2 source rule](../../specifications/SPEC-US-2027-B6.md).
The browser checks exercise both cutoff signs. The middle band is
strictly inside ±5%. Values exactly 5% or 20% from the midpoint go in
the intermediate bands. The chart still uses its original bins.

| Active annual map filter | Below −20% | −20% to −5% | Inside ±5% | +5% to +20% | Above +20% |
|---|---:|---:|---:|---:|---:|
| All | 2 | 96 | 1,560 | 838 | 121 |
| PRISM and gridMET within 5% | 2 | 66 | 1,454 | 739 | 96 |
| West of 110°W | 1 | 47 | 151 | 265 | 106 |
| Both filters | 1 | 23 | 113 | 206 | 87 |

Ran the [replay checks](artifacts/replay.md) on forest. The counts above
matched a separate count from the published Daymet data. Public builds
were byte-identical. Public, staged and private checks covered 30, 32
and 2,797 assets respectively, with 2,765 station routes each.
The archives, catalog, original Daymet data, earlier comparisons and
station routes matched both source previews. The observations page,
guide script and Daymet style and script matched the isolated preview.
See the [staged hashes](artifacts/staged.sha256) and [tree digest](artifacts/tree.sha256).

Staged and full Playwright runs passed in Chromium 147.0.7727.15 at
1,366 and 390 pixels. Checked Methods navigation, coverage, model weights,
the five color matches, map filters, earlier investigations, station links,
decision anchors, both downloads and automated axe checks. Inspected the
map on desktop and phone and both added tables on phone. Checked local
links and static anchors. Ruff and formatting passed on nine Python files.

Rust format and Clippy passed. Two interrupted test processes left an
empty output lock in the ignored golden-test directory. A retry reported
the lock. After verifying no process held it, moved it to the private
scratch directory. The full cargo test rerun passed with 256 successes
and 10 ignored tests. No production Rust function changed.

The integrated preview is retained at
`~/.local/share/cligen-rs/B35-notebook/verified/staged/` on forest.
This integration updates the active B3.5 notebook. Hosted publication
remains subject to the existing B6 main-only workflow.
