# A0 · Direct half-hour fractions for native station parameters

Base `caec796c` on `feat/ghcn`. Scope is a proposed interface and a
development feasibility check. Leave the generator, station readers,
published grades and all climate archives untouched.

## Design and preflight

Check whether the median rolling 30-minute share of event depth changes
with total depth, how often the share is exactly one, and whether local
month-by-depth estimates have support. Describe the event/day mismatch
before specifying a daily generator target. Use illustrative breakpoints
1, 5, 10, 25 and 50 mm and a diagnostic count of 20. These choices do
not determine a production fit or an eligibility rule.

Use only the 118 USCRN development sites from [I2](../20261229-hourly-peaks-i2/package.md).
Verify the manifest, the UTC interval-start axis from 2019 through the
2022 embargo boundary, event keys, dry margins, paired depth and rolling
maxima. Use fixed local standard time for first and last wet hours.
Expect 31,818 complete warm-proxy events and 591,043 event hours including
margins. No inference of complete months or years from this sample.

Separately count the available depth samples in the [v4 GHCN daily table](../../specifications/SPEC-STATION-CLIMATE.md).
Use the archive's fixed local calendar and full 24-hour days only,
1996–2025. Expect 8,898,006 distinct station dates, 6,178 leap days
and 8,895,961 complete days with precipitation. Test both calendar
boundaries. Keep the no-fill subset separate from all assembled days.
For band assignment round the daily sum to nine decimal places in mm to
remove floating-point noise at exact cut points.
No phase filter here, so counts are upper bounds on available
liquid-day inputs. No hourly day supplies a measured half-hour fraction.

## Results

**Ran** `bash docs/work-packages/20261230-station-alpha/run.sh` from
the repository root with native DuckDB v2.0.1, the [I2 development manifest](../20261229-hourly-peaks-i2/artifacts/paired.sha256)
and the v4 rebuild layout. The [probe](probe.sql) verified all event
counts and recomputed every maximum from six consecutive five-minute
amounts. The calendar and daily missingness checks passed. No reserved
event files or comparator results entered the calculation.

[USCRN events](artifacts/events.csv) are pooled by event, so sites with
more storms carry more weight. Lower edges are inclusive. Measured
median shares fell from 0.5556 at 1–5 mm to 0.1669 at 50 mm and above.
At 10–25 mm, the 10th and 90th percentiles were 0.1257 and 0.8720.
A single typical value would discard substantial variation. Below 1 mm,
6,594 of 9,265 events reached one. Gauge resolution matters at that scale.

Of 31,818 events, 6,571 crossed local midnight, including 739 of 966
events at or above 50 mm. A daily generator needs matched local-day
fractions. A whole storm and the portion falling on one day can differ
in both depth and peak. This sample cannot establish the daily curves.

[GHCN daily support](artifacts/days.csv) covers 2,747,857 wet days.
Only 125 of 12,924 station × calendar-month combinations reached 20
days of at least 50 mm. Requiring zero filled rain hours reduced that to
61. A depth curve needs to share information across sparse cells. The
pooled trend may partly reflect different climates contributing to each
depth band. Test within-site behavior before choosing a curve family.

**Static** review of `sta_parms`, `r5monb`, `alphb`, `dstg` and
`storm_block` informed the [proposed contract](../../specifications/SPEC-STATION-ALPHA.md).
The [earlier sensitivity check](../20261230-ghcn-storm-audit/artifacts/sensitivity.csv)
found a 38.2% decrease in Austin's November MX.5P when omitting
November 2001 from the pre-rebuild record. That example motivates a robustness
test. It does not quantify any improvement from direct fractions.

## Verification

Workspace `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` passed (256 passed, ten ignored). No production code,
active schema, generated climate values or grades changed.

Independent numerical reviewer `expanded_review` checked tree
`df80d546` against `caec796c`. A separate window calculation
reproduced every USCRN aggregate and confirmed all hourly sums and
rolling maxima. The reviewer identified 2,537 GHCN daily sums just
below a depth boundary due to floating-point arithmetic. Rounding
to nine decimals for band selection fixed this in tree `a1c93a98`.
The 50 mm band increased from 41,362 to 41,429 days. Its counts of
station-months reaching 20 samples stayed at 125 and 61.
The reviewer independently reproduced all six corrected rows and
confirmed the fix with no outstanding findings. A full replay reproduced
both artifacts byte for byte.

**EXECUTED-COMPLETE** for the draft and feasibility check. Next, construct
a complete-day fixture with measured subhourly rainfall and evaluate
within-station conditional estimates against the existing generator.
