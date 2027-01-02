# A5 · Forward validation of daily rainfall concentration

Base `770f6fce` on `feat/ghcn`. Freeze A3 Blend, A4 Both and Taper
and the A1 measured MX.5P benchmark before looking at later-year
outcomes. All 143 U.S. USCRN gauges in the I2 inventory are candidates.
Use 2023–2025 as a forward evaluation for this model family.
Report the subset outside A1–A4 separately. Local training history is
allowed at every gauge. Earlier I-series studies used overlapping
measurements for different tasks, so this is not a virgin archive.

Extend the calibration history before 2019 with NOAA five-minute data
to reduce the effect of short records on monthly maxima. Use up to
2006–2022 for both station fits. Preserve the training-only dispersion
curves calibrated by A4 methodology on development observations only.
No tuning using the validation years. Include the same complete-day
and warm-rain masks as A1. Skip January 1–2, 2023 to separate storms
from the training edge. Require common MX input availability. Compare
median α, I₃₀ errors, nine-quantile loss, upper tails and fixed-energy
bias at identical depths. Report station wins and exceptions, heavy
rain and a separate longer-record subset. Present stochastic peak draws
in contrasting climates in a standalone HTML report.

## Freeze before evaluation

Fixed local standard days from January 1, 2006 through December 30,
2025 inclusive. Shift UTC end labels back five minutes and apply each
station's fixed offset. The last local day of 2025 lacks a UTC tail.
Expect 7,304 dates and five leap dates per site, including gaps and
dates outside the reporting span. Retain missing values. A complete
day requires 288 valid rain bins. Report available calendar months
only when every date is complete. Use A1's >3 °C screen in wet clock
hours for the direct curves and test sample. Use all precipitation
phases for standard MX inputs. Fit through December 28, 2022, preserving
the A1 boundary and leaving December 29 through January 2 out of both samples.
Use the A4 recipe with A3's four out-of-year development fits for
dispersion, excluding all validation outcomes. Station medians use
all eligible pre-split gauges with A2 neighborhood pooling. Compare
all eligible days with at least one complete instance of each of the
three surrounding months and valid center-month transition and depth
statistics. Define the long-record subset by ten or more complete
instances of each of these three months. Report actual observed
counts and pin input identity before scoring. No model changes in
response to scores.

Illustrate matched draws at Monahans TX, Goodwell OK, Newton MS and
Quinault WA using station training histories, with no selection based
on validation performance. Use geographic descriptions rather than
inferring a formal climate class. Do not infer within-storm timing
from a sampled half-hour peak.

## Inventory before scoring

[Annual checks](artifacts/inventory.csv) passed on 1,044,472 dates,
715 leap dates, 263,183,167 valid bins and 908,562 complete days. The
887,458 training dates include 760,273 complete and 157,628 warm wet
days. All 172,044 overlapping development rows match A1 exactly.
There are 30,927 warm wet targets at 141 gauges before MX matching.
The [input hashes](artifacts/inputs.sha256) include the ordered daily
fixture, station metadata, annual file map and reused A3 predictions.

## Data extension and replay

Run `bash research/ghcn-rs/intensity/a5/replay.sh` at repository
root after [I2 preflight](../20261229-hourly-peaks-i2/package.md),
[A1](../20261230-station-alpha-a1/package.md) and
[A3](../20261230-station-alpha-a3/package.md). The first pull
transfers 25.36 GB from [NOAA NCEI](https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/).
It keeps about 3.1 GiB compressed under ignored `raw/noaa`.
The run uses Rust 1.95, DuckDB 2.0.1 and Node 26.0.0 for HTML assembly.
The [offline report](report.html) embeds all data needed to read it.
The source links in its footer work inside the checkout.

| Source period | Fields available and used | Coverage |
|---|---|---|
| NOAA 2006–2018 five-minute text | WBAN, UTC and standard-time end labels, coordinates, air temperature, precipitation | Of 2,218 annual files, 1,824 have filename suffixes shared with the I2 U.S. acquisition. WBAN identifies 1,621 files at 139 cohort gauges. The other 203 files cover 17 other gauges. |
| I2 NOAA 2019–2025 native Parquet | Same source fields, with identity, position and fixed offset in metadata. Five-minute rain and hourly minimum of twelve air readings in arrays. | All 143 USCRN files match I2 hashes. Exclude other networks. |

The early reader checks decompressed length, date boundaries, identity,
coordinates and offset. No observations failed position or offset checks.
Both periods exclude negative rain and mark temperature unknown for
incomplete hours or readings outside −90 to 60 °C. No ancillary wind,
radiation, soil or humidity fields enter the analysis. A missing year or
day never supplies zeros. The January 2019 seam uses contiguous UTC bins.
A1 and I2 provenance and the hashes above pin the local inputs.

