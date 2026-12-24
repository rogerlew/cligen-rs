# A4d-STOCH decision, 24 December 2026

**HOLD production integration.** The unchanged A4c candidate preserved
storms and improved day-to-day persistence. It failed station fidelity in
all 12 groups. Four required A4a parents failed, and some sampled Mt
Wilson VPD pairs imply nonpositive vapor pressure at the corresponding
temperature endpoints. The decision holds even if Tmin is omitted from
the station test. No station revision, model adjustment or new production
profile is warranted from this three-site experiment.

[Score tables](tables.md) · [Frozen rules](freeze.md) ·
[Decision record](decision.json) · [Replay](replay.md)

## What passed

The original and K10 families each used three predetermined burns at
30 and 100 years at all three sites. All 18 short runs and 14 of 18
long runs completed. There were two or three valid pairs in every
group. Both independent executions reproduced every completed file
and all four rejections. The [readback audit](checks.json) replayed
every donor choice and PCG64 stream end state for 708,562 days.

The original executable finished before candidate selection began.
A4c had no access to the running CLIGEN process. Parent artifacts
and process counters replayed exactly. No change in dates, typed
precipitation occurrence or amount, duration, time to peak, intensity
ratio or either wind field was found. The [second check](verification.json)
compared protected column bytes and independently recomputed station
errors and nonpositive pressures. No new CLIGEN RNG instrumentation
was used. The [manifest](manifest.json) preserves all 648 original
random-deviate warning messages. The A4c solar limit applied 807 times.

## Why the gate failed

**Station fidelity.** The operator allowed up to 0.5 °C of additional
monthly mean absolute error per temperature field and 0.5 MJ/m²/day
for solar. The primary unit is the median paired increase within
station, horizon and family. Ranges across the four groups at each site
illustrate why the hold is independent of a Tmin explanation.

| Station | Binding discrepancy | Increase over A4a |
|---|---|---:|
| New Meadows | Dew point | 1.31–1.43 °C |
| Mt Wilson | Dew point | 4.88–4.96 °C |
| Mt Wilson | Solar | 2.00–2.08 MJ/m²/day |
| Fish Springs | Solar | 1.63–1.70 MJ/m²/day |

The [complete table](tables.md#station-gate) includes Tmin, Tmax,
dew point and solar. No station attribution analysis was performed.
The absolute-error comparisons are between generated monthly means and
fixed station-file targets. They do not establish whether those targets
represent contemporary climate.

**Weather comparisons.** Against the separate 2021–2025 NASA POWER
product, paired median lag-one correlation errors decreased for all
seven fields in every group. Wet-depth correlation errors decreased
for five to seven fields per group. All comparisons had 12 calendar
months of support. Only two to four of the seven mean errors improved
per group. None cleared the no-increase rule for all means.

The references measure different things. For example, at Mt Wilson
the median monthly TD error improved from 6.03 to 1.18 °C against
later PRISM and worsened from 1.42 to 6.04 °C against POWER. The
POWER coordinate metadata returned 395 m for a 5,710 ft station.
The comparison tests transfer across products and periods, with
substantial differences in spatial support. It cannot decide which
series is locally correct. The [point observations](tables.md#reference-comparisons)
show mixed changes for Tmin and Tmax. The station records have no
complete five-year comparison series and no matching direct humidity
or radiation records for this gate.

**Humidity and physical limits.** A4a uses its scalar-derived endpoint
deficits. A4c carries native VPD independently of scalar dew point.
Across completed scenarios, the zero minimum deficit frequency changed
from 86.09% to 16.82% at New Meadows, 21.81% to 5.72% at Mt Wilson
and 18.93% to 1.70% at Fish Springs. These are simulated-day counts
across related trajectories. They do not establish hourly saturation.

Mt Wilson produced 80 rows where E(Tmin) − VPDmin or E(Tmax) − VPDmax
was nonpositive. No other station had that failure. The endpoint RH
proxy was nonpositive or unordered on 11 New Meadows and 294 Mt Wilson
days, including those pressure failures. Retain the diagnostic values
without clipping. The proxy assumes extrema coincide with the
temperature endpoints. Unknown timing precludes an hourly inference.
No independent colocated hourly test, Forest interpolation, snow or
melt qualification was performed. These remain outside any skill claim.

**Parent rejection.** Both RNG families rejected Mt Wilson burn 48000
on day 36,012 and Fish Springs burn 95000 on day 32,313. Matching
[legacy controls](domain.json) isolated one wind angle per affected
run, 360.000671° and 360.001343° respectively. The [v2 guard](../../../../crates/cligen/src/typed_output.rs)
requires a direction in [0,360]. The diagnostic v1 runs contributed
no scored weather. No seed replacement, wind wrapping, partial record
or substitute parent entered any comparison.

## Extreme precipitation

The [out-of-range table](tables.md#wet-depth-exceptions) reports
1,102 simulated depths above the fit maximum and 14,078 below the
minimum across 117,016 wet rows. Mt Wilson reached 326.898 mm above
its fitted monthly maximum. A4c used rank endpoints for donor
selection while preserving every storm. On above-range days it
generated less radiation, narrower temperature ranges and lower
maximum deficits at all three sites. Boundary sampling cannot
establish a calibrated response beyond support.

[Per-run scores](scores.jsonl) include common-support counts, monthly
errors, wet/dry contrasts, temporal persistence, zero and strict
saturation counts, wet transitions, rain and storm quantiles, conditional
weather on both tails and compound hot-dry, warm-wet and cold-wet
counts. [Reference summaries](reference.jsonl) retain corresponding
observed or gridded support. Overlapping horizons and shared original
precipitation sequences preclude treating rows as independent replicates.

## Disposition

Retain A4c unchanged as research evidence. Keep A4a and all production
defaults intact. A separate wind-domain decision is needed before a
complete v2 matrix can pass. Establish independent colocated weather
coverage and test the native humidity path before downstream work.
Defer the station discrepancy investigation to a representative or
comprehensive station study. A versioned database revision could be
evaluated there after checking station lineage, target periods and
matched measurements. No revision was made or authorized here.
