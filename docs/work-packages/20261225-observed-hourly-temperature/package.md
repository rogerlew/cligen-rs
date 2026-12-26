# H3 · Bounded temperature

Status: `SCAFFOLDED` · Date: 2026-12-25 · Evidence mode: Ran

## Objective, scope and authority

Execute H3 of the [living plan](../../exec-plans/20261225-observed-hourly.md)
under the [hourly profile](../../specifications/SPEC-OBSERVED-HOURLY-PARQUET.md).
Rescale Celsius donors, constrain all adjacent hours and measure century cost. Preserve CLIGEN storms and A3 daily behavior.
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
