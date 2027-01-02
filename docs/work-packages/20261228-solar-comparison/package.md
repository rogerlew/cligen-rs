# Blind daily solar comparison

Base 25ec26d on feat/ghcn. Reuse only the frozen 2019–2021 solar
development targets. Keep the 2015–2017 independent validation retired.
Apply the [dispatch boundary](../20261228-ghcnh-imputation/benchmark-dispatch.md)
with a single solar-energy field. Use both MICE and PHIGI if their public
interfaces support solar imputation.

Before dispatch, require the exact 1,008 complete hidden days at 27
stations from the [solar experiment](../20261228-solar/results.md).
Use all 24 accepted hidden hours per fixed local day. Sum the
pre-existing hourly S2 means times 0.0036 to MJ/m². A masked or missing
solar hour blanks the entire day's external input. Never expose
grid solar, answers, aliases or candidate output. External station
metadata and daily ERA5 temperature extrema, mean dew point, rain,
wind speed and direction supply auxiliary predictors. S2 sees hourly
ERA5 shortwave and surrounding station radiation. Compare systems.
Report pooled daily prediction minus truth bias, MAE and RMSE. Require
the full 1,096-date calendar per station, all target values and at
least 98% visible agreement within 0.1 MJ/m² per station. No tuning.

Use fresh, isolated agents for each method's synthetic check and every
real attempt. Pin the runtime, scorer, requests, cases and invocation
before launch. Limit concurrency to ten with a 300 s station timeout.
Only accept authenticated aggregates or closed failure codes.

## Retry after the first two MICE attempts

The first attempt failed before scoring. The second reached scoring
and the output did not pass. Preserve both failure receipts. Bind
the next request to the same acceptance rules. The scorer classifies
failures privately using fixed codes. After a scoring attempt,
input_invalid means visible alignment, run_failed means incomplete
target coverage, output_invalid means a malformed calendar, file or
value, and scoring_failed indicates another scoring error. Do not
forward any private diagnostics. Require the same exact keys.

## Supplemental input check

After the unchanged MICE input failed visible agreement, try one
separate stress test using the same registered second invocation.
Some visible stations have many near-zero days and Darrington has
unusually high daily totals. No rejected external values were reviewed.
Withhold visible solar outside the interior interval [1,30] MJ/m²/day
from the external inputs. These round cutoffs define a sensitivity
experiment, not physical validity or a recommended sensor screen.
Leave the candidate, truth, all 1,008 keys and scorer acceptance rules
fixed. Label the different input access explicitly. Never substitute
this test for the full visible-input result.

## Final stratified diagnostic

A fresh synthetic check covered high latitude and variable daylight.
Its real invocation failed before scoring. The 27-site comparison
remains unmeasured. Keep the original, unmodified data and strict
per-station checks. Split into two disjoint registered cohorts using
only public station geography and the original development sensitivity
flag for Darrington. Use 20 contiguous U.S. sites outside Darrington
(769 days) and the remaining seven sites in Alaska, Hawaii and
Darrington (239 days). Both cohorts together exhaust the manifest.
Use the second sealed MICE invocation that previously reached scoring.
Report cohorts separately. Do not drop further sites. A passing
subset cannot establish performance on the full group.

## Disposition

EXECUTED-HOLD-FULL-COVERAGE. The [seven-site diagnostic](results.md)
is complete. A future full comparison requires a public invocation
that preserves visible values across the full panel and a working PHIGI
solar preflight. Keep the existing checks and case list. Any further
trial needs a new registration and a fresh runner. No model changes.