The Rust [fixture and MX code](../../../research/ghcn-rs/intensity/a1/src/gauge.rs)
uses only pre-cutoff days for the monthly fit. The separate
[distribution fit](../../../research/ghcn-rs/src/bin/ghcn-alpha-a2/dispersion.rs)
receives a training table and a request table containing station, date
and daily depth. A3 out-of-year development errors provide 7,560
dispersion examples. [Scoring](../../../research/ghcn-rs/intensity/a5/score.sql)
joins held-out peaks only after forecast generation. Analysis uses
the predicted median and nine quantiles for rate errors and the
distribution mean for energy. The point and distribution comparisons
weight each matched day equally. The station summary also weights
gauges equally. Examples show the nearest eligible day to 25 mm per
illustrative gauge, with ties resolved by earliest date. The simulation
uses shared random ranks and separately fitted distributions.

## Results

There are 30,504 matched days at 138 gauges. Two sites lacked eligible
days. Three sites with 314 eligible days lacked any complete training
days. Bethel and Cordova lost another 109 dates to monthly eligibility.
The [scores](artifacts/metrics.csv) and [paired counts](artifacts/wins.csv)
cover the matched sample. The [station table](artifacts/stations.csv) includes all 143 candidates.

| Sample | Matched days | MX.5P MAE | A4 Both MAE | Sites favoring A4 |
|---|---:|---:|---:|---:|
| All | 30,504 | 3.403 | 2.419 | 137/138 |
| At least ten complete instances per month | 25,185 | 3.592 | 2.600 | 123/124 |
| Outside A1–A4 development | 4,707 | 3.164 | 2.352 | 21/22 |
| ≥50 mm | 670 | 24.184 | 13.790 | 77/88 |
| >100 mm | 86 | 31.519 | 18.136 | 36/40 |

MAE is mean absolute error of the median I₃₀ in mm/h. Yuma 27 ENE
was the only gauge favoring MX on the full sample. A4 improved
nine-quantile loss at all matched sites. A [follow-up check](artifacts/sensitivity.csv)
excluding 1,363 cases with monthly shape input `wi` above one
retained a 0.999 mm/h advantage. This check did not change the fit
or eligibility.

**Keep the depth-dependent median.** Both improved over MX overall
and for deep rain, including in the long-record subset. The particular
spread model matters less. Taper narrowly beat Both on all days and
at ≥25 mm, while Both beat Taper at ≥50 mm and above 100 mm. MX
still had lower P99 loss for heavy rain. At >100 mm the pooled +0.6%
energy-weighted bias for Both masks annual biases from −23.2% to
+34.6%. Next test hourly-only transfer and realized generated storms
before changing production. The report and research tools make no
change to grades, databases or generator output.

## Verification

Workspace formatting, strict Clippy and tests passed. The research
builds passed formatting, strict Clippy and 18 release tests. Rerunning
A4 with the generalized quantile routine produced byte-identical Parquet.
Replaying A5 from the compressed archive reproduced the inventory,
metrics, station summaries, sensitivity and HTML byte for byte. The
display checks all 128 station-month-depth pairs for both models
and recomputes the daily depth and rolling maximum of all four example
days. Offline Chromium checks at 1,280, 375 and 320 px covered the
plots, month, depth, gauge, resampling, sorting, search and source links.
There was no prior A5 page.

Independent reviewer `expanded_review` checked tree `a7b18322`
against `770f6fce`. All 80 model panels, 20 paired summaries,
143 station rows and 20 inventory rows matched. The reviewer
reconstructed 365,508 I2 dates independently with exact bin counts,
depths, phases and peaks and energy differences below 3 × 10⁻¹⁴.
The early archive review covered reader logic, date continuity and
derived values. A separate saturation optimizer agreed within
0.00059 mm/h on 123 predictions including all 87 direct days above
100 mm before MX matching. The reviewer identified an imprecise
description of the embargo. The text now gives all five excluded
days. The split in code was correct.

The same reviewer checked the report at `b1f810ed` against
`a7b18322`. The four observed examples matched all 1,152 bins.
An independent fit reproduced 65,536 A4 visualization ranks within
0.00035 mm/h. The MX ranks passed the ceiling, scaling and matched
quantile checks. All embedded tables and the sensitivity check agreed.
Section 05 now states that A4 wins on average across quantiles and
that MX wins at P99 on heavy days. No open findings.

**EXECUTED-COMPLETE** for A5 on `feat/ghcn`.
