# R2 stability on independent 2018 storms

**R2 improved the median peak estimate. The distribution result remains
inconclusive.** Keep R2 frozen as a rate candidate and retain I3 for
trajectories. The test gives no reason to fit an extra correction for
extreme events. No change to generation or station parameters.

The [protocol](package.md), [forecast digest](artifacts/forecast.sha256)
and [implementation](freeze.sha256) were locked in `0d02b61` before
opening the test reference for scoring. Evaluation covered 815 heavy
wet pairs across 89 gauges in 36 states. The training records came from
later years and excluded the state of each test gauge and a 150 km
buffer. This is a retrospective test on a fresh year from the same
network. It does not test a new network or an operational forecast.

## Rate accuracy and stability

Each gauge has equal weight. MAE and bias compare the predicted median
with twice the measured maximum rolling half-hour depth in mm/h.
CRPS scores the whole distribution in the same units. The last two
columns count individual errors exceeding 20 mm/h.

| Model | MAE | CRPS | Bias | 90% coverage | Severe low | Severe high |
|---|---:|---:|---:|---:|---:|---:|
| I3 analogs | 4.483 | 3.134 | −0.790 | 87.27% | 17 | 4 |
| R0 rain only | 4.339 | 3.063 | −0.331 | 93.33% | 12 | 5 |
| R2 rain and weather | 4.045 | 2.956 | −0.295 | 89.53% | 8 | 4 |

R2 reduced MAE by **9.77%** against I3 (paired 95% interval +1.62%
to +16.90%) and by 6.76% against R0 (+0.56% to +12.07%). Omitting
one state at a time from the scores left a gain of 8.25% to 11.59%
over I3. R2 had a smaller absolute error than I3 on 441 of 815 events.

The primary CRPS gain of **5.71%** against I3 cleared the 5% point
criterion. The interval of −1.24% to +13.11% includes zero, so the
prespecified decision rule did not pass. Fourteen-day blocks gave the
same decision (−1.79% to +13.72%). CRPS improved 3.50% against R0,
also uncertain. With storms weighted equally R2 reduced CRPS from
3.403 to 3.113 mm/h. The paired intervals resample gauges and common
UTC time blocks within this year. They do not capture variation across
years or refitting.

Among 447 peaks above 28 mm/h at 75 gauges, equal-site bias improved
from −2.34 to −1.73 mm/h against I3. Exceedance Brier fell from
0.07475 to 0.07408. R2 removed nine severe underestimates and added
none. It removed one severe overestimate and introduced one. These
small counts do not establish tail stability beyond this sample.

[Scores](artifacts/metrics.csv) · [Paired intervals](artifacts/intervals.csv) ·
[State omissions](artifacts/omissions.csv) · [Error transitions](artifacts/errors.csv)

## Data and replay

Of 117 NOAA files, the [inventory](artifacts/inventory.csv) accounts
for 12,015,371 observed, 65,664 absent and 218,005 missing five-minute
precipitation slots. The 1,001,280 complete rain hours and 993,709
complete temperature and humidity hours have separate masks.
Local weather passed all anchors for 801 qualifying storms. R2 returned
the identical R0 distribution for the other 14. Forecast keys use WBAN
in the upper 32 bits and 70,000 plus the padded 2018 start hour in the
lower bits. Actual time separation is enforced by stopping at hour
8,592 before constructing keys.

From the repository root with the
[verified development cache](../20261229-storm-continuity/package.md#replay-and-provenance)
in place, run

```sh
bash research/ghcn-rs/intensity/validation/replay.sh
```

Set `CONTINUITY_RUN` to an absolute cache path if needed. This run
verifies the frozen source and training fixtures, fetches any missing
[NOAA annual files](https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/2018/)
and checks the [compressed file hashes](artifacts/sources.sha256).
It checks the original development scores, prepares separate hourly
and five-minute Parquet files and supplies only hourly test inputs to
the prediction process. It verifies the same hashes under serial and
parallel prediction before running the scorer. Generated data and
sidecars stay under ignored `raw/`. A cached replay took 4.44 seconds.
Use the source revision of this report for a historical replay. The
2018 test has now been used.

## Review and disposition

Independent reviewer `continuity_review` checked the implementation
against `3e74d78` before scoring and reviewed the locked `0d02b61`
outputs afterward. The reviewer identified a parser edge case with
negative hours. The author added the lower bound and a regression
test before freezing. The reviewer confirmed the fix and independently
reproduced the 815 hourly vectors, 2,445 scores, six metric rows and
eight bootstrap intervals. No blockers. The author reproduced the
development predictions and completed the serial and parallel replay.
Formatting, Clippy with warnings denied and tests passed in the root
and research workspaces. **EXECUTED-COMPLETE. Hold promotion.**
