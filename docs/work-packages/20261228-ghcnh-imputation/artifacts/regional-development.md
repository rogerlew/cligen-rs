# ERA5 and neighboring gauges at 50 development stations

2026-12-28 · Evidence mode **Ran** · [Replay](../../../../research/ghcn-rs/README.md#regional-storm-diagnostics)

Combining ERA5 and gauges reduced pooled rainfall RMSE to 0.547 mm and
brought the hidden-hour total within 0.9% of observations. The same model
missed 822 of 1,205 complete wet spells and estimated less than half of the
observed wet-hour 99th percentile. **Keep the controls.** No method has
demonstrated the storm fidelity needed for daily forcing or station files.

## What was measured

The [50 development sites](regional-sites.csv) are the existing timing
cohort, including Spokane, Alaska and Hawaii. They do not constitute a
representative or independent geographic sample. The [preflight](regional-preflight.txt)
checked both fields against their own first and last observations before
acquisition. Each spans the same 26,304 UTC hours from 2019-01-01 08:00
inclusive to 2022-01-01 08:00 exclusive, including leap day. A window
year starts at 08:00 UTC everywhere. Local days differ across sites.

| Field | Visible | Artificially hidden | Natural gaps |
| --- | ---: | ---: | ---: |
| Temperature | 1,249,589 | 57,719 | 7,892 |
| Precipitation | 1,241,441 | 57,553 | 16,206 |

Every missing key received a prediction within the field's support.
Only hidden accepted measurements contribute to scores. All 50 sites
contributed to both fields. This retrospective test fits on visible
observations in the same three years, including after outages. The
[annual study](window-results.md) uses different donor eligibility and
training periods. Its full-history scores cannot be compared directly.

[ERA5 from ECMWF through Open-Meteo](https://open-meteo.com/en/docs/historical-weather-api)
supplied 50 distinct nearest cells, 1,315,200 values per variable and
about 36 MiB of source JSON. The query disables elevation adjustment.
Temperature uses the UTC timestamp. Rain at the next timestamp describes
the preceding hour. The extra day covers the right edge. Normalization
checks units, clock, distance, finiteness and the one-hour shift. All
26,304 Spokane pairs agreed with the earlier series. Reanalysis may
incorporate station information. This exposure remains unresolved.

The [network](regional-edges.csv) has 139 directed edges across 47
distinct full-record and 85 supplementary gauges. The [original plan](regional-plan.json)
allows up to eight gauges at distances over 1 and at most 150 km. The
supplementary series are development temperature donors whose rain failed
the long-record screen but passed QC for at least 95% of this window.
The exporter verifies their [outage masks](regional-blocks.csv) before
using them. Missing donors never contribute imputed values. The
short-window choice uses availability metadata for the whole interval.
It does not establish prospective eligibility or resolve historic aliases.

## Controls and paired results

Temperature uses ERA5 with an additive station correction by month and
UTC hour. For rain, the corrected ERA5 control uses station means and
wet fractions in four ERA5 bins, zero, (0, 0.5), [0.5, 2) and at least
2 mm. Empty bins use raw ERA5. Distance weighting uses inverse squared
distance, with raw ERA5 when no gauge reports. A terrain variant multiplies
each weight by exp(−ridge height / 500 m). The ridge is the excess above
the higher endpoint from three interior samples on the
[2024 3DEP mosaic](../../20261226-ghcn/package.md#ned-2024-terrain-acquisition).
All edges had DEM samples and 77 had a positive ridge. This is a coarse
barrier test. Volume scaling uses visible observed and estimated totals
and leaves wet decisions unchanged.

The [joint estimate](regional-joint-plan.json) crosses the four ERA5
bins with four gauge bins plus a missing-gauge state. Each station cell
receives 24 observations of prior weight at the station's corrected ERA5
mean and wet fraction. The [rank test](regional-rank-plan.json) maps the
average of ERA5 and expanded gauge estimates to the visible station
distribution by empirical midpoint rank. Zero stays dry. These are
sequential development tests using the same masks.

| Rain method | RMSE mm | Predicted total mm | Wet hits | Missed hours | False wet hours | Brier |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ERA5 | 0.601 | 4,914.7 | 2,944 | 801 | 4,638 | 0.0945 |
| Corrected ERA5 | 0.570 | 5,124.6 | 1,386 | 2,359 | 734 | 0.0397 |
| Full-record gauges | 0.653 | 4,291.0 | 1,997 | 1,748 | 2,762 | 0.0762 |
| Expanded | 0.634 | 4,144.8 | 1,849 | 1,896 | 1,846 | 0.0595 |
| Expanded with terrain | 0.635 | 4,140.3 | 1,846 | 1,899 | 1,989 | 0.0601 |
| Expanded with scaling | 0.656 | 4,800.3 | 1,849 | 1,896 | 1,846 | 0.0595 |
| Joint | 0.547 | 4,912.0 | 1,724 | 2,021 | 662 | 0.0360 |
| Joint with scaling | 0.547 | 5,015.6 | 1,724 | 2,021 | 662 | 0.0360 |
| Rank | 0.761 | 4,763.6 | 2,128 | 1,617 | 1,421 | 0.0528 |

Observed rain sums to 4,869.0 mm across station-hours, including 3,745
positive measurements. Wet decisions use probability at least 0.5.
Expected amounts contribute to totals even on classified dry hours. A
well-calibrated expectation can therefore produce misleadingly good
totals for a storm sequence. The [scores](regional-scores.csv) include
all ten methods, block lengths, years and results excluding Spokane.
The [first controls](regional-baseline.csv) and
[joint run](regional-joint.csv) retain their original values.

- Temperature MAE fell from 2.102 to 1.504 °C and RMSE from 2.865 to
  2.074 °C with station correction. RMSE improved at 48 of 50 sites.
- Expansion cut hours without gauges from 28,951 to 10,433 and sites
  with no gauges on any hidden hour from 20 to seven. Its total rain
  deficit reached 14.9%. The terrain adjustment improved RMSE at 15
  sites, tied at 21 and worsened at 14.
- Against corrected ERA5, joint reduced RMSE at 33 sites, tied at seven
  and worsened at ten. Its equal-site mean RMSE fell from 0.445 to 0.421 mm.
  Excluding Spokane, pooled RMSE fell from 0.580 to 0.558 mm. Rank
  improved MAE at 35 sites but worsened RMSE at 45 against joint.
  [Station means](regional-summary.csv) and [paired differences](regional-pairs.csv)
  use published station precision. No sampling uncertainty is implied.

## Storm limits

The [event plan](regional-events-plan.json) defines wet runs within
uninterrupted scored hours. A complete run has a dry observation on
each side in the same series. There were 1,205 complete observed runs
and 214 censored ones. Any wet overlap prevents a miss, including with
a censored prediction. Reverse the roles to count false events. Timing
errors use only complete, one-to-one overlaps. Their different sample
sizes preclude ranking methods by onset MAE.

| Method | Missed complete runs | False complete runs | Timing pairs | Onset MAE h | Amount p99 on observed wet hours, mm |
| --- | ---: | ---: | ---: | ---: | ---: |
| ERA5 | 414 | 769 | 261 | 1.98 | 5.00 |
| Corrected ERA5 | 897 | 170 | 167 | 1.44 | 3.52 |
| Expanded | 700 | 456 | 295 | 1.27 | 5.86 |
| Joint | 822 | 153 | 230 | 1.04 | 4.80 |
| Rank | 702 | 403 | 273 | 1.01 | 9.10 |

[Wet-hour p99](regional-events.csv) was 9.70 mm observed. The all-hour
p99 in the ordinary scores was 2.20 mm. Over contiguous scored windows
of 1, 6 and 24 hours, observed maxima were 51.6, 95.0 and 118.7 mm.
Joint maxima were 6.64, 31.57 and 70.43 mm. Maxima may occur at
different sites and times. They describe the masked sample only.

The [decision sensitivity](regional-threshold-plan.json) retained every
amount and probability. [None of nine cutoffs](regional-thresholds.csv)
matched or exceeded rank's wet hits and complete event recovery with
no more false hours or false events. At 0.3, joint recovered 550 more
wet hours and 173 more complete events than at 0.5, adding 944 false
wet hours. Keep 0.5 as the primary control. Fit any alternative on
training data alone. Next test whether nearby gauges lead or lag the
target consistently on visible training storms. Freeze time and
geographic exclusions first and retain a zero-lag control.

## Performance and review

The [replay](../../../../research/ghcn-rs/replay-regions.sh) regenerated
the coverage receipt, normalized grid, terrain edges, masked gauges,
68,184,828-byte feature pack, frozen forecasts and five final reports.
It checked the predictions and reports byte for byte on this Mac.
Use the [checksums](regional-implementation.sha256) for the standalone
crate inputs and evidence at revision a14be12 plus the timing harness.

The [timing harness](../../../../research/ghcn-rs/time-regions.zsh)
starts a fresh sandbox and scorer process for each iteration. It excludes
compilation, grid acquisition, preparation, report comparison and separate
storm and threshold diagnostics. Rust 1.95.0 release, Apple M4, 32 GiB,
macOS 27.0.1, ten Rayon workers. Discard iteration zero. The median of
five warm prediction plus scoring runs was 0.196 s in the
[initial run](regional-timing.csv) and 0.203 s in the
[final run](regional-timing-final.csv). Local cache timings carry no
national throughput guarantee.

Both root and research formatting, Clippy with warnings denied and test
suites passed. The standalone crate ran 24 tests including seven for
this experiment. Unsandboxed prediction failed closed. An altered
prediction manifest failed before output in all three scoring modes.

Independent reviewer **national_review** examined regional code and
aggregate evidence only.

- be26100 and b5b31a4. The coverage query undercounted uninterrupted
  records. 699f234 corrected the null-side join for five donor entries,
  checked the following ERA5 timestamp and hardened missing terrain
  handling. Donor choices, masks and predictions remained identical.
  The reviewer verified the fix and the joint calculation at 53354cc.
- 6d90f5e and 24fb38d. All preceding results, 43 paired contrasts and
  12 station summaries reconciled. The timing command and environment
  are now recorded above.
- 8766ef1. All 510 event rows reconciled with hourly counts. Pooled
  counts, timing errors and rolling maxima agreed with site rows.
  The reviewer recommended parsing the authenticated manifest bytes
  without reopening the file.
- 7e3bc83 and a14be12. The reviewer verified that change, all nine
  cutoff aggregates and agreement of all 51 primary rows with the
  hourly and event reports. No unresolved blocking findings for
  development. The author ran the local replay.

No external comparison, reserved scoring, production forcing or
station parameter generation occurred. Reporting changes, station moves,
alias exclusions, auxiliary fields, uncertainty and independent validation
remain open. The national screen and 1980–2025 observation bounds are
unchanged. Future station parameters remain limited to 1996–2025.
