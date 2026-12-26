# A4e-X1 · What the test climates do

Researchers can run six private Tahoe climates now. Use the two A4a
controls as anchors. Use **center** to test conditional weather and
**dew** to change just the text dew point. All six preserve their
respective storms. Forest uses the printed daily scalar. The native
deficit experiments produced impossible endpoint pressures and stayed
out of Forest.

[Run a climate](replay.md) · [Quality contract](../../../specifications/SPEC-A4E.md) ·
[All groups](groups.csv) · [Seasonal behavior](seasons.csv) ·
[Forest results](snow.csv) · [Delivery hashes](delivery.json)

## How to interpret quality

The operator moved A4e to quality disclosure after the paired runs.
Each directory includes QUALITY.md and quality.json with twelve monthly
targets and departures in the machine record, paired errors at full
and text precision, warnings, wet-depth support, humidity limitations
and results from both hills. Read the departures in the context of
the intended use. No composite grade or station tolerance determines
suitability. Preserve the original [A4d HOLD](../../20261224-a4d-stochastic-evaluation/artifacts/results.md)
and [prospective design](freeze.md) for historical comparison.

### Station fidelity

Mean absolute errors of twelve equally weighted monthly climatological
means, medians across completed scenarios at each site. The first three
fields are °C, solar is MJ/m²/day. The groups have 12, 10 and 10 scenarios
respectively. Nested horizons and shared trajectories preclude independent
replicate inference.

| Site | Forcing on current station | Tmin | Tmax | Dew | Solar |
|---|---|---:|---:|---:|---:|
| New Meadows | A4a | .046 | .044 | .109 | .128 |
| | Original fit | 1.388 | .538 | .383 | .828 |
| | Contemporary refit | .854 | .343 | .298 | .631 |
| | Center | .244 | .288 | .263 | .141 |
| Mt Wilson | A4a | .049 | .048 | .049 | .099 |
| | Original fit | .447 | .679 | .909 | 1.417 |
| | Contemporary refit | .463 | .499 | .639 | 1.136 |
| | Center | .295 | .326 | .384 | .266 |
| Fish Springs | A4a | .045 | .052 | .052 | .101 |
| | Original fit | .645 | .360 | .740 | .683 |
| | Contemporary refit | .768 | .359 | .457 | .601 |
| | Center | .448 | .560 | .371 | .111 |

**Target effect.** On exactly the archived A4d weather, changing the
score target reduced Mt Wilson's paired dew disadvantage dramatically.
The range of group median paired dew changes over all three stations
went from +0.475 to +4.957 °C to −4.976 to +0.024 °C. Rescoring puts
the old control far from contemporary targets too.

**Station effect.** Regenerating on .7 moved A4a very close to the
new normals. With the old companion the conditioned dew disadvantage
returned at +0.238 to +0.924 °C. The locations, elevations, calendar,
executable bytes and sampler were stable. New inputs change the parent
weather, including which days are wet. This is a whole-file intervention.
It cannot identify a single predictor's effect.

**Fit and reconstruction.** The contemporary PRISM companion reduced
dew and solar error at each site but increased Tmin error at two.
Monthly fit-based centering reduced eleven of twelve site–field medians
relative to that refit. Fish Springs Tmax increased from .359 to .560 °C.
Compared with the current parent, group median
Tmax error still increased by 0.191–0.597 °C. At Fish Springs, 30 years
original, median parent and center errors were .059 and .657 °C and
the median paired increase was .597 °C. The range by burn was .461–.618.
The separate **balance** sensitivity reproduced the four means within
1e−9 by construction. It uses the whole simulated horizon. It removes
those sampling deviations and changes the answer if the horizon changes.
Use it only to isolate that constraint. It supplies no evidence of skill.

**Historical calculation only.** A4d's 0.5 rule flagged 12 of 12
groups originally, four after rescoring, twelve after regeneration,
twelve after refitting, three after centering and zero after imposed
balance. The remaining center flags were Fish Springs Tmax at 30 years
both families and 100 years K10. All stages have the same four missing
parents. No group met A4d's simultaneous POWER mean rule. The original
rule triggered the planned balance diagnostic before the operator's
change. No new cutoff replaces it.

### Weather structure and empirical support

