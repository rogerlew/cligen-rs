# Combined station explorer design

Status EXECUTED-COMPLETE · 2026-12-30 · feat/ghcn from 3cb8240e · Mixed evidence

## Objective and scope

Plan one research site for the GHCN and SNOTEL archives. Deliver the [interface specification](../../specifications/SPEC-STATION-EXPLORER.md), [roadmap entry](../../ROADMAP.md#combined-ghcn-and-snotel-explorer) and [living plan](../../exec-plans/20261230-station-explorer.md). Q0–Q3 and E0–E4 are proposed implementation packages. No site code, data products, estimates, thresholds or grades changed.

## Authority and checks

Static review covered the [US 2027 guide](../../../tools/pages/static/guide.htm), [station interactions](../../../tools/pages/static/app.js), [GHCN](../../specifications/SPEC-STATION-CLIMATE.md) and [SNOTEL](../../specifications/SPEC-SNOTEL.md) schemas. The operator specified purple SNOTEL and green GHCN on one map. Marker shapes and the descriptive matrix before grading are design choices.

Ran the [inventory query](artifacts/inventory.sql) with DuckDB 2.0.1 against both archives read-only. The [receipt](artifacts/inventory.txt) records native table counts, daily control availability and the near-overlap example. Replay with the commands in the [execution plan](../../exec-plans/20261230-station-explorer.md#concrete-steps). This design inventory reads existing summaries and counts. No calendar transform, scientific run or new grade applies. Q0 owns the calendar and missingness preflight before implementation.

## Disposition

Documentation and descriptive inventory only. Author verification under the repository review policy. Verified local links, package IDs, marker colors and repeatability of the inventory. Repository formatting, Clippy with warnings denied and tests passed. Numerical implementation and grading changes require independent review in the owning packages. The next action is Q0.
