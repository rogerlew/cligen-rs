# New Meadows A4c-STOCH results

**Development experiment complete. Advance to A4d evaluation. Keep
production and downstream adoption on hold.** The joint sampler better
represented PRISM humidity, wet-day contrasts and persistence in this
pilot. It also shifted the climate away from the monthly targets in
the station file. Keeping the precipitation stream fixed preserves a
different wet-day frequency than the PRISM comparison period.

## What changed

The [frozen design](../../../specifications/SPEC-STOCHASTIC-JOINT.md)
selects one historical joint departure from the same month and wet state,
using precipitation rank and yesterday's six realized weather departures.
The [sampler](joint.py) runs after the immutable A4a generator exits.
PCG64 supplies one independent draw per day. No donor can affect an A4a
draw, QC retry, storm or later precipitation. All products are private
study outputs. No executable profile or public climate reader changed.

| Control | Days | Distinct donors | Below / above fit | Solar ratios limited |
|---|---:|---:|---:|---:|
| Original, years 1–31 | 11,322 | 6,288 | 153 / 22 | 12 |
| K10 burn 17, years 1–4 | 1,461 | 1,316 | 19 / 2 | 1 |
| K10 zero burn, year 100 | 365 | 352 | 1 / 1 | 0 |
| Original, year 400 | 366 | 361 | 4 / 1 | 0 |

Across 13,514 rows, dates, precipitation, duration, time to peak,
intensity ratio and both wind fields matched bit for bit. The
[controls](controls.json) reproduce A4a's exact file and process hashes,
including six existing random-deviate QC warnings in the long run and
one in the K10 burn case. The isolated sampler never calls the original
RNG. There was no new trace instrumentation. The [audit](audit.json)
independently reconstructed every eligible pool, random choice, donor,
weather vector and stream end state. Both builds and the clean replay
matched the [seal](seal.json). All 13 solar adjustments retained their
raw ratio. There were no nonpositive implied endpoint pressures. This
does not establish hourly consistency or qualify Forest.

## Comparison with the 2011–2020 PRISM validation partition

The primary synthetic record spans 31 years. Compare distributions
against the 3,653 later PRISM days, without pairing individual events.
A4a reports scalar TD and derived RH. Its deficit diagnostic is
max(0, E(T) − E(TD)) at the two temperatures. A4c carries the selected
PRISM pair and TD independently. They describe different daily
summaries. A zero minimum deficit does not determine the actual hour
of saturation.

| Daily diagnostic | A4a | A4c | PRISM later |
|---|---:|---:|---:|
| Wet days | 21.29% | 21.29% | 34.33% |
| Minimum VPD zero | 86.42% | 17.23% | 17.30% |
| Mean minimum VPD, Pa | 11.07 | 63.74 | 71.12 |
| Mean maximum VPD, Pa | 1,297.17 | 1,399.52 | 1,420.45 |
| Correlation of the two deficits | 0.188 | 0.660 | 0.703 |
| Scalar pressure strictly above E(Tmin) | 9,784 | 7,467 | 2,230 |
| Scalar pressure exactly E(Tmin) | 0 | 91 | 40 |
| Scalar TD below Tmin | 1,538 | 3,796 | 1,383 |
| Mean wet minus dry temperature range, °C | −1.42 | −6.31 | −7.29 |
| Mean wet minus dry solar energy, MJ/m²/day | −1.63 | −6.27 | −7.84 |

The scalar still implies strict cold-end exceedance on 65.95% of
A4c days, compared with 61.05% in PRISM. Neither scalar exceeded or
equaled saturation at Tmax in the primary comparison. Deriving humidity
from TD alone would lose much of the improvement in the extrema.

