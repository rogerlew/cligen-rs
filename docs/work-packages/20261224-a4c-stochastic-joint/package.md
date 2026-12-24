# A4c-STOCH — Joint daily weather at New Meadows

**EXECUTED-COMPLETE · 2026-12-24 · Offline development**

[Results and limitations](artifacts/results.md) ·
[Reproduction and archive](artifacts/replay.md) ·
[Quality report](artifacts/quality.json)

The joint sampler preserved all 13,514 protected daily records and
improved the primary comparison against PRISM. Monthly station
fidelity declined. Advance to evaluation only. No promotion.

[Living plan](../../exec-plans/20261224-stochastic-parquet.md) ·
[Experiment](../../specifications/SPEC-STOCHASTIC-JOINT.md) ·
[A4b evidence](../20261224-a4b-stochastic-calibration/artifacts/results.md)

## Objective and scope

Test one conditional empirical sampler against A4a with the original
daily precipitation, storm synthesis, wind and random trajectories.
Use native PRISM vapor pressure deficit (VPD) extrema alongside scalar
dew point. The A4b pressure diagnostic showed that removing the Tmin
floor still leaves frequent exceedances. Test endpoint realism directly.
No production selector, public climate format, release, WEPPpy, Forest,
additional station or reserved confirmation data in this experiment.

## Calendar and missingness preflight

Use A4b-X1, New Meadows only, frozen at 6357c9f. Preserve PRISM's
12 UTC ending label as proleptic Gregorian dates. [Preflight](artifacts/preflight.py)
checks the [receipt](artifacts/inputs.json), requiring all seven fields
and source eligibility. Each rejected date loses both adjacent pairs.
Use complete periods for monthly or annual statistics. No lag crosses
the split. Retain all eligible individual days for daily distributions.

| Half-open years | Axis | Eligible | Masked | Pairs | Months | Years |
|---|---:|---:|---:|---:|---:|---:|
| Fit [1981, 2011) | 10,957 | 10,953 | 4 | 10,948 | 356 | 27 |
| Validation [2011, 2021) | 3,653 | 3,653 | 0 | 3,652 | 120 | 10 |

Verified leap days in 2000 and 2012, year and window boundaries, the
four X1 dates, exact donor links, station file and companion bytes.
Validation is exposed development evidence. Only scoring may use its
values. No observation is paired to a synthetic date.

## Execution and gates

Remain in rogerlew/cligen-rs on the A4b campaign worktree starting
at 6357c9f. Keep local commits on research/a4b-stoch-calibration,
with PR #10 unmerged and unchanged. The operator requested one worktree
and PR at campaign end. Freeze the design and fixtures, verify controls,
run twice, seal, then compare and report. Run cargo fmt --check,
cargo clippy --all-targets -- -D warnings and cargo test. Require
the experimental checks below and a clean reconstruction from the
archived inputs. Local study artifacts stay out of Git under the
[A4b terms](../20261224-a4b-stochastic-calibration/artifacts/freeze.md).

## Exit

Require exact replay, date, storm, wind and stream invariants, intact
joint sampling, explicit physical and amount diagnostics, and paired
comparison to the frozen validation record. Report tradeoffs even if
the candidate loses. Stop short of operational or skill promotion.
A4d owns replicated independent evaluation.
