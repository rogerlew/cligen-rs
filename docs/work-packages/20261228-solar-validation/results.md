# Independent solar validation

**Retain S2 for filling gaps in a measured solar record.** It improved
daylight accuracy over both raw ERA5 and the station history correction
alone. The improvement over raw ERA5 was smaller than in development.
Short gaps benefit most from the adjacent observations. For long gaps,
most of the gain comes from the seasonal correction.

## Results

Ran the [frozen validation](package.md) on 71 previously unused solar
stations in 2015–2017. These stations supplied 70,715 accepted hidden
hours, including 35,926 daylight hours. There were 2,080 entirely
hidden, complete local standard days at 67 stations. The primary
comparison weights stations equally. Percentile intervals resample
whole station triplets 10,000 times.

| Station mean MAE | Sites | ERA5 (S0) | History (S1) | History and edges (S2) | S2 minus S0, 95% interval |
|---|---:|---:|---:|---:|---:|
| Daylight, W/m² | 71 | 72.59 | 68.13 | 66.67 | −5.92 [−8.26, −3.76] |
| Daily energy, MJ/m² | 67 | 2.164 | 1.915 | 1.915 | −0.249 [−0.381, −0.110] |

- Daylight MAE fell 8.2% relative to ERA5. S2 beat ERA5 at 58 of
  71 stations and S1 at 68. The S2 minus S1 difference was −1.46
  W/m² [−1.92, −1.11]. Both daylight comparisons pass the planned
  criterion.
- Daily MAE fell 11.5% relative to ERA5, with improvements at 47 of
  67 sites. S1 and S2 differ by less than 0.00002 MJ/m² in station
  mean daily MAE. Adjacent observations add no practical benefit
  to the fully hidden daily totals.
- The seven stations with national test masks separately supported
  the daylight gain over ERA5 at −3.78 W/m² [−5.75, −1.50]. The
  64 with development masks showed −6.16 [−8.73, −3.75]. All were
  new solar targets. Only six test-mask sites supplied complete days.
  Their daily result was inconclusive at +0.012 MJ/m² [−0.211, +0.263].
  These intervals do not capture dependence between nearby stations.

[Paired station results](artifacts/paired.csv) · [Individual sites](artifacts/sites.csv)

### Pooled diagnostics

Weighting each daylight hour equally gives a different estimate of
the gain. MAE fell from 73.88 to 69.41 W/m² (6.1%, compared with
21.1% in development). Daylight bias fell from +26.93 to −1.33 W/m²
and RMSE from 115.95 to 108.57 W/m². The ERA5 baseline had less
bias here than in development. Sites and years changed together.
These data cannot identify the cause of the difference.

| Gap length | Daylight hours | S0 MAE | S1 MAE | S2 MAE (W/m²) |
|---|---:|---:|---:|---:|
| 1 hour | 603 | 75.28 | 69.32 | 45.36 |
| 6 hours | 1,841 | 70.26 | 63.94 | 58.48 |
| 24 hours | 5,874 | 69.29 | 64.38 | 62.92 |
| 7 days | 12,604 | 75.01 | 71.42 | 71.31 |
| 30 days | 15,004 | 75.11 | 72.70 | 72.66 |

S2 all-hour MAE was 35.34 W/m². The 31,667 zero-envelope hours
averaged 0.010 W/m² observed and zero predicted. S2 trailed S1 on
the 3,122 dim hours (1.58 versus 1.42 W/m² MAE). The ERA5 envelope
is a proxy for daylight. We made no physical shading assumptions.

[Full metrics by mask role and gap](artifacts/summary.csv)

## Reproduction

The [preflight](artifacts/preflight.csv) screened 94 candidates.
Fifteen had no accepted radiation, seven others lacked visible
endpoints, and Selawik started late. We excluded all 23 before
prediction. The source network reports global horizontal radiation.
Both the [NOAA hourly02 archive](https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/README.txt)
and Open-Meteo Copernicus ERA5 use interval-end labels. The normalized
axis uses interval start. We reused block locations from the national
masks, without reading national answers. Real sensor failures may follow
different patterns. The reconstruction can use later observations.
No result transfers directly to stations with no radiation history.

The Rust [timing log](artifacts/timing.txt) records one warm-up, five
ten-worker trials and a single-worker run on the M4. Median prediction
time for all three arms together was 0.130 s on ten workers and the
single run took 0.427 s on one worker. This includes input verification,
calculation and Parquet output. It excludes startup, staging and scoring.
All runs matched the [forecast hashes](artifacts/forecasts.sha256).

Ran [source restaging and replay](../../../research/ghcn-rs/README.md#independent-s2-solar-validation),
including the 2016 leap day, support and preservation checks. The
original six-arm development replay still matched its forecast and
score files. Both workspaces passed formatting, all-target Clippy
with warnings denied and tests.

## Independent review

Reviewer review_solar_validation checked the diff against 150307f,
including the frozen S0–S2 arithmetic, cohort exclusions, WBANs,
source clocks and flags, all 70,727 mask locations and widths, and
the hashes from all seven runs. Independent aggregation reproduced
the pooled metrics and six station comparisons. An initial scratch
audit used standard-library Python with DuckDB. The reviewer repeated
the two primary daylight contrasts and 10,000-draw intervals entirely
in native DuckDB, matching both to five decimal places. No review
scripts or data persisted. The package uses Rust and native DuckDB
for modeling and scoring. No blocking findings.
