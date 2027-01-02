# Reconstructing wet spells from hourly weather and gap boundaries

2026-12-28 · Evidence mode Ran · [Replay](../../../../research/ghcn-rs/README.md#conditional-storms)

**Nearby weather helped across gap lengths. Knowing the wet or dry state
at the edges helped mainly in short gaps.** In the 50-site development
window, the model with both sources of information estimated 4,861.57 mm
against 4,869 mm measured across the hidden hours. At the primary 0.5
cutoff it still missed 833 of 1,205 complete wet spells. Keep this as a
probability and volume control. No method here meets the goals for
observed CLIGEN forcing.

## Data and controls

The [preflight](regional-preflight.txt) and [fixture](preflight.json)
cover 50 development precipitation records inside their measured spans.
The common interval is 2019-01-01 08:00 through 2022-01-01 08:00 UTC,
end exclusive, including leap day. Of 1,315,200 station-hours, 1,241,441
are visible, 57,553 are hidden accepted observations (3,745 wet), and
16,206 are natural gaps. Both experiments predicted all 73,759 missing
keys. The scorer excludes natural gaps. None of the fits have access to
the private answers.

We used the [annual gauge network](window-results.md) and the same
50 nearest ERA5 cells from ECMWF via Open-Meteo, aligned from hour end
to hour start. The [requests](window-requests.txt) and normalized
checksums are unchanged. No synthetic neighbor observation enters the
fit. The gauges qualify by whole UTC year before masking. The earlier
[regional study](regional-development.md) uses a different gauge screen.
Its ERA5-only event and hourly scores reproduce exactly.

The [plan](storm-plan.json) fixes four logistic models. At each site
we fit on visible consecutive target pairs in the window. Positive
precipitation means wet. Each slope has a unit ridge penalty. The
intercept is unpenalized. Wet amounts use the same visible positive
observations grouped by ERA5 intensity and gauge intensity, with
eight pseudo-observations at each level of pooling. Expected mm equal
wet probability times fitted wet amount.

- **Local** uses current ERA5 amount and occurrence plus the annual
  network's weighted amount, wet fraction and availability.
- **Context** adds the same predictors one hour before and after the
  current hour, repeating the endpoint weather at either window edge.
- **Free** includes the preceding target state in the transition fit,
  then averages over previous states without conditioning on observed
  target states during the prediction pass.
- **Bridge** uses those same transition coefficients and conditions on
  visible wet and dry states in both directions. Missing states remain
  unknown. The two chains start with the site's visible wet frequency.

## Hourly accuracy and storm timing

[Hourly scores](storm-score.csv) pool station-hours. [Events](storm-events.csv)
use contiguous scored runs and the [regional censoring rules](regional-events-plan.json).
A complete wet spell has a dry hour on both sides within the scored
sequence. A miss has no overlap with any predicted wet hour. A false
spell has no overlap with any observed wet hour. This allows splits,
merges and overlaps with censored spells. Time errors use only unique
overlaps of two complete spells.

| Estimate | Precision | Recall | Brier | MAE mm | RMSE mm | Missed spells | False spells |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ERA5 | 38.83% | 78.61% | 0.09450 | 0.1001 | 0.6012 | 414 | 769 |
| Local | 73.96% | 47.32% | 0.03466 | 0.0953 | 0.5426 | 812 | 155 |
| Context | 74.93% | 51.00% | 0.03295 | 0.0918 | 0.5374 | 820 | 78 |
| Free | 75.03% | 51.19% | 0.03290 | 0.0911 | 0.5390 | 836 | 43 |
| Bridge | 75.19% | 51.72% | 0.03264 | 0.0909 | 0.5383 | 833 | 45 |
| Bridge at ⅓ | 65.45% | 62.72% | 0.03264 | 0.0909 | 0.5383 | 703 | 85 |

Bridge at 0.5 detected 1,937 wet hours with 639 false alarms. At the
prespecified ⅓ diagnostic cutoff it gained 412 hits and 601 false alarms.
The [cutoff sweep](storm-thresholds.csv) leaves the probabilities and
expected amounts fixed. The bridge onset and duration MAEs were 1.12 h
and 1.66 h for 175 unique pairs. At ⅓ they were 1.12 h and 2.02 h for
173 pairs. Different matches prevent ranking methods on these MAEs.

[Paired by station](storm-pairs.csv), bridge reduced Brier error at
40 of 50 sites versus local, 33 versus free and 46 versus the earlier
[scaled annual gauges](window-fifty.csv). Equal-site mean MAE fell
from 0.09950 mm for scaled gauges to 0.09175 mm for bridge. Absolute
station volume error averaged 19.27 vs 27.56 mm, but absolute station
p99 error rose to 0.672 from 0.630 mm.

| [Mask hours](storm-blocks.csv) | Scored hours | Wet hours | Free hits | Bridge hits | Free false wet | Bridge false wet |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 893 | 68 | 33 | 41 | 18 | 17 |
| 6 | 2,775 | 199 | 128 | 133 | 32 | 29 |
| 24 | 8,089 | 642 | 362 | 367 | 96 | 100 |
| 168 | 19,762 | 1,310 | 721 | 722 | 264 | 264 |
| 720 | 26,034 | 1,526 | 673 | 674 | 228 | 229 |

The two longest durations account for 45,796 scored hours. Conditioning
on the boundaries gained just two wet hits there. The short-gap gain
alone cannot solve the long-outage problem.

## Conditional samples

The [second experiment](storm-draws-plan.json) generated 32 reproducible
sequences per site. After forward filtering, each member samples backward
given the next state. Visible states reset the path. On sampled wet hours
we draw positive intensities from visible observations with the same
pooling weights as the analytic estimate. This reproduces the conditional
mean in expectation. Conditional on weather and states, amounts are
sampled independently. There is no daily water balance constraint.

| Quantity | Observed | Bridge | Median draw | Range across 32 draws |
| --- | ---: | ---: | ---: | ---: |
| Total mm | 4,869 | 4,861.57 | 4,853.7 | 4,439.5–5,314.8 |
| All-hour p99 mm | 2.20 | 1.61 | 2.00 | 1.90–2.20 |
| p99 on observed wet hours, mm | 9.70 | 4.58 | 8.60 | 7.20–9.80 |
| Peak 1 h mm | 51.6 | 9.96 | 43.75 | 28.3–66.0 |
| Peak 6 h mm | 95.0 | 33.34 | 69.45 | 45.8–101.2 |
| Peak 24 h mm | 118.7 | 74.86 | 93.85 | 78.0–169.4 |
| Complete spells | 1,205 | 296 | 1,177.5 | 1,124–1,226 |
| Missed spells | — | 833 | 736.5 | 715–761 |
| False spells | — | 45 | 743.5 | 678–795 |

[Member scores](storm-draws-score.csv), [event diagnostics](storm-draws-events.csv)
and [spread](storm-spread.csv) show why realistic spell counts alone
are insufficient. A median draw had 0.796 mm RMSE, 51.5% precision and
50.0% recall. The sampled extremes need not occur at the right station
or time. Member Brier values measure binary disagreement. The ensemble
wet fraction had Brier 0.03368 and its mean amount totaled 4,867.19 mm.
Use the analytic probabilities for evaluating occurrence. These ranges
describe model variability and exclude parameter and input uncertainty.

## Reproduction and limits

The [timings](storm-timing.csv) include process startup, sandboxed
prediction and hourly scoring with an Apple M4 and 10 Rayon workers.
Median wall time over five cached runs after trial zero was 0.431 s
for the five analytic outputs and 0.504 s for the 32 draws. These times
exclude compilation, staging, auxiliary diagnostics and replay comparisons.
One and ten workers reproduced both forecast manifests and every report.
The three older annual runs also reproduced exactly. The [source pins](storm-implementation.sha256)
cover this extension. Earlier annual source pins describe revision
`0a244c0`. The storm experiment shares that fixture.

These are retrospective development tests. The same masks informed
multiple hypotheses. Future weather and visible observations after an
outage help reconstruct it. Whole-year eligibility, historic station
aliases, reporting changes and potential station exposure in ERA5 limit
interpretation. No reserved evaluation, external comparison, production
forcing or station parameter generation occurred.

Independent reviewer `annual_review` checked tracked code, plans and
aggregate evidence. At `b17b04d` and `c9e3749` the reviewer checked mask
isolation, transition fitting and smoothing, all 306 rows each of hourly
and event scores, 30 block and 459 threshold rows. At `d54b497` and
`b282afb` the reviewer checked conditional sampling, member accounting
and the ensemble mean. At `49f3d90` the reviewer reproduced the 24 paired
summaries and all 18 spread metrics. No blocking findings. The author
verified live replay and forecast digests. Root and research formatting,
Clippy with warnings denied and tests passed, including exact enumeration
of small wet/dry chains. Research validation used the locked release build.
