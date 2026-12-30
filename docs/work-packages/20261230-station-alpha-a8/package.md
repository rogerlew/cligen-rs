# A8 · Realized storm profiles

**EXECUTED-COMPLETE** · [Offline report](report.html) · [Frozen design](protocol.md) · [Replay](../../../research/ghcn-rs/intensity/a8/replay.sh)

Base `e1b0918f` on `feat/ghcn`. Research only. The production
generator, station readers, climate archives and grades remain unchanged.
The [A7](../20261230-station-alpha-a7/package.md) curves predict a
daily fraction. This study tests what survives conversion to an
equivalent storm. CLIGEN specifies duration, time to peak and a peak
ratio. We chose one explicit [two-sided exponential](../../../research/ghcn-rs/intensity/a1/src/bin/a8/shape.rs)
to evaluate those quantities. Other profile shapes can deliver different
rates and energy. No WEPP simulation ran.

## Decision

The station-alpha study closed at A8 on 2026-12-30. Bounds is the
preferred research method for estimating daily half-hour concentration
from hourly histories, with regional estimates where local support
is absent. On matched days it improved realized peak and energy
estimates relative to both MX.5P controls.

A single pulse cannot represent dry gaps between bursts. We accept
that limitation for this study and have closed the work without a
runoff or erosion experiment. The [direct station input](../../specifications/SPEC-STATION-ALPHA.md)
remains a proposal. Production continues to use MX.5P.

## Measured dates

The [matched table](artifacts/matched.csv) scores the realized profiles
on A7’s common measured and Fullhart-adjusted monthly masks. Every
eligible day received 64 profiles per method. Repeated sampling
measures variation given a station, month and depth. It does not predict
the exact within-day sequence. The national panel combines the first
two rows. Alabama is a separate network.

| Panel | Gauges | Days | Measured MX.5P | Adjusted MX.5P | Bounds |
|---|---:|---:|---:|---:|---:|
| Primary | 22 | 4,707 | 3.265 | 3.340 | 2.396 |
| Replication | 116 | 25,797 | 3.572 | 3.653 | 2.470 |
| National | 138 | 30,504 | 3.525 | 3.604 | 2.459 |
| Alabama | 16 | 4,938 | 5.564 | 5.671 | 4.012 |

Entries are mean absolute errors of median realized I₃₀ in mm/h. Use
[comparisons](artifacts/comparisons.csv) for 2,000 paired station
resamples and equal-gauge estimates. Bounds saved 0.869 [0.598, 1.129]
mm/h against measured MX in the primary panel, improving 20 gauges.
Nationally it saved 1.066 [0.967, 1.173] mm/h and improved 135 gauges.
The mean absolute daily EI₃₀ error fell from 27.47 to 16.98 MJ mm
ha⁻¹ h⁻¹, improving 123 gauges. Spatial correlation limits inference.

- **Energy.** Sum Brown–Foster energy across five-minute bins for
  each realization and multiply by its own rolling I₃₀. Average those
  products before comparing sums. National energy bias was −5.37% for
  Bounds, +9.23% for measured MX. EI₃₀ bias was −1.76% and +57.43%.
  The primary and Alabama Bounds EI₃₀ biases were −7.17% and −8.23%.
  Omitting each test year in turn moved national bias between −5.29%
  and +0.32%. The A7 test held observed energy fixed. This one exposes
  differences in generated energy and its covariance with I₃₀.
- **Tails.** On 670 matched days ≥50 mm, Bounds reduced peak error
  from 24.48 to 14.10 mm/h. Only 86 national dates exceeded 100 mm.
  The empirical 99th percentile uses draw 64 in sorted order. Bounds
  uses 64 stratified midpoint ranks while legacy draws are stochastic.
  Sampling error differs between methods. Avoid interpreting P99
  changes as a resolution of the A7 tail concern.
- **Duration.** The observed endpoint frequency was 22.14%. Bounds
  produced 22.61% and measured MX 1.22%. Relative peak time averaged
  0.408 for the gauge and 0.487 for both profiles. Measured five-minute
  bins and training hours resolve timing differently. On 16,110
  multi-burst days Bounds averaged 5.30 h versus 11.40 h between
  observed onset and end and 2.24 h of wet bins. EI₃₀ was 6.21% high
  on this subset. A profile that fills every interval changes the dry
  time available for infiltration.

## Long runs

[Crosswalk](artifacts/crosswalk.csv) links the 159 A7 candidates to
the [v4 retrospective database](../20261230-ghcn-rain-rebuild/package.md)
by WBAN, state and coordinates. All 142 matches use Fullhart-adjusted
hourly MX.5P. The 17 unmatched gauges are listed. The [driver](../../../research/ghcn-rs/intensity/a1/src/bin/a8.rs)
loads monthly v4 precipitation, temperature, dew point, radiation and
wind into the generator state in source units. One July wind sector
at Merced had a single observation and zero spread. Its undefined skew
was set to zero, which cannot affect the speed with zero spread.

Mode 5 ran on a Gregorian calendar from 2001, without interpolation.
The faithful burn offsets 0, 131071 and 262147 advance K1–K9, leaving
K10 unchanged. Each run retained CLIGEN's weather and legacy storm
parameters. The experimental branch uses a separate SplitMix64 rank
keyed by station, offset index and day index and reuses the relative
peak time. Both curves use the same unrounded depth. The direct branch
only replaces the warm wet profile downstream of weather generation.
The [runs](artifacts/runs.csv) cover 426 station/start combinations
per horizon. All daily rows and retry diagnostics for the first 30 years
were identical to their counterparts in the 100-year experiments.

