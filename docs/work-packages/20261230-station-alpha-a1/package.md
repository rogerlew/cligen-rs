# A1 · Daily rainfall concentration

Base `755d53fc` on `feat/ghcn`. [A0](../20261230-station-alpha/package.md)
proposed the [direct input](../../specifications/SPEC-STATION-ALPHA.md).
This is a development comparison, with no change to generation or station data.

## Protocol before fitting

Use the 118 NOAA USCRN stations in the I2 development manifest. Check
their [normalized input digests](../20261229-hourly-peaks-i2/artifacts/native.sha256)
and use only the UTC prefix [2019-01-01, 2022-12-30), preserving the
48-hour I2 embargo. Slice before deriving any weather values. Each
UTC end stamp supplies the previous five minutes. Use fixed station
offsets, with 1,458 local days per site through December 28, 2022,
including February 29, 2020. Require all 288 depths, including zeros.
Retain gap masks. Count a month or year as complete only with all
calendar dates and all depths. Accept a warm wet day if every five-minute
air temperature in each wet clock hour exceeds 3 °C. This is a liquid
proxy. Include every wet burst on the same day. Recompute the maximum
of six successive bins without borrowing across midnight. Pin calendar
and observed counts before evaluating any models.

Hold out each local year across all sites in turn. Omit Jan 1–2 and
Dec 30–31 from scoring to reduce storm overlap with training. No score
from other years enters training. Compare on identical warm, complete
wet days with the required station-month inputs. Report attrition and
direct coverage. No external or I2 held-out evaluations.

* MX derives wet means and transitions on complete observed training
  days, with no transitions across gaps or folds. Use measured rolling
  half-hour maxima in complete calendar months including dry months.
  Apply the existing monthly conversion and sample the CLIGEN intensity
  distribution at matched daily depths. This isolates the transformation
  from hourly conversion. No Fullhart adjustment.
* Season uses all warm wet days within a three-month circular window.
* Depth uses those months with local-day depth bands split at 0.5, 1,
  2, 5, 10, 25 and 50 mm. This deliberately simple benchmark measures
  the gain from conditioning. A continuous curve is a later decision.
* Local adds station observations from the same months and depth band
  to a network prior worth 20 days, using the network outside the site.
  Use the whole-network seasonal depth distribution if the site is empty.
  No parameter tuning against evaluation results.

Use conditional median absolute error in α and I₃₀, quantile loss,
endpoint frequency and energy-weighted intensity. Keep the observed
five-minute energy fixed when comparing expected I₃₀. This diagnostic
isolates intensity error in a daily EI₃₀ analogue. It does not simulate
storm energy or annual soil loss. Report heavy days separately. Check
stability by refitting without the training year containing each site's
largest daily half-hour amount, removing that year across the network.
Compare only days still supported. Quantify site-level variation and
test reproducibility. No candidate advances directly to production.

## Implementation and replay

Run `bash research/ghcn-rs/intensity/a1/replay.sh` from the repository root
with the [I2 source cache](../20261229-hourly-peaks-i2/package.md) under
`raw/preflight/us`, stable Rust and native DuckDB (tested on v2.0.1).
The [driver](../../../research/ghcn-rs/intensity/a1/replay.sh) checks the
118-site allowlist from the I2 development inventory and the 118 source
hashes before processing. Native lists span seven years in one Parquet row.
The reader decodes that storage and exposes only its first 35,016 hours
to the daily calculation. No reserved observations enter the fixture,
training or scoring. Preflight checks the [fixture hashes](artifacts/fixture.sha256),
date keys, leap day, missingness and [per-year counts](artifacts/inventory.csv)
before fitting. The development artifact `raw/days.parquet` contains
one row per station and local date. Depth and peak use hundredths of mm,
with nulls for incomplete days. Phase codes are −1 incomplete, 0 dry,
1 warm wet, 2 unknown temperature, 3 cold risk. The deterministic model
run rebuilds from the same pinned inputs and writes `raw/predictions.parquet`.
Only aggregate results enter Git.

[Model code](../../../research/ghcn-rs/intensity/a1/src/models.rs)
uses the main crate's `r5monb` and `dstg`. Monthly maximum half-hour
**depths** in inches enter after the equivalent of the station rate-to-depth
conversion. Require one complete training instance for each of the three
months, positive wet-day support, both transition denominators in the
center month and finite `wi > 0.02083`. Use all phases for these standard
rain inputs. The direct fits condition on warm days. For each fitted
station-month reset k7 to its default, consume the warm-up, and reuse
4,096 accepted or retry-limited draws across the matched depths. Apply
the `alphb` transform with no melt. The equivalence test checks 4,096
draws bit for bit against `alphb` at five depths. This isolates the
marginal distribution, without reproducing a continuous run's RNG state
or enforcing downstream duration and intensity caps.

Use the left inverse of each empirical CDF. Local gives each of n other-site
days weight 20 and each same-site day weight n, equivalent to 20 prior
days. If either group is empty use the available group alone. In the
omission test ties for the highest training peak go to the latest date.
[Scoring](../../../research/ghcn-rs/intensity/a1/score.sql) uses pinball
loss for quantiles and measured five-minute Brown–Foster energy,
`Σ 0.29 × [1 − 0.72 exp(−0.05 × 12d)] × d` MJ/ha for five-minute
depths d in mm ([USBR manual](https://www.usbr.gov/tsc/techreferences/mands/mands-pdfs/Erosion%20and%20Sedimentation%20Manual.pdf#page=38)).
Multiply by I₃₀ to get MJ mm/(ha h) and compare aggregate modeled
to measured sums on all eligible wet days. No storm erosivity threshold
or event segmentation is implied. The exceedance, within-site and
`wi ≤ 1` checks are post-fit diagnostics.

## Verification and disposition

**Ran** the [comparison](results.md) and replayed it. All aggregate
artifacts and both local Parquet files reproduced byte for byte.
The release evaluation took 5.26 s wall time with Rayon and cached
observations, excluding build, preflight and scoring. Workspace formatting,
strict Clippy and tests passed (256 passed, ten ignored). The isolated
research crate passed formatting, strict Clippy and five release tests.
The raw files are ignored. No changes to production code, station grades,
climate databases or faithful RNG state.

Independent numerical reviewer `expanded_review` passed tree
`1568fbb7` against `755d53fc`. All 37,467 refitted empirical cells
matched on quantiles and probability at one. Maximum expectation
difference was 4.3 × 10⁻¹⁵. MX support matched across 265,966 forecast
rows, with maximum relative `wi` difference 2.82 × 10⁻⁷ against a
double-precision calculation. Calendar, masks, bands, omissions and
all score tables matched. The reviewer checked the extraction code
and fixture consistency. The independent refit started at the daily
fixture. The sampler warnings and heavy-day tail limitation are
reported in the results. No outstanding review findings.

**EXECUTED-COMPLETE** for A1. A2 should test continuous depth
conditioning and upper-tail pooling before a station or generator change.
