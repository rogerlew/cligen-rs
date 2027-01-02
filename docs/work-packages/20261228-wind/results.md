# W0–W3 wind results

**W2 led on hourly speed and vector error. Keep W2 as the research
baseline. Hold spatial promotion.** Removing an entire drainage region
left a 0.9667% vector RMSE improvement over ERA5, below the preregistered
1% minimum. W3 reduced signed bias but did not improve mean errors.
Keep the production wind path unchanged.

## Controlled comparisons

[Protocol](package.md) · [All scores](artifacts/summary.csv) ·
[Regional bootstrap](artifacts/contrasts.csv) · [Support](artifacts/support.csv)

Station-balanced mean absolute speed error, m/s. Each cell averages
station MAEs, so long records do not dominate.

| Test | Hours | W0 ERA5 | W1 triangulation | W2 departures | W3 terrain |
|---|---:|---:|---:|---:|---:|
| G. Joint outages | 432,541 | 1.364 | 1.471 | **1.245** | 1.245 |
| S. Entire sites | 4,110,273 | 1.354 | 1.485 | **1.241** | 1.243 |
| B. Entire HUC2 regions | 4,110,273 | 1.354 | 1.697 | **1.321** | 1.321 |

S and B score the same reference hours with different donors. G is
a subset. In G the W3 minus W2 difference was +0.00007 m/s, in B it
was +0.00025 m/s. Neither is meaningful evidence of terrain skill.

| W2 vs W0 | Stations improved on speed | Speed MAE reduction | W2 − W0, m/s (95% interval) | Vector RMSE, W0 → W2 | Direction MAE, W0 → W2 |
|---|---:|---:|---:|---:|---:|
| G | 159/169 | 8.7% | −0.119 [−0.152, −0.076] | 2.405 → 2.291 | 20.85° → 19.84° |
| S | 161/169 | 8.3% | −0.112 [−0.141, −0.076] | 2.392 → 2.279 | 20.63° → 19.63° |
| B | 138/169 | 2.4% | −0.033 [−0.041, −0.018] | 2.392 → 2.369 | 20.63° → 20.49° |

Use 2,000 paired resamples of 16 HUC2 regions with replacement, retaining
station weighting. These percentile intervals describe this panel, with
limited geographic replication. For vector RMSE use the estimated scalar
speed along the estimated bearing, with zero vector for an abstention,
then average station RMSEs. Folded angular errors use observed speeds
≥2 m/s and an issued bearing. W2 issued over 99.95% in all three tests.

### What matters in practice

- **Short outages.** For a scheduled one-hour outage, interpolation
  between adjacent available observations gave 0.866 m/s MAE versus
  W2's 1.262. For six hours it gave 1.186 versus 1.279 but worse vector
  RMSE. At 24 hours W2 led 1.262 to 1.879. Test the short-gap decision
  separately before adding a switch. The [duration table](artifacts/outages.csv)
  describes scheduled widths. Natural and pre-existing masked gaps remain.
  Of 2,535 scheduled blocks, 101 had no scorable observations. [Counts](artifacts/gap-counts.csv)
  cover all 169 stations at every width.
- **Regional extrapolation.** W1 can use a full triangle in 2,612,655
  station-test hours but only 895,584 basin-test hours. It uses up to
  three neighbors when the static triangle fails. No available donor
  within 450 km leaves W1 and W2 at W0 for 505,175 basin hours.
  Thus W1 is a practical interpolation policy including fallback.
- **Calms and extremes.** In S the observed calm frequency was 7.65%.
  W2 predicted speed below 0.5 m/s only 0.76% of the time. On each
  station's upper decile of observed speeds W2 underestimated speed by
  1.83 m/s and W3 by 1.77. These are serious distributional limitations
  for wind-driven applications even when overall MAE improves.
- **Terrain.** Just six sites had absolute 1 km topographic position
  above 20 m. The fitted partial shelter coefficient was positive in
  every fold. Do not interpret this as a physical speed-up behind ridges.
  Airports give weak evidence for mountain exposure. Seek measured pairs
  on ridges and in sheltered terrain before further downscaling claims.
  No wind-direction rotation or canopy model was tested.

## Evidence boundaries

These are development tests on newly hidden visible data from 2019–2021,
conditional on ERA5 and the wind reporting screen. The old artificial gaps
remain unavailable. No reserved answers were opened. Training omits all
target hours in each spatial fold. Target coordinates, availability bounds
and external fields remain known. Regional folds use USGS WBD HUC2
polygons simplified at 0.001° and a station point join. Watershed
boundaries are a spatial stress test and can cross meteorological regimes.
Duplicate reports beyond the ID and proximity checks may exist. No
historical transfer, SNOTEL skill, 10 m instrument equivalence, individual
hillslope accuracy, single-channel loss or complete daily CLI export is
claimed. The experiment uses paired aviation reports and explicit calms.
The 1980–2025 archive and future 1996–2025 parameter period are unchanged.

## Performance and verification

The ten-worker Rust release run completed all 22 sandbox prediction
jobs in 20.12 s on the development Mac, including input checks, process
startup, writing and hashing 507 forecast files. Scoring took 4.74 s.
The offline replay took 19.93 s for prediction and 4.75 s for scoring.
These times exclude retrieval, building, initial terrain sampling and
fixture generation. Summing [internal timings](artifacts/timings.csv)
gives 12.03 s in the binary including 7.04 s reading inputs and 1.77 s
fitting and preparing terrain-adjusted fields. Worker durations overlap.
W3's worker column excludes terrain preparation. No independent 2×
performance pass is inferred. A one-worker repeat of the gap task
produced byte-identical Parquet.

Both Rust workspaces passed fmt, Clippy with warnings denied and tests.
The six wind tests cover Gregorian boundaries, north wrap, cancellation,
terrain continuity, donor exclusion, interpolation and missing support.
The offline replay reproduced all input and forecast hashes and the
five aggregate tables. Large files stay in ignored `raw/`.

Independent review by `wind_review` on 664c9f6 plus the wind working
tree found no outstanding numerical or leakage blockers. The reviewer
verified that all 22 training files excluded forbidden keys and reproduced
W2 speed MAE and Cartesian vector RMSE. Fixed a preliminary roster leap-day
counter that started at 08Z instead of 00Z. The reviewer verified the
corrected output. The main stage and score windows were unchanged.
The source alias check now rejects collisions. The timing, incomplete
blocks and terrain interpretation concerns are reflected above.
