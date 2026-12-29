# I0 and held-out Fullhart factors

Research on feat/ghcn from 018d405. Keep this step upstream of CLIGEN.
No new generator profile, station format, generation changes or publication.

## Protocol before fitting

1. Join the entire 1980–2025 US manifest (5,543 IDs) by ID to NOAA
   coordinates. For I0 use the containing cell of the Beck 2018 present
   1980–2016 five-arcminute grid and equation 5, Table 2 (60 minutes)
   of Fullhart, Nearing & Weltz (2021). Retain Table 1 gauge counts.
   Longitude and latitude edges belong to the east and south cells,
   respectively. No nearest land reassignment. Report missing grid
   support separately from classes lacking published coefficients.
   The pooled 1.796 is a comparator only. Never substitute it for labels.
2. Restrict rain inputs to the existing national masked development
   precipitation view. No test series or answers. Preflight expects 202
   sites, 38,820,389 hours inside station spans, 35,765,427 visible.
   Hour 0 is 1980-01-01 00 UTC. Use the previously screened hour-start
   accumulations, including accepted airport running totals. Map to fixed
   local time by January 2025 offset at each site throughout 1996–2025.
   No DST, extending endpoints, gap filling or dry substitution.
3. For each station/calendar month average the within-month fixed-clock
   hourly maxima in mm/h across completely visible local month instances.
   Include fully observed dry months. No complete-year filter. Multiply
   the resulting rate by the published coefficient and divide by 25.4 for
   inches/hour. Record support even at one year. Report 24-of-30 coverage
   separately, following the earlier station study. These masked estimates
   are diagnostic only. Never assign an observed 30-minute peak.
4. Fit one predictor using only the station's own rainfall concentration.
   For complete local days with at least 5 mm, calculate peak 1-hour
   depth divided by maximum consecutive 3-, 6- and 24-hour depth within
   that day. Use the three station means, requiring at least 100 such
   days. No location, map, class ID or labels as predictors. Use ridge
   regression, training-only population standardization, unpenalized
   intercept, penalty 0.1 on slopes for mean squared loss. No tuning.
5. Primary test withholds all stations of one class in turn. Equal class
   weight in training and scoring. Secondary test withholds one 5° square
   in turn (floor of latitude and longitude divided by five), equal station
   weight, allowing the class elsewhere. Compare absolute error against
   the training-only mean and published 1.796. The latter can include
   information from held-out classes. Report bias, MAE and RMSE of factors.
   Reassess on both tests. No extrapolation into unsupported classes.
   These are surrogate labels repeated by design. Even a perfect result
   cannot validate actual intensity, site-specific variation, or transfer
   outside the US.

## Sources

[Fullhart et al., 2021](https://www.tucson.ars.ag.gov/unit/publications/PDFfiles/2549.pdf)
provides the published coefficients and station counts. The 60-minute
column applies to monthly statistics, never to individual storms.
[Beck et al., 2018](https://doi.org/10.1038/sdata.2018.214), *Present and
future Köppen-Geiger climate classification maps at 1-km resolution*,
[Figshare V1 release](https://doi.org/10.6084/m9.figshare.6396959.v2),
supplies the coarser present-day classification and its legend. Use only
the data files. No external meteorological source code used.
See the [national archive](../20261226-ghcn/package.md#national-processing)
for GHCNh source provenance and screening.

## Replay and outputs

From the repository root with the national fixture in place, run
`bash research/ghcn-rs/intensity/replay.sh`. Pass a dedicated scratch
directory as the optional argument to use a fresh cache. The script
writes and replaces generated files in that directory. For the recorded
replay we used DuckDB 2.0.1, GDAL 3.13.0, Rust 1.95 and Node 26 with
geo-tz 8.1.11. The Rust binary uses Polars and Rayon. Set
`RAYON_NUM_THREADS=1` for the single-worker check.

The default destination is `docs/work-packages/20261229-hourly-peaks/raw/`.
The map, development inputs and station outputs stay local. The four
outputs have JSON sidecars and [pinned digests](artifacts/outputs.sha256).
[Input hashes](artifacts/inputs.sha256) pin the uncompressed map, extracted
coordinates, masked series and fixed offsets. `stage.sh` verifies the
source archive and NOAA metadata before extraction.

| Parquet output | Contents |
|---|---|
| `factors.parquet` | US station ID, coordinates, map class, gauge count and I0 coefficient |
| `i0.parquet` | Development station, month, clock offset, support, hourly maximum climatology, adjusted intensity in mm/h and in/h |
| `features.parquet` | Complete and qualifying day counts and three concentration means |
| `holdouts.parquet` | One row per eligible station and split with training support, target and three estimates |

[Results and review](results.md)
