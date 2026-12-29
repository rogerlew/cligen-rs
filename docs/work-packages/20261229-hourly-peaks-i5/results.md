# I5 · ERA5 did not improve reconstruction enough to replace I3

**Keep the I3 rainfall-only multiple-pulse model.** On 31,818 development
storms at 118 USCRN sites, the joint model increased equal-site CRPS
for the rolling 30-minute peak from 0.58507 to 0.59518 mm/h. Lower is
better. Column moisture had the largest positive point estimate, 0.40%.
It missed the [5% requirement](../20261229-hourly-peaks-i2/artifacts/evaluation.md)
and worsened both tail checks.

## What changed

The [experiment](package.md) changed the probabilities of I3's 64
donors, keeping hourly rain, folds, exclusions and 256 random draws
fixed. Gain is 100 × (1 − model CRPS / I3 CRPS). Intervals use 2,000
paired resamples of sites and shared seven-day time blocks.

| Weighting | CRPS (mm/h) | Gain | 95% interval for gain |
|---|---:|---:|---:|
| Rain only (I3) | 0.58507 | — | — |
| Instability | 0.58469 | +0.07% | −0.28 to +0.39% |
| Column moisture | 0.58270 | +0.40% | −0.10 to +0.92% |
| Ascent | 0.59140 | −1.08% | −1.77 to −0.42% |
| Wind motion | 0.58525 | −0.03% | −0.44 to +0.43% |
| Joint, uniform on eligible donors | 0.58527 | −0.03% | −0.25 to +0.17% |
| **Joint, weighted** | **0.59518** | **−1.73%** | **−2.66 to −0.82%** |
| Earlier joint, uniform | 0.58521 | −0.02% | −0.24 to +0.18% |
| Earlier joint, weighted | 0.59028 | −0.89% | −1.69 to −0.14% |
| Terrain, uniform (exploratory) | 0.58545 | −0.07% | −0.27 to +0.14% |
| Terrain, weighted (exploratory) | 0.58575 | −0.12% | −0.43 to +0.18% |

**Most of the joint loss came from weighting.** The uniform control
discarded the same donors. Relative to that control, the joint model
lost 1.69% (95% interval for gain −2.60 to −0.80%). Mean effective donor
count fell from 59.0 to 24.8 on active storms. Its minimum was 1.33,
even though at least 48 donors were available. The 32-donor rule counts
available observations before weighting. These results suggest that
matching all four groups concentrated probability too strongly for this
sample. They cannot separate that mechanism from errors in the proxies.

Pooled CRPS went from 0.65507 to 0.66682 mm/h for joint and 0.65183
for moisture. With fourteen-day blocks, site gain intervals were
−2.63 to −0.84% and −0.12 to +0.90%, respectively. Dropping one of
36 states at a time gave −1.84 to −1.58% and +0.33 to +0.52%.
[State results](artifacts/states.csv), [point estimates](artifacts/gain.csv)
and [intervals](artifacts/bootstrap.csv) record the comparisons
to six or seven decimal places.

## What the mean score misses

- Across 1,588 observed peaks above 28 mm/h at 89 sites, mean site
  tail bias moved from −1.761 mm/h to −1.694 for joint and −1.823 for
  moisture. Site Brier scores over all events were 0.006942, 0.006926
  and 0.006958, respectively. Joint brought 90% coverage from 92.73%
  to 91.09% but increased timing error from 32.08 to 33.14 minutes.
- For 3,097 storms with a fixed-hour maximum of at least 10 mm, joint
  increased site CRPS from 2.559 to 2.628 mm/h. Moisture gave 2.563.
- In the 3,720 storms whose observed rolling peak rate exceeded twice
  the maximum fixed-hour rate, joint barely changed site CRPS (1.548
  to 1.549 mm/h). Coverage fell from 77.23% to 73.04%. This subset
  depends on the hidden outcome and cannot be used to switch models.

## Scope and limitations

All 688,648 site-times were complete. The 118 sites mapped to 111
[grid centers](artifacts/cells.csv), a median 54.37 km away and up
to 97.78 km. The [pressure screen](artifacts/inventory.csv) left
29,646 storms at 104 sites for joint. All 2,172 remaining storms used
I3. The earlier clock used 29,675 storms and missed one analysis before
the start of the time axis. No active query lacked 32 eligible donors.

These six-hourly, 1.5° fields describe regional conditions. Total Totals
substitutes for unavailable CAPE. The earlier clock ends the assimilation
window before rain begins but also changes the reference time. ERA5
can incorporate precipitation information indirectly. Individual gauge
reuse is unresolved. This test cannot rule out useful physics at finer
resolution or through a different model. See the [source audit](package.md#data-and-assimilation-audit-before-fitting).

The separate terrain test followed the atmospheric results. One station
lacked a valid DEM offset. With pressure screening, 29,258 storms at
103 sites used terrain and 2,560 fell back to I3. Its gain against the
matched control was −0.05% (−0.30 to +0.20%). The `eligible` and
`fallback` segments in [metrics](artifacts/metrics.csv) use the primary
joint mask for all models. See [support](artifacts/support.csv) for
each model's own counts.

## Verification and review

A cached [replay](package.md#replay-and-provenance) produced identical
files with ten Rayon workers and with one. The Rust ERA5 conversion,
five prediction pairs and five scoring runs including the bootstrap
took 18.616 s combined on ten workers and 38.681 s serially. Times
exclude downloads, builds, DEM sampling, SQL audits and withdrawal tests.
Other tests ran concurrently. Each pair includes both arms.

Every arm reproduced the pinned I3 control scores. With all atmospheric
features withdrawn, both joint forecasts matched I3 for every event,
all 256 draw summaries and the first full trajectory. Natural fallbacks
matched as well. A deliberately mismatched scoring group was rejected.
I3 replay reproduced the baseline hashes. Formatting, Clippy with warnings
denied and tests passed in the root and research workspaces.

Independent reviewer `era_review` checked the I5 changes against
`aeda3c3`, including the exploratory extension. The initial review
identified unchecked source metadata, possible prediction mislabeling
and the direction of the paired contrast. Fetch now verifies metadata
and axes before extraction. Scoring requires the requested arm columns
and replay verifies I3 hashes. Controls precede weighted models so that
the third contrast reports weighted gain over its control. The reviewer
confirmed all fixes, reproduced joint, moisture and terrain gains from
state summaries and found no blockers. The reviewer checked code and
tracked evidence. The author ran the replays.

**EXECUTED-COMPLETE for development.** Reserve the independent panels
until the I3 prediction and scoring protocol is locked. Evaluate
WEPP-Forest replay and station statistics separately. This package
changes neither generation nor the external Fullhart adjustment.
