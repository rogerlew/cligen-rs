# Combined hourly RH and dew point

**Keep the T14/T13 temperature estimate fixed for the next humidity test.**
H8 won the planned comparison, but it increased error in air temperature
and both daily extremes. H9, an exploratory variant that leaves the air
estimate fixed during the moisture fit, had the smallest RH error and
matched every H6 temperature score. H8 retained a small advantage in
dew point. Neither changes the production model or storm reconstruction.

## Where the evidence applies

The [plan](package.md) uses the original 2019–2021 development masks.
Of 50 station windows, 47 had temperature and RH support across the
26,304 hours. Of those, 18 had a dew-point channel. At the other 29
sites the routine tracks dew point internally and flags it as latent.
It never counts those estimates as observations or extends station
records. The [support](artifacts/support.csv), [visible counts](artifacts/visible.csv)
and [hidden cases](artifacts/cases.csv) distinguish channel lifetime
from actual observations. There were 341 neighbor links among 319
distinct target and donor locations. Only masked station data entered
the donor field.

The main experiment D hid the station reports together. It scored
53,578 RH, 53,597 air temperature and 21,418 dew-point hours. The last
group also provided the vapor pressure deficit (VPD) references. The
daily comparisons required complete reference days in local standard
time with at least one hidden value of the variable. This gave 3,839
RH days, 1,549 dew-point days and 3,851 temperature days.

These are retrospective development scores. PRISM and ERA5 may have
incorporated station observations. Reported RH and dew point can also
share a measurement or calculation. Agreement on both fields therefore
does not provide two independent tests. The retired temperature validation
windows and national confirmation split were excluded.

## Error when temperature is missing

Each station contributes equally to mean absolute error (MAE) for each
variable it reports. RH uses percentage points, temperatures use °C and
VPD uses kPa. Daily Td is the daily mean of hourly dew points.

| Method | RH | Td | Daily Td | VPD | Air | Tmin | Tmax |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| H0 month and hour | 11.941 | 2.936 | 1.330 | 0.213 | 1.183 | 0.572 | 0.367 |
| H1 linear interpolation | 13.381 | 3.295 | 1.708 | 0.229 | 1.183 | 0.572 | 0.367 |
| H2 corrected ERA5 | 7.238 | 1.432 | 0.530 | 0.140 | 1.183 | 0.572 | 0.367 |
| H3 spatial Td | 6.915 | 1.270 | 0.452 | 0.134 | 1.183 | 0.572 | 0.367 |
| H4 spatial vapor pressure | 7.062 | 1.274 | 0.455 | 0.133 | 1.183 | 0.572 | 0.367 |
| H5 spatial dew-point depression | 7.178 | 1.417 | 0.536 | 0.140 | 1.183 | 0.572 | 0.367 |
| H6 chained imputation | 6.588 | 1.224 | 0.422 | 0.131 | 1.183 | 0.572 | 0.367 |
| H7 joint fit | 6.523 | 1.189 | 0.423 | 0.135 | 1.193 | 0.617 | 0.408 |
| H8 joint fit with PRISM | 6.151 | **1.085** | **0.334** | 0.129 | 1.193 | 0.617 | 0.408 |
| H9 fixed air with PRISM | **6.106** | 1.091 | 0.342 | **0.126** | 1.183 | 0.572 | 0.367 |

H8 and H9 each improved RH over H6 at 39 of 47 stations. The aggregate
advantage of H9 came from the 38 PRISM sites. The [full summaries](artifacts/summary.csv)
show why the nine Alaska and Hawaii stations merit a separate test.

| D cohort | RH sites | Td sites | H6 RH | H7 RH | H8 RH | H9 RH | H6 Td | H8 Td | H9 Td |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| PRISM | 38 | 15 | 6.600 | 6.533 | 6.073 | 5.976 | 1.257 | 1.082 | 1.089 |
| Alaska and Hawaii | 9 | 3 | 6.538 | 6.482 | 6.482 | 6.656 | 1.058 | 1.102 | 1.104 |