Against exposed 2021–2025 POWER, center reduced the median paired
monthly lag-correlation error for all seven variables in every group,
and wet-depth association error for six or seven. Only two to five
monthly mean errors improved per group. All had 12 common months.
Median dew lag error at New Meadows fell from .741 to .226 and mean
dew error rose from .573 to .692 °C. At Mt Wilson POWER's grid
elevation is 395 m versus 1,740 m at the station. POWER dew error
shifted from 6.931 to 6.806 °C while overlapping 2011–2020 PRISM
shifted from .352 to .631 °C. These are product comparisons.

A4d's sparse daily GHCN records give mixed temperature evidence. For
example, at Fish Springs Tmin error moved from 1.630 to 1.564 °C
and Tmax from .868 to 1.123 °C. The same precipitation yields identical
errors within each pair. A reported day and a synthetic day never share
an event comparison. Across 142,754 simulated wet rows, the refit and
center retained 12,678 below and 206 above the monthly fit range, up to
103.17 mm above. Ranks at the boundaries cannot establish extrapolation.
The A4c solar limit applied 345 times in the core refit. In New Meadows
winter, wet and dry control dew means were −7.62 and −7.52 °C. Center
gave −4.47 and −8.65 °C. Winter wet days within 2 °C of freezing by
midpoint rose from 8,044 to 12,836 on the same 30,776 wet rows.
[Seasonal counts](seasons.csv) include both tails of the temperature
regime and depth totals for near-freezing wet days.

**Physical humidity.** For 708,562 core days per arm, the existing
control bounded RH at the cold end on 173,228 strict exceedances.
The old fit on new parents had 77 nonpositive implied pressures and
298 invalid or unordered RH proxies. Refitting gave 84 and 319.
The two raw Tahoe refits added 9 and 6 pressure failures. Daily
deficit extrema need not coincide with temperature extrema. Those
numbers diagnose a failed reconstruction assumption, without proving
the measurements impossible. Keep raw refits for diagnosis only.

Center's two assumed states had zero invalid pressures or pairs and
retained 200,285 core days with scalar TD above Tmin. The positive
depression model yields **no exact zero minimum deficit**. Native
refit had 59,828. The construction can miss actual saturation. New
Meadows median monthly RHmin error against gridMET rose from 1.76 to
12.46 percentage points and RHmax from 4.26 to 13.26. Ordered endpoints
cannot establish realistic hourly timing. The pressure diagnostics
and Forest's scalar rule represent different assumptions.

**Measured hours.** The [metadata screen](screen.json) found nearest
hourly leads at 16.50, 0.48, 36.98 and 16.37 km in pilot then Tahoe
order. Only KMWS met the spatial screen. Its elevation is 1,739.2 m,
0.48 km from the Mt Wilson station file coordinates. Its historical
ASOS identity appears in PRISM normals, including seven dew months.
The [hourly receipt](hourly.json) has 58,930 same-report QC 1/5
temperature and dew bins, 585 complete UTC days, 225 adjacent days
and no complete month or year. There were 28 eligible one-hour
precipitation bins, no complete precipitation day and no usable
radiation series. Five qualifying manual rain and eight snow reports
had paired temperatures. All eight snow and none of those rain reports
were within ±2 °C. These isolated reports cannot measure phase fractions.

Using available complete days by calendar month, median control → center
MAE against KMWS changed from 3.15 → 3.28 °C for daily mean dew,
8.03 → 14.97 and 5.45 → 3.31 percentage points for RHmin and RHmax,
225 → 150 and 314 → 379 Pa for VPDmin and VPDmax. Derive measured-side
extrema using coincident T and TD. Daily generated proxies lack those
timestamps. These are descriptive differences with uneven sampling,
potential shared inputs and different day boundaries. There is no
independent site-wide, phase or national skill evidence.

### Inherited CLIGEN wind behavior and exact preservation

Both runs reproduced all A4d scores, donor choices, warnings (648),
four rejections, 80 pressure failures and original decision. All new
core arms also have 32 of 36 strict pairs. Their 708,562 days each
retain the exact four date/index and six weather columns, including
precipitation, duration, time to peak, intensity ratio and both wind
fields. The regenerated matrix logged 466 warning lines across all 36 core
requests and 261 cap events on completed parents. Every control runs
to completion or rejection before sampling. Process hashes, unaltered
controls and independent PCG64 replay cover the stream boundary.
There was no new direct instrumentation of CLIGEN RNG internals.

