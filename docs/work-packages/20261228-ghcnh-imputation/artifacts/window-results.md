# Annual rain gauges on the national development masks

2026-12-28 · Evidence mode Ran · [Build and replay](../../../../research/ghcn-rs/README.md#annual-rain-gauges)

Allowing nearby gauges to qualify one calendar year at a time recovered
9,753 more wet hours and produced 1,730 fewer false alarms than the
full-record network. Even so, it missed 59,456 of the 108,623 wet hours.
Keep this as a development control. The small pooled volume error after
scaling hides station errors and does not carry over to the 50-site window.

## Matched results

Each row below uses the same [1,731,867 hidden hours](window-all.csv)
at 202 stations, within each station's measured span in 1980–2025.
Precision measures how often a wet prediction was right. Recall measures
how many observed wet hours were detected. A wet hour has positive rain.
A wet prediction requires probability at least 0.5. We score expected
millimeters separately, including on hours classified dry. Volume bias
is the percent difference between total expected and measured rain
(180,957.2 mm summed over the hidden station-hours).

| Method | No gauge | Precision | Recall | MAE (mm) | RMSE (mm) | Volume bias | p99 (mm) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Full record | 550,126 | 51.36% | 36.29% | 0.1490 | 0.9650 | +1.97% | 2.00 |
| Add annual gauges | 174,701 | 58.00% | 45.26% | 0.1284 | 0.9239 | −3.73% | 2.25 |
| Conditional calibration | 174,701 | 71.05% | 35.64% | 0.1395 | 0.8288 | +5.62% | 1.69 |
| Volume scaling | 174,701 | 58.00% | 45.26% | 0.1293 | 0.9279 | −0.40% | 2.34 |

Measured p99 was 2.50 mm including dry hours. The conditional mean reduced
RMSE but lost wet hours and suppressed large amounts. Scaling retained the
annual model's wet decisions. Against the full-record control it lowered
MAE at 155 sites, raised it at 39 and tied at eight. Giving each site equal
weight, mean absolute error in total volume fell from 187.8 to 95.3 mm
and mean absolute p99 error fell from 0.867 to 0.428 mm.
[Paired counts](window-paired.csv) use the reported station precision.

### Three-year check

The 50 sites share 57,553 hidden hours, 3,745 wet hours and 4,869 mm
of observed rain. All use the same UTC interval from 2019-01-01 08:00
inclusive to 2022-01-01 08:00 exclusive. It spans 26,304 hours per site
including leap day. This is a different sample from the national run.

| Method with [pre-2019 target fits](window-prior.csv) | Precision | Recall | MAE (mm) | RMSE (mm) | Volume bias |
| --- | ---: | ---: | ---: | ---: | ---: |
| Full record | 52.54% | 27.05% | 0.1186 | 0.6517 | −14.90% |
| Add annual gauges | 60.62% | 37.41% | 0.0986 | 0.6277 | −19.05% |
| Conditional calibration | 73.56% | 32.10% | 0.1139 | 0.5828 | +5.20% |
| Volume scaling | 60.62% | 37.41% | 0.1013 | 0.6361 | −7.29% |
| ERA5 | 38.83% | 78.61% | 0.1001 | 0.6012 | +0.94% |
| Annual with ERA5 when no gauge reports | 50.23% | 49.29% | 0.0958 | 0.6307 | −14.88% |

ERA5 detected 2,944 wet hours but generated 4,638 false wet hours.
Using it only when no gauge reported improved MAE and recall over
annual gauges alone. That gain came with 919 additional false alarms.
Event timing, storm totals, geographic transfer, reporting changes and
possible station exposure in reanalysis remain unresolved.

## Inputs and fitting

- The [national preflight](preflight.json) uses 403,248 UTC hours under
  `ghcnh_utc_hour_v1`. The 202 targets have 37,497,294 screened rain
  values, of which 35,765,427 remain visible. We estimate only internal
  missing hours. The independent scorer uses only hidden accepted values.
  Genuine gaps supply neither labels nor training observations.
- The [annual plan](window-plan.json) starts from 1,075 development
  temperature stations outside the rain roster. Distance filters left
  793 candidates. We excluded every new gauge within 1 km of any target
  and limited each target to 150 km. A gauge must pass screening on at
  least 95% of the 8,760 or 8,784 hours in a UTC year before synthetic
  masking. There is no separate monthly threshold. This left 303 gauges
  within reach of 174 targets and 5,581 station-years. Of 48,922,560
  possible hours, 48,467,752 passed screening and 45,794,870 remained
  after applying the station masks. We did not relax target eligibility.
- Combine the existing network with qualifying gauges each year. Select
  the nearest eight by rounded meters then station ID before checking
  hourly availability. Average simultaneous visible amounts and wet
  indicators with inverse squared distance weights. If none report,
  use the target's visible month and UTC hour mean and wet fraction,
  falling back to its overall values for empty groups.
- [Calibration](window-calibration.json) groups paired visible hours by
  estimated amount and wet probability. [Scaling](window-volume.json)
  instead multiplies annual estimates by the station ratio of observed to
  estimated totals on paired hours. Both totals include the same prior
  of 8,766 times the mean hourly rain. Neither changes the fallback.
- The national run uses all visible history. The [retrospective 50-site
  run](window-fifty.csv) fits the paired adjustments inside the window,
  using all visible history for fallback and the scaling prior. Scaled
  volume bias was −9.87%. The [sensitivity run](window-prior.json)
  fits all target statistics strictly before 2019-01-01 00:00 UTC.
  The site roster, annual eligibility and contemporaneous observations
  remain retrospective. All comparisons reuse development masks.
- Data come from NOAA GHCN-Hourly and ERA5 via Open-Meteo
  ([requests](window-requests.txt)). Each response must have 26,328
  consecutive UTC hours on the padded interval and a quarter-degree
  grid point within half a cell of the requested coordinates on both
  axes. Shift hour-ending rain back one hour before clipping. All
  1,315,200 normalized amounts matched the regional extraction.

## Verification and speed

On an Apple M4 with 10 Rayon workers, the cached rebuild and byte
comparison took 7.89 seconds. Median wall times for prediction plus
scoring across [five trials after warm-up](window-timing.csv) were
0.629 s for all targets, 0.389 s for the 50-site window, 0.374 s for
the prior run and 0.044 s for Spokane (USW00004136). Timings include
the sandbox launcher and file I/O, excluding acquisition, staging and
compilation. Trial zero is warm-up. One worker reproduced the prediction
digests and score reports for all four selections.

Independent reviewer `annual_review` inspected the tracked inputs, code
and aggregate evidence at `d4f7e1e` and `d625cbb`, reconciled the pooled
metrics and flagged the fitting windows and spatial validation. We
documented both windows, added the pre-2019 sensitivity and checked
grid alignment. The reviewer verified those changes and the identical
50-site denominators at `c04bee3` with no blockers. Root and research
formatting, Clippy with warnings denied and tests passed. The research
build used the locked release profile. No reserved partition or external
comparator entered this experiment.

The same reviewer reproduced all 16 rows of the paired report from
1,408 station-method rows at `26680de` with no findings. We ran
`stage-annual.sh` against the existing fixture and `replay-annual.sh`
in a fresh directory. The staged files, all three forecast manifests,
three station reports and paired report matched exactly. The
[annual checksums](window-implementation.sha256) identify this extension.
The earlier development checksums describe their original revision.