The [pressure sensitivity check](precision.json) found a numerical
distinction on tied days. The selected source TD and Tmin were equal
on 134 days. After center and residual reconstruction 34 temperatures
remained exactly equal and 91 pairs of A3 pressures were exactly equal.
The maximum TD or Tmin error was 3.55 × 10⁻¹⁵ °C. Counts above use
pressure arithmetic. Original temperature ordering alone would give
7,438 strict exceedances. No rounding correction or floor was applied.

### Monthly errors

Each entry is the mean absolute difference from validation across
the same 12 calendar months. Each pair reads A4a → A4c. The two
correlation columns are dimensionless. Wet amount uses positive-depth
days only. Lag uses consecutive days grouped by current month.

| Weather | Mean | Wet minus dry | Wet amount correlation | Lag-one correlation |
|---|---:|---:|---:|---:|
| Tmin, °C | 1.981 → 0.605 | 2.916 → 0.726 | .177 → .150 | .675 → .151 |
| Tmax, °C | .634 → .547 | 3.005 → .798 | .192 → .115 | .734 → .152 |
| Range, °C | 1.708 → .760 | 5.305 → .726 | .295 → .128 | .561 → .192 |
| Solar, MJ/m²/day | .923 → .608 | 5.189 → .500 | .400 → .215 | .434 → .125 |
| TD, °C | 1.240 → .340 | 3.374 → .682 | .244 → .148 | .754 → .204 |
| VPDmin, Pa | 59.63 → 11.43 | 32.17 → 13.29 | .157 → .129 | .503 → .146 |
| VPDmax, Pa | 144.50 → 87.76 | 523.56 → 77.04 | .240 → .128 | .637 → .179 |

All seven monthly standard-deviation errors also decreased. Endpoint
correlation error fell from .150 to .077. These are development
comparisons on the product used for fitting. The shorter controls
exercise replay. Their errors do not uniformly decrease.

**Station fidelity worsened.** Against the .par monthly means, Tmin
error went from 0.087 to 1.422 °C, Tmax from 0.066 to 0.485 °C, solar
from 0.013 to 0.340 MJ/m²/day and TD from 1.152 to 2.384 °C. The fit
uses PRISM seasonal centers. Station and grid targets differ, including
location support and record length. A4d must evaluate this tradeoff
explicitly before any adoption decision.

### Wet depths outside fitted monthly support

Of 2,411 simulated wet days, 175 (7.26%) were outside the monthly fit
range. PRISM had four such days in 1,254 wet days (0.32%). April was
below, March, July and September above. The simulation retains actual
depth and queries the respective rank boundary. This tests only endpoint
sampling, with no extrapolated weather response.

| Group | Maximum gap, mm | Mean rain, mm | Mean range °C, A4a → A4c | Mean solar MJ/m²/day, A4a → A4c | Mean maximum VPD Pa, A4a → A4c |
|---|---:|---:|---:|---:|---:|
| Below, 153 days | 0.036 | 0.254 | 14.90 → 10.83 | 11.05 → 8.96 | 783 → 597 |
| Above, 22 days | 31.989 | 42.182 | 18.49 → 10.29 | 16.06 → 10.48 | 1,462 → 727 |

Three above-range validation days averaged 6.50 °C range,
4.10 MJ/m²/day solar and 493 Pa maximum deficit. One below-range day
had 15.50 °C range, 20.79 MJ/m²/day and 940 Pa. Samples are too small
and season mixes too different for a tail skill claim. Report this
support mismatch separately in A4d. Never alter a storm to hide it.

## Evidence and next decision

[Quality report](quality.json) and [monthly records](monthly.jsonl)
use the field order in the quality report. Quantiles are 5th, 50th and
95th, standard deviations are population values, and null indicates an
undefined statistic. See [reproduction](replay.md).

Carry the unchanged candidate and A4a controls into the planned 30-
and 100-year evaluation. Require independent station evidence for
physical claims. The entire PRISM pilot is exposed development data.
Freeze thresholds, replicate identities and treatment of the station
target tradeoff before examining independent outcomes. Do not tune on
the 2011–2020 comparison.
