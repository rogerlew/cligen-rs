# Single-source climate estimates

EXECUTED-COMPLETE · fix/us-2027-single-source · 25 December 2026

Audit precipitation eligibility and correct the agreement display of the current
1996–2025 B3.8 estimate. Preserve the published snapshots, raw source values,
fixed thresholds, original screening evidence and generator behavior.
Keep reserved point observations sealed. Validate the 10,958 Gregorian
days and 10,950 native Daymet dates, keeping leap days and omitting
eight leap-year December 31 dates. Require complete native months and
24 years of support. Run calendar, leap, edge and gap tests before reads.

## Dew-point investigation before grading

Recover the complete native 1996–2025 series for each estimator. Expect
10,958 Gregorian gridMET and PRISM dates per field and 10,950 Daymet
labels per sampled location. Record valid counts separately. Preserve
early and provisional gridMET dates with their status for the full-series
investigation and compare with the permanent-only mask. Calculate each
estimator on its own complete months and compare with a matched-date
sensitivity. Keep valid dew points above daily minimum temperature.
GHCN comparisons use only linked, QC-passing measurements in the original
development partition, limited to documented dates. No reserved data reads.

The [dew-point results](artifacts/dew.md) cover all three products and
two gridMET methods. The [acquisition and replay](artifacts/acquisition.md)
reproduced all daily input digests and station summaries on the second
analysis. All 30 years of gridMET specific humidity and Daymet vapor
pressure are available in their respective domains. Use specific humidity
for the gridMET estimate. This choice reflects the development comparison,
without independent calibration.

## 2027.b6.6 results

Recomputed the 12 monthly parameters on each source's own calendar at
the reviewed locations. The [field audit](artifacts/periods.csv) and
[method](artifacts/acquisition.md) identify the full-period inputs and
exceptions. We included early and provisional gridMET dates and used
the existing 24-year minimum. All available precipitation and humidity
series have 30 complete years. Solar energy and temperature have the
documented exceptions. Neither location corrections nor generators changed.

The operator selected PRISM, gridMET specific humidity and Daymet vapor
pressure with weights of 25%, 25% and 50% where all are present. Compare
the estimates before weighting. The [492 development comparisons](artifacts/dew.csv)
show 0.93 °C mean absolute difference for the blend and 0.21 °C for PRISM
alone. These observations can share inputs with the products. The weights
reflect an existing modeling choice. They do not minimize development error.

Use available precipitation estimates, including Daymet alone. At 55
stations this restores 660 months of all five precipitation measures.
Of those stations, 51 have Daymet only, three have PRISM and gridMET,
and one has PRISM and Daymet. The 51 also gain 612 months of dew point.
Three very dry Julys with no positive events still use the historical
tuple. One resolved station lacks any grid and keeps all 144 parameters.
The [regional comparison](artifacts/windows.json) retains 2,416 paired
stations. Average annual precipitation was 893.7 mm, down 3.0 mm from
the 1991–2020 snapshot. Both window and estimation changes contribute.

## Agreement

The [catalog audit](artifacts/check.json) confirms that all 51
Daymet-only stations move from A to S. The two with corrected locations
already had A in 2027.b6.5. A further 76 single-source estimates at mixed
stations bring the total to 7,420. Eight estimates lack any direct
comparator. Both groups stay out of the warning rate, including two
raw severe screens. Only the 377,325 comparable estimates count.
The remaining 159 cells retain history and 13,248 belong to 92 unresolved
records. The thresholds and exclusion of climate change remain in force.

| A | B | C | D | F | S | E | U |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 840 | 767 | 801 | 145 | 68 | 51 | 1 | 92 |

In the [comparison with 2027.b6.5](artifacts/movement.json), 244
stations improved, 491 declined and 1,886 kept the same letter among
stations graded in both snapshots. Denominators changed at 77 stations.
The former PRISM-only dew-point calculation assigned zero discrepancy.
The new product range averages 2.05 °C where both versions have a score.
For wet after wet we compare only the inputs used in the estimate.
Previously gridMET entered the spread even where the model excluded
it. It remains visible in charts and provides the fallback when neither
other grid supplies a wet predecessor. The mean discrepancy on paired
months fell from 0.080 to 0.037. These changes in evidence affect grades
without establishing a change in accuracy.

## Verification

[Replay](artifacts/replay.md) reproduced identical science, charts and
exports. The [independent calculation](artifacts/check.py) matched every
station warning rate, all 32,064 estimated dew points to file precision
and all six prior downloads and 2,673 prior comparison payloads. The
[project replay](artifacts/project.json) covers all seven versions.

For each of the [previous](artifacts/prior-smoke.json) and
[current](artifacts/smoke.json) versions, all 2,673 stations produced
3,652 daily records in a ten-year run with the pinned faithful executable.
The generator accepted batches after exhausting its retry limit 1,620
times at 569 stations, compared with 1,532 times at 559 stations in the
previous snapshot. This [existing generator behavior](../../specifications/SPEC-QUALITY-REPORT.md)
limits what the compatibility run establishes. No stochastic acceptance
or independent calibration claim follows from it.

Both calendar preflights, 13 model tests, six notebook tests, five
release tests, chart and station readback, PRISM colors, Ruff, Prettier,
Node syntax, actionlint, cargo fmt, Clippy with warnings denied and
cargo test passed (256 passed, 10 ignored). No production crate changed.
Public builds repeated exactly. See the [ExecPlan](../../exec-plans/20261225-us-2027-single-source.md).

## Independent review

The independent agent review_native reviewed 87b60e8 through 48296a6
and the field audit in periods.py and periods.csv. Clean result with no
blockers or material findings. The reviewer recounted the inputs in
both periods, verified the seven gridMET fields across 210 files and
reproduced all 32,064 native dew-point blends with zero maximum difference.
The reviewer separately checked direct source counts, both warning counts,
station grades and grade transitions. Examples included Annette (144 S),
ak505076 (E), ak500657 (U), ca041428 (C, 21/143 and one S), ca041758
(B, 9/132 and 12 S) and Seligman (B, 16/144).

## Private review deployment

The public, staged, review and full builds passed desktop and mobile
Chromium and axe checks at 1,366 and 390 pixels. The full diagnostic
build stayed on loopback. After independent review, exchanged the review
tree on forest port 8040 with a retained rollback copy. All 2,730 files
matched the [manifest](artifacts/manifest.sha256) over HTTPS. Five
diagnostic and unavailable paths returned 404. All 34 live desktop and
mobile captures matched the local review build. In the 209 sparse
station charts the live check confirmed 3,230 historical omissions,
11,818 displayed values and 15 retained precipitation values.

Snapshot 2027.b6.6 remains provisional. The research branch includes
the earlier notebook stack and the independent review policy from main.
Hosted publication still requires integration of that stack through
reviewed pull requests. No public default changed.
