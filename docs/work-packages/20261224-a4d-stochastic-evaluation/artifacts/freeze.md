# A4d-STOCH freeze, 2026-12-24 UTC

## Design before outcome access

The operator retained A4c unchanged and set additive tolerances.
At each site, horizon and RNG family compare the median across
replicates of candidate minus paired baseline monthly station MAE.
Use the unweighted mean of 12 absolute monthly climatology errors.
Require ≤ +0.5 °C separately for Tmin, Tmax and TD and ≤ +0.5
MJ/m²/day for solar. Report every replicate and paired differences.
Keep Tmin scored. Defer attribution and station revision to a separate
broader study. No post-hoc adjustment or pooling to rescue failures.

Use all three pilot stations, original and K10, continuous years
1–30 and 1–100, three burns per family (1234, 48000, 95000).
These are reproducible scenarios, not guaranteed independent draws.
No confidence interval based on independent samples. Case index is
100 plus the zero-based ordinal in pilot, horizon, family, burn
order with burn fastest. Use the existing A4c seed plus case index.
Only bind immutable parent reader, site companion and solar table
externally. Preserve the exact sampler, settings, cap and outputs.
Before extending the matrix replay the A4c primary control. Check
dates, rain, storm and wind bits and process, replay both builds and
report all original QC warnings. No RNG feedback.

## Independent assessment and other roles

Keep the following benchmarks distinct. No targets are used to choose
donors, scale features, change seeds or tune the model. Do not open
reserved USCRN or A9/A10 confirmation weather. Screened historical
exposure manifests and A5a corpus metadata. Keep raw records private.

- A4b-X1 PRISM fit and development masks at 6357c9f. The seven-field
  daily 12 UTC end label maps directly to the proleptic Gregorian
  date. [1981,2011) contains 10,957 dates with 10,953 / 10,947 /
  10,957 eligible days in pilot order. [2011,2021) has 3,653 complete
  days per site. Retain native supplied VPD. gridMET on the same
  later years is a separate, previously exposed RH comparison at its
  own nominal 07 UTC boundary. Use the A4b masks and exact hashes.
- New cross-product assessment using [NASA POWER hourly](https://power.larc.nasa.gov/docs/services/api/temporal/hourly/)
  at the three pilot coordinates, [2021,2026), local solar labels.
  Each site expects 43,824 consecutive hours, 1,826 days and 1,825
  pairs including 2024-02-29. Require all 24 native values for
  temperature, dew point, RH, precipitation and horizontal shortwave.
  Aggregate Tmin, Tmax, mean TD, solar integral, rain total and extrema
  of coincident hourly deficit E(T)(1−RH/100). Retain native RH pairs.
  No PRISM date alignment. This is a fresh independent product check,
  with gridded meteorology and solar estimates. It cannot establish
  independent ground-truth humidity or radiation at a station.
- [NOAA GHCN-D](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt)
  at matching COOP identifiers USC00106388 and USC00046006 for
  [2021,2026), USC00422852 for [2011,2016) because its inventory
  ends in 2016. Each expects 1,826 daily labels including one leap
  day. Use reported dates without shifts. Screen PRCP, TMIN and TMAX
  for fill, quality flags and reversal. Include traces as reported
  zero and record counts. Gaps are masked. No interpolation.
  Score direct station thermal and precipitation evidence. A5a already
  used the New Meadows station and Fish Springs overlaps exposed PRISM
  years. No independent confirmation claim for these comparisons.
  Inventory SHA-256 6d5df5bb5c4f204591afa00e528df531f914fc48dff797c5540259c62801143c.

Check both edges, leap-day and split fixtures. Keep all jointly
eligible daily records, require all days for a complete period, and
count lag only between consecutive eligible dates of the same role.
Reject duplicate and unordered dates, mixed identity, unknown units,
unapproved time definitions and nonfinite or invalid supplied data.
Archive any exclusions. No synthetic date is paired with a real day.

## Decision

Require exact preservation, station tolerances, and no nonpositive
implied vapor pressure at either daily endpoint for physical use.
Require independent station coverage of all four weather domains
before production. Without it retain a hold even if proxies improve.
For each site, horizon and family report monthly mean and standard
deviation errors, lag-one, wet/dry contrasts, wet depth association
and joint endpoint dependence using the A4c definitions. Require
reduced median absolute error of monthly lag correlations and
wet-day associations for a majority of the seven fields, with no
increase in monthly mean errors relative to the fresh cross-product
reference. Require all 12 months of common support for a pass.
A4a deficits are implied by scalar pressure, A4c uses VPD directly.
For RH use coincident endpoint proxies from VPD with Tmin and Tmax.
Never clip invalid proxies to gain a pass. Distinguish comparisons
against observed points, gridded products and the station target.

Report wet transitions, rain distributions, storms, wet-depth support
and outside-day weather, saturation, hot-dry (Tmax ≥30 °C and dry),
warm-wet (Tmin ≥10 °C and wet) and cold-wet (Tmin ≤0 °C and wet)
frequencies. Wet means strictly positive. Report ≥1 mm separately.
Treat extreme extrapolation, pressure and station discrepancies as
limitations. No snow, hydrology or hourly skill claim. A failed
scientific gate ends in HOLD with evidence retained.
