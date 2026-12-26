# H2 · Pair validation

Status: `EXECUTED-COMPLETE` · Date: 2026-12-25 · Evidence mode: Ran

## Objective, scope and authority

Execute H2 of the [living plan](../../exec-plans/20261225-observed-hourly.md)
under the [hourly profile](../../specifications/SPEC-OBSERVED-HOURLY-PARQUET.md).
Bind and reject malformed pairs internally before activating the profile. Preserve CLIGEN storms and A3 daily behavior.
No field validation or downstream changes.

## Plan and calendar preflight

Use the [H1 freeze](../20261225-observed-hourly-contract/artifacts/README.md) before implementation.
Its verified UTC−480 minute conversion to local Gregorian [2019,2021)
retains 731 days and 17,544 hours including both endpoints of forcing
(first and last slots) and masked February 29. The daily flag admits
730 days, 17,520 slots, 23 complete months and one complete year.
Require all mapped values regardless of mask. Test the change against
those vectors and negative controls before disposition.

## Execution and gates

Codex in cligen-rs on feat/observed-hourly-parquet, local only. Run
all six campaign checks from the [plan](../../exec-plans/20261225-observed-hourly.md#concrete-steps)
including both production gates in [AGENTS.md](../../../AGENTS.md#gates-every-package).
Require independent review of this large extension before closure.

## Evidence and independent review

On H1 f2e7a62 plus staged tree 7771894, `cargo test --lib hourly`
passed four tests. Both physical mappings matched every normalized
donor double. The split duplicate failed at row 25 and the truncated
series at 17,543 hours. The remaining malformed fixtures, mixed
profiles, missing roles, duplicate keys, invalid offsets and units,
directories and overwrite aliases failed closed. Both input hashes
were protected. The existing transaction tests exercised stage write
failure and late rename rollback. Normal resolution and all generation
remain disabled for this profile pending H4. No RNG changes to old paths.

Independent reviewer intake cleared the staged revision and reran three
focused tests. No blockers. Shared projection diagnostics lost daily
role context. Restore this small diagnostic in H3 with a regression test
when integrating the hourly projection. Keep the explicit v2 generation
guard and update v2-specific wording at H4 activation.

All six checks passed, including 260 tests with 10 ignored, LCOV
and zero CRAP failures. Continue directly to H3.