| National warm-day metric | 30 y adjusted | 30 y Bounds | 100 y adjusted | 100 y Bounds |
|---|---:|---:|---:|---:|
| Mean annual maximum I₃₀ (mm/h) | 56.94 | 47.13 | 57.75 | 47.48 |
| P95 annual maximum I₃₀ (mm/h) | 105.66 | 93.64 | 107.31 | 95.35 |
| Mean annual E (MJ/ha) | 114.78 | 97.52 | 116.39 | 98.87 |
| Mean annual EI₃₀ (MJ mm ha⁻¹ h⁻¹) | 4,127 | 2,528 | 4,264 | 2,602 |

The [annual table](artifacts/annual.csv) weights each station-year
equally and retains zero years. These are synthetic differences.
The reconstructed monthly archive includes the gauge test years.
Tmin above 3 °C differs from the observed wet-hour rule. Only
3,049,775 of 4,922,432 wet days qualified across all 142 century
sites and starts. Of these 910,597 also appear in the short runs.
The national EI₃₀ change was −38.74% over 30 years and −38.97% over
100. At 100 years the three starts ranged from −39.19% to −38.86%.
[Station results](artifacts/station_runs.csv) include four increases
in the national panel, up to +44.60% at Yosemite Village. This index
is a warm-day energy × intensity sum, with no event erosivity threshold
or inter-day joining. It cannot establish a return period or soil loss.

The [limit audit](artifacts/storms.csv) separates target concentration,
continuous peak, sampled rate and instantaneous apex. Across the 142
gauges, 19,293 storms needed the duration limit and 13,468 encountered
the instantaneous ceiling. Continuous half-hour target misses above
10⁻⁸ mm/h numbered 9,714. The worst national miss was 227.56 mm/h.
The 1.01 floor and common type II ceiling are stress assumptions.
Legacy cap counts are unavailable from the emitted rows. The maximum
absolute volume discrepancy was below 10⁻¹² mm.

## Warnings and sensitivity

CLIGEN shares a retry counter across parameters in a month. At its
10,000-attempt limit it accepts the last batch and can record multiple
failed parameters in one month. [QC counts](artifacts/qc.csv) use the
process observer. There were 9,434 affected station-months among
511,200 in the long runs. Omitting affected months changed the
national century EI₃₀ difference to −39.07%. The sensitivity removes
entire months from the paired sums, without reinitializing the streams.

The measured MX sampler separately reached its uniform retry limit at
Sitka on 2025-11-14. We retained the source behavior and repeated
scoring without this gauge. National peak error was then 3.554 versus
2.480 mm/h. The `noSitka` rows retain the other gauges. To identify
the source message, run `RAYON_NUM_THREADS=1 A8_TRACE=1` with the
`a8 evaluate` command from the replay in its raw working directory.

## Reproduce and inspect

Run `bash research/ghcn-rs/intensity/a8/replay.sh` from the repository
root with the existing A7 raw cache, I2 native data behind its links
and the national v4 climate archive. The inputs script opens the
climate database read-only. If rebuilding A7 from earlier caches,
use its pinned revision `e1b0918f` for that step. The A8 sampling
entry point changes two files in A7's historical source manifest.
A8 checks the original A7 inputs and predictions, refits without
changing the estimator, and compares all resulting A7 forecasts,
display samples, support and fold data byte for byte.

The run used Rust 1.95.0, DuckDB CLI 2.0.1 and Node 26.0.0. See the
[source](artifacts/config.sha256), [input](artifacts/inputs.sha256),
[binary](artifacts/build.sha256), [run](artifacts/draws.sha256)
and [per-station sample](artifacts/streams.sha256) hashes.
Each station digest covers the observed files followed by the generated
files in C-locale filename order, including the integer query depths.
The replay verifies the numerical tables and the offline HTML. Node
assembles the presentation and checks the example profiles independently
of Rust. All individual draws and intermediate files stay in ignored
`raw/` directories. The scripts use the faithful library in the research
driver and leave the production profile selection intact.

## Verification and disposition

- Workspace formatting, strict Clippy and tests passed. Both research
  builds passed formatting, strict Clippy and 23 release tests. The
  two new tests check the exponential inversion, wettest window, short
  storms, volume, peak limits and limiting durations. The complete
  replay matched all tables and HTML. Generation took 9.5 s, transfer
  and sampling 29.2 s, and realization 3.6 s on this machine. Times
  exclude compilation, input preparation, scoring and verification.
- Independent reviewer `expanded_review` inspected numerical trees
  `ad9acec3` and `2a320a55` against `e1b0918f`. The first run reopened
  an A7 forecast cache through a symlink and wrote identical content.
  The original forecast hash and all A7 evidence hashes matched. We
  removed the link, guarded all transfer outputs against links and
  reran with separate regular files. The reviewer verified the fix.
  The reviewer also identified unavailable legacy cap flags. Those
  entries are null and the example label explicitly identifies Bounds.
- The reviewer independently checked the 142 station matches, all
  35,442 observed profiles, 94,385 rank keys, numerical integration
  on 4,373 generated days per method, 120 matched and 48 generated
  score rows, 5,162 paired station rows, 160 bootstrap comparisons,
  all 32 annual rows, 284 station horizons, 1,200 traces and the QC
  summaries. No unresolved numerical findings.
- The reviewer checked report tree `9b3e1b70`, including 576 plotted
  profiles and all 12 embedded CSV files. The author checked desktop
  and mobile rendering, labels, station sorting and search, example
  and series controls, all downloads and local links in offline
  Chromium at 1280, 768, 375 and 320 pixels. The final label edit
  preserves the underlying data.
