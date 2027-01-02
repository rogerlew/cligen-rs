# Refresh the combined explorer against B5

Base 7ff4c3fa. Build locally from the pinned GHCN v4 and SNOTEL v3
pair. Preserve original bundles and historical references. Require
1,729 sites and 20,748 profiles. The independent [calendar inventory](artifacts/axis.csv)
counts 325,427,975 UTC interval starts. Shift by each station's fixed
offset once for local dates. Verify [endpoints and leap days](artifacts/boundaries.csv).
Hours outside record bounds are absent. Daily statistics require 24 hours,
monthly peaks complete months and seasonal summaries complete calendar
years. Reconcile raw availability separately from fill, outside and
review masks before publishing. No grading or model change in this step.

## Result

The [source fingerprints](artifacts/q0.json) identify B5 station-climate-v4
and snotel-climate-v3. All 854 earlier stations remain. The 875 additions
bring GHCN to 1,077 alongside 652 SNOTEL. Eleven GHCN spans shortened
(ten later starts and one earlier end). All SNOTEL spans were unchanged.

The [Q1 audit](artifacts/q1.txt) covers 435,708 cells. The [Q2 audit](artifacts/q2.txt)
has 69,240 linked, 150,156 partially linked, 5,265 without a tested fill
and 211,047 without applicable validation. The 290,930 links reuse 24
distinct tests. Both networks supply native hourly peak means and
30-minute estimates. GHCN has 19 I7 stations and SNOTEL has 139.
The current site uses the same six-row list, profile and line charts as
before. The original US 2027 project and earlier local site remain separate.

## Reproduction and verification

From the root, using the pinned [B5 releases](../../../research/ghcn-rs/station-explorer/release.sh)
and DuckDB 2.0.1, run the following commands. The new bundles live under
this package's ignored raw directory. Use the [E2 instructions](../20261231-station-explorer-e2/package.md)
to finish the site. No network download or public deployment is involved.

```sh
x=research/ghcn-rs/station-explorer
bash "$x/verify.sh"
bash "$x/evidence/replay.sh"
bash "$x/validation/replay.sh"
```

Q0 through Q2 each reproduced byte for byte. Q0 rejected six damaged
copies or states covering archive identity, flags, duplicate stations,
monthly keys, calendar integrity and missing sources. Both desktop and
mobile exercised map navigation, direct links, directory, profile,
evidence and reader pages with external requests blocked.

**Review against 7ff4c3fa.** Independent reviewer explorer_review checked
every profile digest, all 435,708 estimates and observed baselines,
290,930 references and 22,477 seasonal and annual summary rows. The
largest summary discrepancy was below 1e-9. We distinguished recovered
reports from raw and modeled hours, suppressed misleading evidence
headings on 12 undefined statistics, and pinned the Q2 assets in the
builder. The reviewer verified the fixes. No blockers remain.

Shared gates for refresh, E2 and Q3 passed. Repository formatting,
Clippy with warnings denied and tests passed (256 passed, 10 ignored).
The four standalone research crates also passed formatting, release
Clippy and all eight tests. No production generator code changed.
