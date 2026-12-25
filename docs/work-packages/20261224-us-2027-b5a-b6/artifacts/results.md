# US 2027 · Does excluding Daymet improve precipitation estimates?

**Keep the reference and experiment separate.** B3.2 implements the source
exclusion. It failed both predeclared development tests. Neither candidate
replaces the production collection. No new evaluation or confirmation.

## Comparing sources

[Grid-only investigation](investigation.json) · [Code](../../../../tools/us2027_b6/investigate.py)
· [Literature and interactive analysis](../../../../tools/pages/static/daymet.html)

At 2,617 resolved stations with all three grids, annualized mean precipitation
was 900.70 mm for Daymet, 866.03 for PRISM and 863.47 for gridMET.
Daymet exceeded the midpoint by 35.95 mm, or 4.16% of the mean midpoint.
The median relative station gap was +3.66%. Of 98 large disagreements
(absolute gap >20%, pair within 5%), 96 were wetter and 88 west of 110°W.
Do not interpret the differences as a national trend or a gauge bias.
The sample weights station locations equally and uses gridded values only.

Across 30,672 paired months the median relative gaps in wet-day frequency
and conditional amount were −19.47% and +28.80% at >0 mm. They became
−1.84% and +8.40% at ≥1 mm. The corresponding daily contribution gaps were
+3.89% and +5.48%. The ≥1 mm rule drops lighter precipitation. Medians
of separate ratios do not generally multiply back to the median total.

## Development tests

[Freeze 7eb49ab](../../../specifications/SPEC-US-2027-B6.md) ·
[Source access receipts](science.json) · [Fit results](errors.json)

Compared on the 298 allowlisted fit candidates, with each contributing
geographic block weighted equally. Neither arm fits new coefficients.
Reproduced the original point and B3.1 predictions, days, masks and keys
exactly. Held the dates and points fixed and pooled the remaining source
counts at mass 0.75 PRISM and 0.25 gridMET. Only contributing grids
receive weight. Both share information. The occurrence denominators and
conditional moments follow [B3](../../../specifications/SPEC-US-2027-B3.md).
The fixed thresholds require ten blocks, ≥2% scaled improvement, a majority
of blocks improving, ≤5% regression in each block-averaged field MAE and
≤10% regression in each pooled absolute-error 95th percentile.

| Matched dates | Stations | Months | Improved blocks | Scaled error before → after | Gain |
|---|---:|---:|---:|---:|---:|
| >0 mm | 249 | 2,581 | 10/42 | 0.505 → 0.583 | −15.57% |
| ≥1 mm | 248 | 2,535 | 34/42 | 0.638 → 0.562 | +11.97% |

The >0 mm method worsened both average and tail errors beyond the limits
for wet-day mean, both transitions and wet fraction. At ≥1 mm the mean,
skew and wet-after-dry errors exceeded their average limits. Mean and
wet-after-dry errors also exceeded their tail limits. At >0 mm mean daily
wet contribution MAE fell from 0.1192 to 0.0814 mm/day while wet-day
mean MAE rose from 0.6065 to 0.9243 mm. Getting total depth closer
can hide changes in occurrence and amounts. No retrospective threshold change.

When we recomputed complete months without Daymet, the date counts changed
for 211 primary and 203 sensitivity pairs. The revised method added 37
and seven fit months respectively, losing none. Each method used its own
corresponding gauge dates. Gains on the original pairs were −15.57% and
+12.00%. The JSON uses common for fixed dates and revised for recalculated
dates. Each field lists B3.1 then B3.2. Triples are pooled signed bias,
equal-block mean absolute error and pooled 95th percentile absolute error.
Units are mm/wet day for mean and SD, fractions for probabilities and
frequency, unitless skew and mm/day for wet contribution.

## Application and grades

[Station comparison](revision.csv) · [Paired field and month changes](comparison.json)

All 2,765 keys remain in the explorer. With agreement v1 fixed, station counts
A/B/C/D/F changed from 294/564/1,013/556/245 to 561/885/965/165/96.
1,393 rose, 20 fell and 1,259 were unchanged. One station remained E
and 92 remained U. 161 station denominators changed. The number of
contributing grids changed in 153,850 estimated slots. The two remaining
grids share PRISM information. Lower spread is partly mechanical.

Of 398,160 primary slots, 377,846 had estimates in both versions.
66,812 gained a grade and 9,714 lost one on paired estimates. The mean
absolute discrepancy score fell from 1.170 to 1.026 screening units.
There were 925 newly estimated and 3,060 newly retained slots. B3.2 has
378,771 estimates, 6,141 historical retentions and 13,248 unresolved slots.
Non-rain estimates did not change. In comparison.json old and new are
mean scaled scores on paired estimates. Interpret abs_delta only for
individual fields in their comparison units. Station d/n counts original
severe flags per estimated slot. Cell grades and flags use B4 record order.

## Distribution

[Source review](rights.md) · [Snapshot receipts](releases.json) ·
[Project receipts](project.json) · [Reproduction](replay.md)

Two immutable opt-in builds each have 2,673 files and corresponding documents.
B3.1 transport bytes match B5 at every key. The first 10 SQLite columns
follow the station catalog contract. State uses the filename prefix instead
of the old placeholder, and the states lookup repeats that code as the label.
An eleventh column gives annual precipitation in inches from WEPPpy's
rounded-input monthly calculation. This uses WEPPpy's month lengths and
probability safeguards, distinct from the grid annualization above.

All 5,346 transports round-tripped through CLIGEN station conversion and
WEPPpy station metadata and parameter parsing. The receipt records maximum
absolute transport loss by field in comparison units. Wet-day mean and
SD errors were under 0.00128 mm and temperature errors below 0.00278 °C.
A station document describes the transported bytes. It cannot replace
the research archive. The project adapter is a standalone caller seam.
No WEPPcloud production controller, Config Builder default, release tag
or generator changed. B5 simulation results pertain to B3.1 only.
