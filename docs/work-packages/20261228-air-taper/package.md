# Six-hour air temperature taper

Base `e2b97cd`. Repeat the [partial PRISM trial](../20261228-prism-outages/results.md)
on separate dates from 1995-01-01 08Z to 1998-01-01 08Z exclusive.
Use the same mask, support, eligibility, calendar and donor rules. Take
up to 48 continental test targets, preferring first-time sites including
the preceding outage roster in exposure checks. Retain every selection.
Hide the same three PRISM channels together for labels 3–4, 13–19 and
26 modulo 32 before fitting. Use the same H13 humidity model throughout.

Keep intact T14, continuous T13 and the hard partial switch as controls.
For a covered hour at distance d = 1 through 6 from the nearest
uncovered hour, put weight u²(3 − 2u) on T14 and the remainder on
T13, where u = d / 7. Reach unchanged T14 at d = 7. Keep T13 on the
uncovered side. Apply only to missing temperatures. The primary guarded
version preserves every hard-switch daily minimum and maximum by keeping
extremal hours fixed and clamping other estimates within the original
local standard day range. Also test the same taper without this guard
to measure its cost. Never smooth observed reports.

Compare guarded minus hard-switch MAE of signed hourly temperature
changes at consecutive hidden pairs crossing an air switch. Require a
negative upper paired station bootstrap 95% limit for strong evidence
and identical daily extrema. Also check that the point MAE does not
increase across the six adjoining covered-side steps (d=1 to 2 through
6 to 7), so jumps cannot simply be displaced. Report the two directions,
full-window hourly and complete daily errors, moisture effects and
unguarded comparison. Compute MAE per station then weight contributing
stations equally. Use 10,000 draws and seed 20261228. All secondary
analyses are descriptive. Freeze forecasts, rules and code before
projection of answers. No production changes or tuning on scored keys.

For the displacement check, combine the six adjoining covered pairs
within station before taking the station mean. Report each distance
separately as a diagnostic. For both switch and adjoining pairs,
report loss and return, pooling directions within station for decisions.
Check the extrema both before and after the joint H13 resolver.

## Pre-score record

Use the Gregorian hourly range [131504, 157808) since 1980-01-01,
including February 29, 1996. Preflight verifies both endpoints, leap
day and supported spans. Screen at 85% visible for each channel over
26,304 hours. No assumption of complete months or years. Only include
daily scores for affected local standard days with 24 reference hours
in the corresponding channel. Count prior natural gaps separately.
The [audit](artifacts/audit.csv) records 40,730 blocked hours per channel.

| Channel | Visible | Hidden reports | Natural gaps |
|---|---:|---:|---:|
| Temperature | 1,182,415 | 40,636 | 39,541 |
| RH | 1,178,708 | 40,468 | 43,416 |
| Dew point | 1,179,922 | 40,557 | 42,113 |

All 48 selected targets from 79 eligible continental stations return
on these separate dates. No target was a prior donor. There are 384
links to 324 distinct donors. During setup a broad year substitution
altered the Earth diameter constant. We restricted the substitution
and repeated selection before preflight and downloads. The correction
changed rounded distances by one meter on some links. All 372 sites
have valid terrain. Use the previous trial's GHCNh air, RH and Td,
Open-Meteo ERA5 air and Td, target precipitation and PRISM AN91d
daily extrema and Td. Original and masked weather remain in ignored
Parquet caches with JSON sidecars. Published grids may use target data.

V13 is continuous T13, V14 intact T14, V15 hard switching, V16 plain
taper and V17 guarded taper. HV prefixes indicate humidity forecasts.
Both partial tapers use the same masked calibration and training as
V15. Independent reviewer `humidity_review` reproduced 25 protocol
hashes, checked routing and requested explicit checks of the final
temperature path and definition of the adjoining metric. The updated
blind checks verify the blend coefficients against the decoded air
files and compare extrema on 52,651 local station dates before and
after H13, including edge fragments. The reviewer confirmed both
questions resolved and 425,265 routing checks with zero mismatches.
The primary switch comparison uses 305 pairs across 44 stations.
The adjoining comparison uses 1,860 pairs across 47 stations.

One single-worker run and three ten-worker runs matched byte for byte.
The scoring dry run passed using constant synthetic labels.
