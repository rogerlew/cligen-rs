# Six-hour transition between T13 and T14

**Neither taper met all the adoption criteria.** Keeping the daily
extrema fixed reduced the apparent benefit at midnight and raised
average change error over the adjoining six hours. Allowing extrema
to move gave better point estimates for both measures, but daily
minimum temperature error increased. Keep T14 with normal coverage
and T13 for outages. Leave the partial-coverage handoff experimental.

## Switch and adjoining changes

The [plan](package.md), [code and inputs](artifacts/implementation.sha256)
and [forecasts](artifacts/forecasts.sha256) were frozen in `580a561`.
Both tapers change only missing air temperatures on the covered side.
The first covered hour gets 19/343 of the T14 estimate and the
remainder from T13. T14 reaches full weight at hour seven. The guarded
version also retains extremal hours and limits other estimates to
the hard-switch range of the local day. H13 uses each resulting path.

The table shows mean absolute error (MAE) in signed hourly temperature
changes in °C. Every model uses the same consecutive hidden reports.
Compute the mean within each station first and weight stations equally.

| Where | Stations | Pairs | Hard | Plain | Guarded |
|---|---:|---:|---:|---:|---:|
| Switch, both directions | 44 | 305 | 1.194 | 1.060 | 1.110 |
| Loss of PRISM | 36 | 145 | 1.190 | 1.082 | 1.128 |
| Return of PRISM | 39 | 160 | 1.142 | 0.917 | 0.978 |
| Six adjoining steps | 47 | 1,860 | 0.884 | 0.874 | 0.898 |
| Adjoining before loss | 37 | 896 | 0.993 | 0.991 | 0.993 |
| Adjoining after return | 44 | 964 | 0.786 | 0.760 | 0.789 |

Direction-specific rows include different sets of stations. The
combined rows pool both directions within each station first.
[Paired station bootstrap results](artifacts/primary.csv) for the
guarded taper relative to hard switching were −0.084 °C at switches
(95% interval −0.213 to +0.046) and +0.013 °C on adjoining steps
(−0.019 to +0.048). At switches 26 stations improved, two tied
and 16 worsened. The interval includes zero and the adjoining point
estimate rose. The test therefore fails both comparison criteria.
The adjoining increase is uncertain. The plain differences were
−0.134 °C (−0.271 to +0.007) and −0.010 °C (−0.040 to +0.018).

At the same switches, continuous T13 scored 1.066 °C and intact T14
scored 1.019 °C. The observed 95th percentile of absolute change
was 2.20 °C. Hard switching gave 2.46 °C, plain taper 1.92 °C and
guarded taper 1.93 °C. Both tapers damped the upper tail.

## Where the guard mattered

Each row below compares two consecutive covered hours at the indicated
distances from the nearest uncovered hour. These are descriptive MAEs
in °C from the [distance breakdown](artifacts/summary.csv).

| Hours | Pairs | Hard | Plain | Guarded |
|---|---:|---:|---:|---:|
| 1–2 | 302 | 0.909 | 0.895 | 0.899 |
| 2–3 | 304 | 0.836 | 0.845 | 0.865 |
| 3–4 | 306 | 0.791 | 0.784 | 0.810 |
| 4–5 | 311 | 0.782 | 0.756 | 0.786 |
| 5–6 | 318 | 1.000 | 0.983 | 0.992 |
| 6–7 | 319 | 0.920 | 0.915 | 0.919 |

The [blind audit](artifacts/taper.csv) found 4,002 missing air hours
in the six-hour band. The plain taper changed 3,356 hard-switch
estimates and guarding affected 333 of those estimates. After H13
resolution the plain taper changed daily extrema on 253 of 52,651
station dates, including edge fragments in the denominator. The
guarded taper preserved every extreme before and after resolution.

A [post-score diagnostic](artifacts/guard.csv) counted pairs where
the guard changed either endpoint. This comparison weights individual
pairs equally. On 58 affected switch pairs the plain MAE was 0.723 °C
and guarded MAE was 0.951 °C. On 255 affected adjoining pairs it rose
from 0.825 to 0.885 °C. The two tapers agreed on all remaining pairs.
The subset is defined by the forecasts and does not independently
establish the effect on other stations.

## Full-window accuracy

MAE uses °C for air and dew point (Td) and percentage points for RH.
Daily comparisons require a complete 24-hour reference for the
corresponding channel with at least one hidden report.

| Quantity | Cases | Hard | Plain | Guarded |
|---|---:|---:|---:|---:|
| Hourly air | 40,636 | 1.02308 | 1.02323 | 1.02306 |
| Daily minimum | 2,873 | 0.42086 | 0.42635 | 0.42086 |
| Daily maximum | 2,873 | 0.33077 | 0.33082 | 0.33077 |
| Hourly RH | 40,468 | 5.869 | 5.877 | 5.875 |
| Hourly Td | 40,557 | 1.1783 | 1.1780 | 1.1789 |
| Daily RH | 2,814 | 1.531 | 1.535 | 1.533 |
| Daily Td | 2,836 | 0.3025 | 0.3025 | 0.3024 |

At air switches the guarded taper lowered RH change MAE from 5.665
to 5.478 points. Across adjoining steps it rose from 4.810 to 4.871.
At the separate moisture switches RH change MAE rose from 5.280 to
5.373. H13 can respond to air estimates elsewhere in the window
through its fitted humidity model. The air path itself matched T13
on both sides of these moisture switches.

## Interpretation and verification

All 48 continental stations were returning sites on separate dates
in 1995–1997. Shared weather and donors limit the station bootstrap.
Grids may incorporate target reports. The deterministic one-, two-
and seven-day outages test retrospective reconstruction. Retire
these dates from confirmation. No production defaults changed.

The [timings](artifacts/timing.csv) give a median of 2.473 seconds
for guarded air and 2.542 seconds for all six humidity methods using
that air path at ten workers over three runs. The single-worker
times were 8.287 and 9.583 seconds. These measurements exclude
compilation, staging, acquisition and scoring.

Independent reviewer `humidity_review` verified 25 protocol hashes,
425,265 humidity routing checks, all four paired intervals, 305
summaries against 13,365 [station rows](artifacts/scores.csv), all
distance groups and the post-score diagnostic. I separately sorted
absolute changes and interpolated at rank 0.95 × (n − 1) to verify
450 pooled percentiles against the private pairs. All checks passed.

Root and research formatting and Clippy passed. The root suite had
256 passes and 10 ignored tests. Research passed 62 tests and the
generated trial passed release Clippy and 25 tests. The [fast replay](../../../research/ghcn-rs/README.md#six-hour-temperature-taper-validation)
restaged the inputs with cached weather, rebuilt the Rust tools
and reproduced the forecast hashes, answer digest and tables
byte for byte.