H8 equals H7 outside coverage. There H6 beat H9 on both RH and Td.
Only three sites support that Td comparison. Carry H6 as the control
when testing H9 on fresh stations. Freeze the comparison before scoring
and keep coverage strata separate. A regional switching rule has not
been validated.

## What happens in a gap

These diagnostics pool hours, so stations with more hidden hours have
more influence. The labels give the original mask width in hours.

| Width | RH hours | H6 RH MAE | H8 RH MAE | H9 RH MAE |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 839 | 5.332 | 2.919 | 2.910 |
| 6 | 2,649 | 6.110 | 4.627 | 4.713 |
| 24 | 7,701 | 6.107 | 5.622 | 5.621 |
| 168 | 18,475 | 6.559 | 6.388 | 6.304 |
| 720 | 23,914 | 7.129 | 6.595 | 6.540 |

H9 still underestimated RH during the 3,461 wet hours by 2.52 points
on average, with MAE 6.92. Below freezing its MAE was 7.49 across 11,591
hours. Disagreement on RH ≥ 99% was 3.16% for H9, 2.83% for H8 and
3.12% for H6. H4 hit a numerical floor of 0.00001 kPa, producing 267
dew points below −90 °C across all D output rows including natural gaps.
Exclude H4 from further consideration in this form.

With observed temperature supplied in C, H8 and H9 both scored 4.990
points versus 5.309 for H6. The station summaries use the 53,576 RH
hours with a paired temperature. Two other RH hours used reconstructed
temperature and appear only in the broader RH counts. Given both
companion reports, conversion alone recovered RH within 0.284 points
MAE (A) and Td within 0.075 °C MAE (B) across 21,418 triples.
These controls measure agreement between reports. The predictor never
sees those hidden moisture values.

## Sources, timing and verification

Use NOAA GHCNh and the [original development fixture](../20261228-ghcnh-imputation/package.md),
Copernicus ERA5 via [Open-Meteo](https://open-meteo.com/en/docs/historical-weather-api)
and daily tdmean from [PRISM Climate Group, Oregon State University](https://prism.oregonstate.edu/).
PRISM AN91d supplied 41,686 station-days at 800 m without interpolation.
The daily correction uses complete noon UTC intervals and applies half
the bias-adjusted mean discrepancy to each missing hour. The saturation
curve follows Bolton (1980), *The Computation of Equivalent Potential
Temperature*, equation 10, with liquid water at all temperatures.
[Epistat 0.1.0](../20261228-ghcnh-imputation/artifacts/source-register.md)
provides H6. No external comparator was used.

On Apple M4 the median of three ten-worker runs for all ten methods
together was 1.865 s for D and 1.848 s for C. One worker took 6.316 s
and 6.285 s respectively. [Timings](artifacts/timing.csv) include input
checks, prediction and output, excluding acquisition, setup, prior air
forecasts and scoring. The [replay](../../../research/ghcn-rs/README.md#joint-humidity-and-dew-point)
rebuilt the inputs from the original weather extracts and reproduced
the frozen forecasts, [scores](artifacts/scores.csv) and summaries byte
for byte. Repeated runs and worker counts agreed. Removing H9 also
reproduced the original score digest in [initial.sha256](artifacts/initial.sha256).

Independent reviewer `humidity_review` checked the changes against
`155b498` on `feat/ghcn`, scores `b07bb20a` and summary `3a3c925b`.
Review led to explicit span checks on all 159 supported target channels,
unique contiguous ERA5 temperature axes and separate paired RH results
for C. The reviewer verified the corrections, all 252 pooled metrics,
all 60 summaries, the original score rows and H9 temperature parity.
No unresolved blockers. Root formatting, Clippy and tests passed
(256 passed, 10 ignored). Research formatting, release Clippy and
release library and binary tests passed (62 tests).
