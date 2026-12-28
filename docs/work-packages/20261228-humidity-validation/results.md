# H10 humidity validation

**H10 performed best with the grids normally available at these sites.
It failed the simulated continental outage test.** Keep H9 where PRISM
is available. H6 is a reasonable provisional choice in Alaska and Hawaii.
When a continental station loses PRISM, the evidence favors keeping H9
with its daily correction disabled and using T13 for air temperature.
The study leaves production defaults unchanged.

The [design](package.md), [implementation](artifacts/implementation.sha256)
and [forecasts](artifacts/forecasts.sha256) were frozen at `e8b9574`
before the scorer opened the selected humidity answers. H10 copies the
whole H9 state when PRISM is available and H6 otherwise. H9 combines
spatial estimates of dew point and dew-point depression at fixed air
temperature. H6 uses chained imputation with predictive mean matching.
All comparisons within a row use identical temperature inputs and masks.

## Hourly relative humidity

Each station contributes equally to MAE in percentage points. Differences
are H10 minus the branch it didn't choose. Negative values favor H10.
Intervals use 10,000 paired station resamples. The wins column counts
stations with lower error than the opposite branch. There were no ties.

| Test | Sites | Hidden hours | H6 | H9 | H10 | Difference (95% interval) | Wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| Continental with PRISM | 48 | 61,291 | 5.353 | 4.825 | **4.825** | −0.528 (−0.641 to −0.422) | 45 |
| Same sites without PRISM | 48 | 61,291 | 5.615 | 5.225 | **5.615** | +0.390 (+0.283 to +0.523) | 2 |
| Alaska and Hawaii | 16 | 21,971 | 7.036 | 7.574 | **7.036** | −0.537 (−1.088 to +0.009) | 13 |
| Normal coverage combined | 64 | 83,262 | 5.774 | 5.512 | **5.378** | −0.530 (−0.691 to −0.365) | 58 |

The 48 continental sites come from the national test split. Removing
all three PRISM fields (Tmin, Tmax and daily mean dew point) at the
same sites reversed the result for H10. H9 still beat H6. This isolates
the difference between regional coverage and a missing grid within the
same climate sample. The experiment removed the whole window of PRISM
data. A few missing daily cells in an otherwise intact grid are untested.

No unused Alaska or Hawaii test station had both required channels.
The supplemental check includes 15 Alaska development sites and one in
Hawaii. Fourteen had contributed masked donor data to earlier studies
in other periods. No current target served as a donor here. H6's RH
advantage in this group met the point criterion. Its interval crossed
zero. One Hawaiian station cannot establish performance across Hawaii.

The combined result includes each station once at normal coverage.
It improves on always H6 by 0.396 points and always H9 by 0.134.
The combined interval in the table compares against the reverse rule,
which uses H6 on the continent and H9 in Alaska and Hawaii. This
sample gives Alaska and Hawaii one quarter of the weight. It does
not estimate the mix of sites in national deployment.

## Dew point and daily means

The [station summaries](artifacts/summary.csv) exclude latent dew point
from scoring. The 61 supported stations supplied 78,852 hidden values.
Dew point is in °C. Daily error uses the mean of a complete local day
with at least one hidden report. RH uses percentage points.

| Test | Td sites | H10 hourly Td | Td difference (95% interval) | H10 daily Td | H10 daily RH |
|---|---:|---:|---:|---:|---:|
| Continental with PRISM | 46 | 0.940 | −0.130 (−0.157 to −0.104) | 0.291 | 1.530 |
| Same sites without PRISM | 46 | 1.076 | +0.038 (+0.008 to +0.076) | 0.387 | 1.957 |
| Alaska and Hawaii | 15 | 1.235 | −0.154 (−0.263 to −0.041) | 0.495 | 2.609 |
| Normal coverage combined | 61 | 1.012 | −0.136 (−0.169 to −0.102) | 0.341 | 1.800 |

## What changes with gap duration

The following [diagnostics](artifacts/scores.csv) pool hours. Each cell
gives H10 RH MAE followed by the opposite branch's MAE. Weather and site
composition vary between widths.

| Original block | Continental with PRISM | Simulated outage | Alaska and Hawaii |
|---|---:|---:|---:|
| 1 h | 3.050 / 4.944 | 4.969 / 2.871 | 6.397 / 3.481 |
| 6 h | 4.155 / 5.155 | 5.526 / 4.285 | 7.444 / 6.537 |
| 24 h | 4.852 / 5.390 | 5.733 / 5.115 | 7.504 / 8.123 |
| 168 h | 4.984 / 5.455 | 5.721 / 5.372 | 7.475 / 8.207 |
| 720 h | 4.571 / 5.114 | 5.299 / 5.161 | 6.564 / 7.293 |

H9 had lower pooled RH error at every width on the continent in both
runs. H6's advantage outside coverage came from the longer gaps. The
one-hour comparison there favored H9 by 2.92 points. Use this observation
as a hypothesis for future work. No gap-length threshold was fitted.

| H10 pooled by hour | RH bias | RH MAE | Disagreement on RH ≥ 99% |
|---|---:|---:|---:|
| Continental with PRISM | −0.363 | 4.705 | 4.94% |
| Simulated outage | −0.592 | 5.500 | 5.92% |
| Alaska and Hawaii | −0.650 | 6.985 | 6.54% |
| Normal coverage combined | −0.439 | 5.307 | 5.37% |

## Limits and reproducibility

These are retrospective gaps in 2015–2017. Visible reports on both
sides of the gap were available. Published PRISM and ERA5 fields may
incorporate the withheld station observations. That can understate error
during a real reporting outage. Nearby stations share weather and donors.
Intervals describe this sample. The two continental runs share all their
station answers. These windows are consumed for future humidity validation.
Any revised decision rule needs a new test.

[Replay instructions](../../../research/ghcn-rs/README.md#h10-validation)
cover the sources, cache and isolated prediction. The
[timings](artifacts/timing.csv) include reading inputs, fitting, and
writing H6, H9 and H10 together for 64 sites on Apple M4. With normal
coverage, median time over three ten-worker runs was 2.605 s for
humidity plus 1.691 s for air. With PRISM disabled the respective
medians were 2.649 s and 2.466 s. One worker took 9.466 s and 3.716 s
at normal coverage. Staging, compilation and scoring are separate.
These are comparison runtimes with both estimators computed at each
site. Production H10-only throughput has not been measured.

The independent reviewer `humidity_review` verified the public evidence
against `e8b9574`. All 20 paired summaries, eight bootstrap intervals,
60 pooled results and 226,174 routing checks reconciled. No outstanding
blockers. Rebuilding the station arrays and compiling again reproduced
the forecasts, answer digest, diagnostics and summaries byte for byte.
One- and ten-worker forecasts also matched. Root formatting, Clippy and
tests passed with 256 tests and 10 ignored. The standalone research
suite passed 62 tests and the bound validation binaries passed 19.
