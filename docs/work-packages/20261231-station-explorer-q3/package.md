# Q3 · Can a monthly parameter carry a reliability grade?

2026-12-31 · feat/ghcn from 7ff4c3fa · [Explorer specification](../../specifications/SPEC-STATION-EXPLORER.md#work-packages)

**Decision for ghcn-v4-snotel-v3 — retain descriptive evidence across
both networks and all 21 parameters.** Zero grades before and after Q3.
Keep sample sizes, source counts, review warnings and applicable
validation results visible. The test classifications below stay in the
audit. No thresholds or grades enter the site, data products or generator.

## What would a grade predict?

The [protocol](protocol.md) and [input hashes](artifacts/pins.sha256)
were frozen before applying the candidate rules. An accurate grade
would distinguish error in the assembled station's monthly statistic.
To test that distinction we need independent errors on the same statistic,
grouped by the proposed class. We inspected [all 24 validation results](artifacts/scope.csv)
behind 290,930 references. Eight score hourly errors, twelve score daily
errors and four score energy over 24-hour blocks. **None measures
monthly error by class.** Multiple links to a cohort result reuse the
same test.

For example, errors in reconstructed daily maxima can cancel in a monthly
mean and still distort the standard deviation. The daily mean absolute
error cannot tell us how much cancellation occurred. An observed baseline
also uses a different set of dates. Subtracting it from the assembled
estimate would confound sampling and reconstruction.

## How sensitive is a support rule?

We required both a minimum sample and a minimum share of locally
supported inputs. The central test uses 10 contributing years and 90%
support, with separate sample counts for days, wet events, transitions,
skew and peaks. The [sensitivity table](artifacts/sensitivity.csv)
covers all 42 network and parameter combinations. The denominator
here includes only defined estimates. A cell represents one station,
calendar month and parameter. Parameters can share inputs.

| Network | Defined estimates | Relaxed | Central | Strict |
|---|---:|---:|---:|---:|
| GHCN | 271,391 | 209,090 (77.0%) | 155,346 (57.2%) | 86,053 (31.7%) |
| SNOTEL | 164,304 | 71,731 (43.7%) | 69,180 (42.1%) | 34,974 (21.3%) |

Changing the definition of support can dominate these results.

- **SNOTEL daily precipitation.** Of 7,824 cells, 7,822 meet the
  central test when all accepted daily controls count. Excluding
  agency-estimated controls leaves six. Using only days with 24
  unmarked hours leaves zero. No hourly peak meets the central
  timing test. At 308:AZ:SNTL, July has 929 accepted totals over
  930 days and zero unmarked peak hours across 29 wet Julys.
- **GHCN daily precipitation.** At fixed central sample sizes,
  moving the source cutoff from 80% to 90% to 95% changes the count
  from 9,892 to 4,219 to 2,336. Q1 lacks GHCN daily control grades.
  Its unmarked hours include recovered inputs. Comparing the network
  percentages as a performance ranking would reward differences in
  metadata and sensor coverage.
- **Solar energy.** All 11,433 GHCN mean solar cells below the central
  cutoff have linked component evidence, including 11,424 without
  local sensor history. Conversely, 53,799 GHCN cells across all fields
  meet the central cutoff with no applicable validation link.
- **Peak intensity.** Both peak parameters use the same timing proxy.
  It gives identical tallies even though the half-hour rate also
  requires a correction. Timing support cannot quantify correction
  error. A dry month with no wet peak hours has no timing denominator.

The [distribution](artifacts/distribution.csv) crosses the central test
with each Q2 status. Review and missing-history counts overlap those
columns. The [examples](artifacts/examples.csv) include mixed wind
routes, Porter Canyon and an empty July wet sample at USW00093205.
Four cells have no sample and nine wet skew estimates are undefined.
These 13 cells remain separate even when Q2 reports no modeled gaps.
Sixteen additional defined estimates have no daylight or wet peak
denominator and cannot pass a support test.

A future grade study would require an independently masked evaluation of
the assembled monthly targets with the proposed classes fixed in advance.
The existing result is sufficient for E4's evidence-only path.

## Verification

Use the [refresh](../20261231-station-explorer-refresh/package.md)
Q0, Q1 and Q2 bundles with DuckDB 2.0.1. Run from the repository root.

```sh
bash docs/work-packages/20261231-station-explorer-q3/replay.sh
```

The [audit](audit.sql) checks the pinned local calendar, leap and boundary
cases, [channel totals](artifacts/channel_totals.csv), key coverage,
sample rules, receipt references, threshold boundary fixtures and nested
classifications. The replay reproduced all five CSVs byte for byte.

## Independent review

Independent reviewer explorer_review replayed the five outputs against
the working tree based on 7ff4c3fa, checked the frozen protocol
(3db44c1a prefix) and independently classified all 435,708 packed cells.
All 44 sensitivity and 91 distribution rows matched. Review of all 24
receipt targets confirmed zero grades before and after, with no findings.
See the [shared verification gates](../20261231-station-explorer-refresh/package.md#reproduction-and-verification).