[Wind traces](wind.json) and [new parents](parents.json) bind exact
raw values, days and digests. North-sector interpolation wraps negative
radians with f32 6.283185 and multiplies by 57.296. Their f32 product
bounds this overshoot at 360.001373291015625°. The Mt Wilson, Fish
Springs and Tahoe cases are 22, 44 and 28 f32 steps above 360. The
same rows print direction 360 in F4.0. The operator considers
the modeling risk of this inherited legacy CLIGEN behavior negligible.
No wind correction or interface change is planned.

The practical effect here is on coverage. Strict v2 requires [0,360].
It rejected Mt Wilson burn 48000 on day 36,012 and Fish Springs burn
95000 on day 32,313 in both families, plus the separate Tahoe original
burn-zero diagnostic on day 15,592. Both delivered Tahoe families use
the prespecified burn 17. The diagnostic v1 replays expose the raw angles.
The a4e_wind_v1 ledger records each trace alongside the v2 rejection.
No v1 replay entered scoring or Forest.

### WEPP-Forest sensitivity

These examples are runnable. Both controls and their conditioned and
dew-only variants have 16,802 synthetic dates. Each printed series
contains 40,118.4 mm over 3,956 wet days, averaging 872.1 mm/year
against the Tahoe expectation of 878.3. Keep the accepted national
−1.97% transfer result separate. No precipitation adjustment.
Printed Tmin / Tmax / TD / solar MAEs were .097 / .123 / .078 / .232
for both controls and .269 / .408 / .344 / .293 and .228 / .385 /
.232 / .274 for the two centered climates. Of Tahoe wet days, 381
were below and 12 above the contemporary donor range.

Mean annual results on hill 195 distributed, 45 complete water years.
Depletion is the first post-peak day at or below 1 mm, from October 1.
All 45 dates were observed in each simulation.

| Family and forcing | Phase | Snow mm | Peak SWE mm | March 31 SWE mm | Depletion day |
|---|---|---:|---:|---:|---:|
| Original control | RST | 248.1 | 148.8 | 34.6 | 145.7 |
| Original control | HP | 499.2 | 393.8 | 276.9 | 200.8 |
| Original center | HP | 503.6 | 388.4 | 286.9 | 198.1 |
| Original dew only | HP | 419.2 | 301.5 | 166.2 | 184.6 |
| K10 control | HP | 499.2 | 393.8 | 276.9 | 200.8 |
| K10 center | HP | 485.4 | 353.7 | 250.3 | 187.9 |
| K10 dew only | HP | 419.6 | 314.5 | 180.7 | 185.8 |

The two controls differ in time to peak on 3,946 typed days. The
conditioned runs also use different sampler seeds. Family contrasts
cannot isolate K10. For original HP, near-freezing winter arrivals
over all 46 years on hill 195 included 8,420 mm snow and 633 mm rain on control, 11,939
and 2,470 on center, 7,344 and 1,663 on dew only. Daily dew exceeded
air in 267 of 6,160 such control wet hours and 1,709 of 6,121 on dew
only. HP caps the ratio at saturation. Dispatch and receiving hours
can change with pack history. TD also enters melt. Only dew versus
control isolates the forcing input, and even there the snowpack
response cannot be attributed solely to the phase equation.

On hill 417 distributed the original HP peak moved from 381.1 to
374.1 mm on center and 286.5 mm on dew only. [All modes](snow.csv)
include legacy RST, HP, standard, distributed and both hills. Surface
runvol was zero throughout. This says nothing about subsurface or
outlet flow. No watershed parameters changed. In each execution,
1,209,744 element-days matched incoming water, SWE and liquid release
exactly in the probe. Maximum absolute errors in mm were 0.000098
for cumulative input including pending arrivals, 0.000011 for daily
phase closure and 0.00754 for cumulative pack closure. No omitted
winter trace mass. The reporting sidecars retain both reconstructed
humidity pairs. The missing consumer capability is an explicit contract
for time-varying vapor pressure on receiving hours, with units, bounds,
day transitions and provenance. Until then use the scalar sensitivity
as labelled.
