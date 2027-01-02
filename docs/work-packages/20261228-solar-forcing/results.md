# Solar energy at stations without radiation measurements

**Use F4 as the research forcing estimate when station radiation
history is unavailable.** It adjusts ERA5 using observations from other
stations in earlier years. The target supplies coordinates, an explicit
supported interval and hourly gridded shortwave. Keep S2 for gaps inside
a measured record. Both methods leave accepted observations alone.

## Independent station check

We chose F4 on 106 stations and froze the decision before scoring 18
other stations. None of the 18 supplied a single measured radiation
value for fitting. Full-station holdouts include all accepted hours
in [2019-01-01 08Z, 2022-01-01 08Z). Each station has equal weight.
The 95% limits below come from 10,000 paired station bootstrap samples.

| Confirmation MAE | ERA5 | F4 | F4 minus ERA5 (95% interval) | Stations improved |
|---|---:|---:|---:|---:|
| Daylight, W/m² | 72.61 | 67.57 | −5.03 [−8.39, −1.06] | 15/18 |
| Daily energy, MJ/m² | 2.250 | 1.891 | −0.359 [−0.548, −0.159] | 15/18 |

Daylight MAE fell **6.9%** and daily MAE **16.0%**. Average station
daylight bias fell from +32.59 to +3.87 W/m². Daily bias fell from
+1.410 to +0.159 MJ/m². There were 472,549 accepted station-hours,
235,972 daylight hours and 19,530 complete local standard days.
Daylight is a grid proxy, the maximum same-hour ERA5 value within
seven days on either side exceeding 20 W/m².

The three daylight regressions were Mauna Loa (120.60 to 140.53 W/m²),
Titusville (79.41 to 80.99) and Everglades City (84.45 to 85.72).
Only 789 confirmation daylight hours lacked an eligible contemporary
report within 350 km. Across those hours F4 reduced pooled MAE from
29.96 to 27.76 W/m², while equal-station MAE increased from 24.79
to 25.35. This is weak evidence for geographically isolated stations.
F4 itself uses no contemporary reports anywhere.

[Station scores](artifacts/confirm-sites.csv) · [Pooled and station means](artifacts/confirm-summary.csv) · [Intervals](artifacts/confirm-ci.csv) · [Donor support](artifacts/confirm-support.csv)

## Whole-station development

The [screen](artifacts/preflight.csv) retained 124 of 142 sites.
Sixteen had zero accepted solar measurements in this window. Two
lacked endpoint support. Five folds of 19, 23, 17, 23 and 24 sites
supplied 2,768,863 accepted development hours. The separate confirmation
set used the eligible sites outside both earlier solar rosters.

| Method | Daylight MAE (W/m²) | Daylight bias (W/m²) | Daily MAE (MJ/m²) |
|---|---:|---:|---:|
| F0 Raw ERA5 | 75.39 | +43.54 | 2.459 |
| F1 Pooled correction | 69.45 | +2.50 | 2.020 |
| F2 Localized correction | 69.23 | +2.53 | 2.011 |
| F3 With nearby simultaneous errors | 68.04 | +2.20 | 1.942 |
| F4 Historical transfer | 67.81 | +14.95 | 1.973 |

F4 led on the primary metric by 0.23 W/m² over F3. F3 had less
bias and lower daily MAE in development. Neither ranking establishes
that F4 generally beats F3. The independent decision tested F4 against
raw ERA5 under the [frozen rule](package.md). The
[lock](artifacts/lock.sha256) covers the original experiment in 2b4614c.

The [dark-hour audit](artifacts/dark-audit.csv) found 9,320 readings
above 30 W/m² at St. Mary in hours where the grid envelope was zero.
Darrington had 39, including a 1,431 W/m² value. These readings passed
the original NOAA flag screen. They may indicate sensor problems.
Removing both sites from development scoring after the fact, without
refitting, left F4 first at 66.76 versus 66.95 for F3 and 74.57 for
ERA5. No exclusions were made in the reported primary comparison.

[Development scores](artifacts/dev-summary.csv) · [Site sensitivity](artifacts/sensitivity.csv) · [Development intervals](artifacts/dev-ci.csv)

## What transfers

F4 learns typical gridded errors in bins of available light and the
fraction of that light supplied by ERA5. It pools donor stations and
gives more weight to nearby stations. The 69-station calibration
roster used visible 2015–2017 values and was screened for later
coverage. That screening excluded two earlier donors. No current
radiation observation is needed to use the frozen roster. Training
excludes every target ID, the same grid cell and stations within
25 km. The grid provider may incorporate station-related information.
The calibration does not explicitly model terrain, shading or clouds.

A standalone run produced **894,336 hourly forcing rows at 34 sites**
in 2019–2021. Sixteen had no accepted radiation in the window, and
the other 18 are thermal targets for which the available archive
lacks a measured channel. No lifetime absence claim follows. There
is no reference truth to score these application sites. Outputs are
separate Parquet files with JSON sidecars and never extend the
specified station bounds. Each record gives solar energy in J/m²,
forcing origin, method and historical contributor count.

Of these hours, 485,432 used F4 and 408,903 had a zero grid envelope.
One additional hour at USW00063862 (2020-05-08 17Z) lacked calibration
support and fell back to 62 W/m² from ERA5, or 223,200 J/m².
The [application summary](artifacts/application.csv) includes all sites.
The [timed transfer](artifacts/transfer-timing.txt) took a median
0.139 s on ten M4 workers over five trials after warm-up. This covers
sandbox launch, input loading, calibration, hourly prediction, hashing
and output writes. Staging, compilation and verification are separate.

## Verification and disposition

Reviewer forcing_review checked 2b4614c and the standalone transfer
extension. They independently reproduced all five estimates with
native DuckDB, verified partition membership, donor counts and
disjointness across years, recomputed the intervals and checked the
34 application series. No blocking findings. We documented the
later coverage screen and the limits of the unmeasured-site claim.

Ran both workspaces' formatting, all-target Clippy with warnings
denied and tests. Moved shared staging helpers above the unit tests
to resolve a Clippy ordering failure and reran the research gates.
The [offline replay](../../../research/ghcn-rs/README.md#whole-station-solar-forcing)
rebuilt the private DuckDB archive and matched the input, forecast,
application and score manifests. With all contemporary donors removed,
the standalone export reproduced F4 × 3,600 exactly for all 3,261,696
axis rows across the 124 held-out stations. One and ten workers agreed
byte for byte. A deliberately reintroduced target ID failed closed.

EXECUTED-COMPLETE for this research experiment. The 2019–2021
confirmation sites are retired for these answers. Performance across
1980–2025, short windows and older grid regimes remains unverified.
No production weather defaults or station parameter files changed.
