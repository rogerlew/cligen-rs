# H12 humidity gap duration

**H12 passed the primary test against H10. H11 still had the lowest
hourly RH error during a continental PRISM outage.** A useful
indicator of where H9 helped was proximity to observed moisture. H12
uses H9 only for short gaps when PRISM is absent. It therefore misses
some of the benefit near the ends of longer gaps.

Keep H11 as the comparison to beat for hourly RH and H12 for dew point
and daily forcing. A useful next test would apply H9 near a visible
boundary of a bracketed gap and H6 farther inside it, checking for
discontinuities where they meet. This is a hypothesis for new data.
No branch was retuned or promoted to production.

## Frozen comparison

The [design](package.md), [code and inputs](artifacts/implementation.sha256)
and [forecasts](artifacts/forecasts.sha256) were frozen at `cab33ad`
before scoring. H12 uses H9 when PRISM is present. Otherwise it uses
H9 for one to six consecutive missing hours with usable station moisture
at both ends and H6 for longer or unbounded gaps. Each decision selects
one complete state. Observations retain priority. A reported dew point
or one derived from visible air temperature and positive RH can anchor a
gap. Duration is available retrospectively from masked inputs alone.

The 48 new continental test stations contributed 58,032 hidden RH and
58,027 hidden dew-point hours in 2007–2009. Each station contributes
equally to mean absolute error (MAE). During the simulated full-window
outage all methods used T13 air estimates. H10 uses H6 throughout this
experiment. H11 uses H9 throughout, skipping the PRISM correction.

| Continental outage | H10 | H11 | H12 | H12 wins vs H10 | H12 wins vs H11 |
|---|---:|---:|---:|---:|---:|
| Hourly RH, percentage points | 5.7180 | **5.5428** | 5.6326 | 47 | 14 |
| Hourly dew point, °C | 1.0675 | 1.0774 | **1.0542** | 41 | 25 |
| Daily mean RH, percentage points | 1.9289 | 1.9446 | **1.8926** | 42 | 25 |
| Daily mean dew point, °C | 0.3673 | 0.3715 | **0.3611** | 37 | 26 |
| Disagreement on RH ≥ 99% | 3.61% | 3.60% | **3.56%** | 17 | 20 |

H12 reduced hourly RH MAE by 0.0854 points versus H10. The 95%
paired station bootstrap interval for H12 minus H10 was −0.1093 to
−0.0635. Against H11 the difference was +0.0898 (−0.0373 to +0.2096).
Dew-point differences were −0.0134 °C (−0.0203 to −0.0076) versus H10
and −0.0232 °C (−0.0551 to +0.0087) versus H11. The H11 differences
remain uncertain. Daily errors use 4,012 complete RH days and 4,004
complete dew-point days with hidden reports. See the
[paired results](artifacts/summary.csv) for all controls.

## Where H9 helps

The following tables pool hours. The first uses **actual missing runs
in the masked station moisture series**. Short runs are bracketed at
both ends. In longer bracketed runs, an edge hour is within six hours of
the nearer observed anchor. An interior hour is farther away. Censored
runs touch a window boundary and are reported separately.

| Continental outage | RH hours | H6 RH | H9 RH | H6 Td °C | H9 Td °C |
|---|---:|---:|---:|---:|---:|
| Short run | 3,365 | 5.376 | 4.259 | 0.991 | 0.830 |
| Long run, edge | 5,761 | 5.620 | 5.056 | 1.050 | 1.040 |
| Long run, interior | 47,698 | 5.597 | 5.580 | 1.034 | 1.070 |
| Censored | 1,208 | 7.753 | 7.088 | 1.140 | 1.098 |

H9 beat H6 on RH at 47 of 48 stations for short gaps and 44 of 48
for long-gap edges. Its pooled advantage shrank from 1.117 points for
short gaps to 0.564 near longer gaps' ends and 0.017 in their interiors.
H6 also had lower dew-point error in the interior. This pattern is
consistent with H9's adjustment from the observations bordering the
gap. The experiment did not isolate that adjustment from the other
differences between H6 and H9.

