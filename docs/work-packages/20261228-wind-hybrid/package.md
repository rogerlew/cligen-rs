# W4 and W5 for joint wind outages

Development follow-up to [W0–W3](../20261228-wind/results.md), starting
from ee62438 on feat/ghcn. No production or spatial promotion. Evaluate
retrospective interior station gaps only, on a fresh schedule.

## Plan before prediction

Keep the previous artificial outages hidden. Use only the old G fold
training Parquet. Under ghcnh_utc_hour_v1 the Gregorian UTC pilot is
[341888,368192) since 1980-01-01, with 26,304 hours per full axis
and February 29, 2020 at [352056,352080). Require 169 sites, 3,677,732
visible pairs including 280,687 calms and 3,566 leap-day pairs before
additional masking. No assumed month, year or day completeness. Preserve
station support. Hide measurements together for both components. Schedule
48 one-hour, 24 six-hour, 6 one-day, 2 one-week and 1 thirty-day
blocks per site and pilot year, subject to availability. Use deterministic
hash ordering independent of values with separation between blocks. Score
all usable hours inside new blocks, including partial blocks. Preserve the
old masks even in donor inputs. These sites and dates have informed prior
development. New blocks provide a comparison, not independent confirmation.

- W2 and TIME reproduce the existing residual and temporal controls
  on the new masked network. No reuse of old predictions.
- W4 blends linearly interpolated speed and horizontal components
  with W2. For g consecutive missing hours bracketed by measurements,
  weight TIME by 2/(g+1) for g ≤ 6, otherwise zero. A single missing
  hour uses the two endpoints. Use the actual missing run after all
  masking, without access to nominal outage widths.
- W5 applies a station empirical quantile map to W2 speed before the
  W4 blend. Pair each visible training observation with its contemporaneous
  W2 estimate from other sites, then independently sort those two samples.
  Evaluate the midrank of a new W2 speed in the modeled sample and take
  the corresponding observed order statistic, clipped at sample endpoints.
  Calibrate only with at least 720 pairs. Scale components together to
  preserve orientation and relative coherence, emit a zero vector at calm
  and never reverse an ambiguous wind. Keep observed endpoints intact.

Primary endpoints are station-balanced speed MAE and vector RMSE over
scheduled 1 and 6 h outages pooled, and over all widths. Require W4 to
improve both short-gap metrics over W2 with a paired 95% HUC2 bootstrap
interval below zero for speed, without worsening either overall metric.
Compare W5 with W4. Require reduced mean absolute station calm-rate
error and absolute upper-decile conditional bias, no increase in calm
classification error, at most 1% worse overall speed MAE or vector
RMSE and at most one percentage point less bearing coverage. A closer
marginal distribution alone is insufficient. Show direction MAE for
observations ≥2 m/s, calm hits and false alarms and separate results
by nominal duration. Preserve all predictions for audit. No changes to
grades, the prior benchmark or the reserved set.

## Preflight

[Coverage](artifacts/coverage.csv) on the new schedule includes
652,915 scorable hours at 169 sites, 49,331 calm and 790 on leap day.
All 845 site-by-width groups have truth. Training contains 3,024,817
visible pairs. Require 1,416,086 predictions across all interior missing
hours. This includes previously unavailable hours that will never be
scored. Use the scorer's reference p90 from the old G training records.
Only the fresh holdout values enter the error totals.

## Bounded correction after the first scores

The original W5 failed both the bearing coverage and calm classification
checks. Keep its scores. Evaluate one correction, W5G, in a second
development pass before considering calibrated speeds. Lock the same
W5 criteria against W4. Use W4 when W5 would remove an existing W4
calm. For newly introduced calms require a strict majority of observed
calms among at least 50 visible training observations at this station in
the same 0.5 m/s W2 speed bin as the forecast. Otherwise retain W4.
This deliberately tests a classification safeguard without a new fitted
weather model. No acceptance based on frequency alone.

The second schedule uses different salted hashes, retains the prior G
exclusions and draws only from the 3,024,817 remaining training pairs,
231,356 calm and 2,776 on leap day. First-pass holdouts remain missing
throughout this second pass. Scheduled windows may span those holes.
Check no truth overlap before scoring. This is a second development
comparison on familiar stations.

Second preflight requires 2,498,736 training pairs, 1,942,167 interior
predictions, 526,081 test hours with 40,343 calms, 511 leap-day cases
and 73,744 test hours in the two short schedules. See [coverage](artifacts/guard/coverage.csv).

## Reproduce

[Results](results.md) · [Rust implementation](../../../research/ghcn-rs/src/bin/ghcn-wind/hybrid.rs) ·
[Scorer](../../../research/ghcn-rs/wind/hybrid/score.sql)

Use the existing [W0–W3 staging directory](../20261228-wind/package.md#implementation-and-replay)
on macOS. Run from the repository root with a fresh destination. Supply
the upstream directory as the optional second argument if it differs
from the default. No network acquisition or prior predictions are needed.

```sh
bash research/ghcn-rs/wind/hybrid/replay.sh \
  docs/work-packages/20261228-wind-hybrid/raw/new-run
```

The visible-only predictor reads external fields and the training
Parquet inside the existing sandbox. The scorer checks the complete
interior key set, run lengths, fit counts and invariants separately.
The replay verifies hashes and compares scores under the pinned masks.
Only aggregate evidence and checksums belong in git.
