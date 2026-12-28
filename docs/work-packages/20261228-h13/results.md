# H13 humidity transitions

**H13 passed both planned RH tests against H12.** Without PRISM,
blending H9 into H6 near observed moisture lowered hourly RH error
at all 18 first-time stations. It also reduced error in hour-to-hour
RH changes where the blend shifted. The improvement came entirely
from the first and last six hours of longer bracketed gaps.

I recommend H13 as the next joint RH and dew-point candidate. Keep
H11 as the hourly RH benchmark. It still had the smallest hourly RH
error of these policies and followed hourly changes better at the
transition. H13 had smaller errors in daily means and hourly dew
point on average. The trial changed no production defaults.

## Primary comparison

The [plan](package.md), [implementation](artifacts/implementation.sha256)
and [forecast hashes](artifacts/forecasts.sha256) were frozen in
`4039f9d` before scoring. We withheld PRISM completely from both air
and humidity estimates at 18 new continental targets in 2003–2005.
Each station contributes equally to the mean absolute errors below.
RH is in percentage points and dew point (Td) in °C.

| Quantity | Cases | H10 | H11 | H12 | H13 |
|---|---:|---:|---:|---:|---:|
| Hourly RH | 19,548 | 6.528 | 6.204 | 6.344 | 6.213 |
| Hourly Td | 19,534 | 1.215 | 1.218 | 1.187 | 1.179 |
| Daily mean RH | 1,405 | 2.100 | 2.061 | 2.037 | 1.988 |
| Daily mean Td | 1,392 | 0.415 | 0.408 | 0.406 | 0.397 |

The [paired station bootstrap](artifacts/summary.csv) gave a difference
of −0.131 RH points versus H12 (95% interval −0.171 to −0.096).
Against H11 the difference was +0.009 (−0.145 to +0.147). These data
do not establish an hourly RH advantage over H11 or equivalence.
Hourly Td improved at 13 of 18 sites versus H12, but its difference
of −0.008 °C also had an interval spanning zero (−0.019 to +0.007).
Both daily errors improved at 16 of 18 sites versus H12. Classification
of RH ≥99% worsened slightly, from 3.663% to 3.707% misclassified.

During an outage H10 uses H6, H11 uses H9 in the continental U.S.,
and H12 uses H9 only on bracketed runs up to six hours. H13 gives
H9 full weight within three hours of either visible anchor, then
84.375%, 50% and 15.625% at hours four, five and six. At hour seven
and beyond it uses H6. Both estimates use T13. H13 blends resolved
dew points and derives RH from the resulting state.

The [position breakdown](artifacts/duration.csv) isolates the effect.
At 2,249 RH hours within six hours of an anchor in longer bracketed
gaps, H12 scored 6.483, H11 scored 5.637 and H13 scored 5.580.
The other 17,299 RH hours include 1,329 in short runs, 15,481 farther
inside long gaps and 489 in a censored run at one station. H13 and
H12 matched throughout those groups. The split uses observed moisture
availability, including pre-existing gaps. Nominal mask size is used only for diagnostics.

## Did the blend introduce jumps?

For each pair we subtracted the observed signed hourly change from
the predicted change, then took the absolute error. Transition pairs
are consecutive hidden reports where the H9 weight changes. Boundary
pairs join a hidden hour to a visible observation. Each comparison
uses the same pairs for every model. The two right columns give the
pooled 95th percentile of the absolute hourly change.

| Quantity and location | Pairs | H11 MAE | H12 MAE | H13 MAE | Observed P95 | H13 P95 |
|---|---:|---:|---:|---:|---:|---:|
| RH transition | 1,498 | 4.455 | 4.893 | 4.649 | 12.00 | 11.46 |
| RH boundary | 1,358 | 4.074 | 4.681 | 4.074 | 13.15 | 12.86 |
| Td transition | 1,492 | 0.825 | 0.821 | 0.819 | 2.00 | 1.77 |
| Td boundary | 1,356 | 0.855 | 0.904 | 0.855 | 2.00 | 2.40 |

The [station results](artifacts/changes.csv) show lower RH change error
at 15 of 18 stations inside the blend and all 18 at the boundary versus
H12. H13 slightly damped the upper tail of RH changes in the blend.
For Td, the equal-station transition gain was only 0.0015 °C. Weighting
every pair equally reversed it, from 0.824 to 0.832 °C. Large Td changes
at observed boundaries remained too frequent or too large, with P95
above the observed 2.00 °C even after falling from 2.76 to 2.40 °C.
See the [full continuity table](artifacts/continuity.csv).

## Other stations and grid coverage

At the 30 returning continental sites, H13 lowered outage RH MAE
from 6.112 to 6.027 versus H12, with 25 wins. Across all 48 continental
sites without PRISM, H13 scored 6.097 versus 6.079 for H11 and 6.199
for H12. With PRISM, all three policies used H9 with T14 and matched
exactly at 5.484 RH points and 1.023 °C Td MAE.

The supplemental 13 Alaska and three Hawaii stations had no PRISM.
H13 improved RH versus H12 at 14 sites (7.368 to 7.209 points) and Td
at 12 sites (1.333 to 1.313 °C). Td transition error increased from
0.815 to 0.851 °C. All 16 are returning development sites. Fourteen
previously served as donors. The normal-coverage improvement across
64 sites (5.955 to 5.915 RH points) comes solely from this group.

The 18 new targets exhaust eligible first-time continental stations
in this window. Shared weather and donors limit interpretation of
station bootstrap intervals. These are retrospective estimates.
Grids may incorporate withheld reports and both ends of a gap may
inform predictions. Partial PRISM outages and naturally missing
values without observed truth remain untested. Retire the scored
windows. A practical next validation would simulate partial grid
outages on separate dates, including the change in air estimates
where coverage resumes.

## Timing and verification

The [timing record](artifacts/timing.csv) covers simultaneous Rust
prediction for all six methods on 64 sites. Median humidity time over
three ten-worker runs was 2.823 seconds with normal coverage and 2.826
seconds with PRISM withheld. Air added 1.684 and 2.823 seconds. With
one worker the humidity stage took 10.370 and 10.400 seconds. Timings
exclude downloads, staging, compilation and scoring.

Independent reviewer `humidity_review` checked the frozen protocol and
819,440 routing decisions, reproduced 175 paired summaries and 70
intervals, reconciled 180 duration partitions and checked continuity
against 2,688 station rows. The public summaries lack individual
changes for a separate calculation of the pooled percentiles.

Review found that summation order created spurious wins for H6 and
H10 versus identical H12 paths in four RH transition rows. The
[reporting step](../../../research/ghcn-rs/h13/report.sql) now counts
wins and ties at the published nine-decimal station precision. It
restored ties at all 48 continental sites and all 30 returning sites
for those comparisons. The reviewer verified all 96 corrected table
rows. All MAEs, percentiles, H13 rankings and decision criteria stayed fixed.

As a separate local check, I sorted each set of observed and predicted
absolute changes and interpolated between the two order statistics at
zero-based rank 0.95 × (n − 1). All 192 values matched at the published
precision. The answer digest matched the locked run.

Root formatting, Clippy and tests passed (256 passed, 10 ignored).
The research crate passed formatting, release Clippy and 62 tests.
The bound trial passed Clippy and 20 tests. The [offline replay](../../../research/ghcn-rs/README.md#h13-validation)
rebuilt the masked inputs and Rust tools, reproduced the forecast
hashes and matched the locked scores. Applying the reporting step to
the replay reproduced every published table byte for byte.