The second table uses the **original artificial mask width**, which
the scorer sees after prediction. RH MAEs are in percentage points.
The last column gives H9 for comparison with the regional H6 choice.

| Mask | Continental H10 | Continental H11 | Continental H12 | AK/HI H10 and H11 | AK/HI H12 | AK/HI H9 |
|---|---:|---:|---:|---:|---:|---:|
| 1 h | 4.955 | 3.118 | 3.118 | 6.264 | 3.206 | 3.148 |
| 6 h | 5.517 | 4.641 | 4.641 | 7.964 | 6.584 | 6.584 |
| 24 h | 5.600 | 5.354 | 5.600 | 7.659 | 7.659 | 7.478 |
| 168 h | 5.923 | 5.892 | 5.923 | 7.600 | 7.600 | 7.952 |
| 720 h | 5.478 | 5.396 | 5.478 | 7.795 | 7.795 | 8.667 |

Three one-hour Alaska and Hawaii cases lacked the required short,
bracketed gap in the visible data. This accounts for the difference
between H12 and H9 on those masks. Site composition varies by width.
[Duration diagnostics](artifacts/duration.csv) include sample sizes,
pooled errors, station means and wins within each group.

## How often short gaps matter

The [archive gap inventory](artifacts/natural.csv) counts actual missing
RH reports before artificial masking. In the continental sample 1,494
of 1,917 gaps (77.9%) were bracketed runs of at most six hours. They
accounted for 2,840 of 15,330 missing hours (18.5%). In the test only
3,365 of 58,032 hidden continental RH hours (5.8%) used H12's short-gap
branch without PRISM. The benchmark gives greater weight to long gaps
than these stations' records do. Some real RH gaps still have dew-point
observations and some artificial gaps adjoin natural ones. These
frequencies cannot directly predict operational error.

## Normal coverage and regional limits

With PRISM available the three policies matched at all continental
sites, with RH MAE 5.051 and Td MAE 0.947 °C. H12's change under normal
geographic coverage was confined to 14 Alaska and two Hawaii stations.
All 16 returned from earlier studies on different dates and 14 had
served as donors. These supplemental observations cannot establish
transfer to independent Alaska or Hawaii sites.

On those 16 sites H12 improved RH over H10 and H11 at 15 stations,
from 7.700 to 7.571 points on average. Td error fell from 1.291 to
1.261 °C. Near long-gap boundaries H9 beat H6 by 0.544 RH points,
while H6 beat H9 by 0.578 in the interior. Across all 64 stations
at normal coverage H12 scored 5.681 points versus 5.713 for H10 and
H11. The aggregate includes the supplemental sites.

These retrospective results use surrounding weather reports and grids
that may incorporate withheld observations. Shared donors and spatial
dependence limit the bootstrap interpretation. The two continental
arms use the same stations and labels. We simulated complete PRISM
loss. Partial grid failures remain untested. Retire these station
windows from future humidity confirmation.

## Timing and verification

The [timings](artifacts/timing.csv) measure the simultaneous five-method
comparison on Apple M4. At ten workers, median humidity time over three
runs was 2.591 seconds with normal grids and 2.797 seconds without
PRISM. Air estimation added 1.872 and 2.644 seconds respectively.
Single-worker humidity times were 8.884 and 9.385 seconds. Timings
exclude acquisition, staging, compilation and scoring.

Independent reviewer `humidity_review` checked the lock at `cab33ad`.
All 584,754 routing checks, 100 paired summaries, 40 confidence intervals
and 90 duration partitions reconciled. No unresolved findings. Root,
research and bound trial formatting and Clippy gates passed. Test totals
were 256 passed with 10 ignored in the root suite, 62 passed in research
and 21 passed for the trial. Forecast bytes matched across worker counts.
The [documented replay](../../../research/ghcn-rs/README.md#h12-validation)
rebuilt inputs with cached grids, recompiled both Rust binaries and
matched the forecast hashes, answer digest, routes, natural gap counts,
score summaries and duration tables byte for byte.
