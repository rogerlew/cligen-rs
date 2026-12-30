# Design a reproducible build for GHCN and SNOTEL

**EXECUTED-COMPLETE** · Design only · 2026-12-30 · `feat/ghcn` from `3963b899` · Mixed evidence

## Objective and scope

Define how to rebuild the two single-file climate databases from a
portable, immutable input snapshot. Deliver the [specification](../../specifications/SPEC-CLIGEN-BUILD.md),
[roadmap](../../ROADMAP.md#reproducible-climate-database-builds) and
[B0–B6 execution plan](../../exec-plans/20261230-cligen-build.md).
The CLI is proposed. No build engine, model, grade or database changed.
B0 is the first implementation package.

## Authority and decisions

[Station climate v4](../../specifications/SPEC-STATION-CLIMATE.md) and
[SNOTEL v3](../../specifications/SPEC-SNOTEL.md#porter-canyon-reconciliation)
define the outputs. This research CLI sits outside the generator.
The design adopts network-specific build paths, shared immutable
inputs, deterministic partition receipts, coordinated thread and disk
budgets, and separate verification against read-only references.
Cleanup stays preview-only until clean reconstruction passes.

Static review traced the [GHCN driver](../../../research/ghcn-rs/station-rain-rebuild/replay.sh)
and [initialization](../../../research/ghcn-rs/station-rain-rebuild/init.sh)
through the existing v3, daily and weather databases. The [SNOTEL base](../../../research/ghcn-rs/snotel/climate/build.sh)
currently reads a screen, roster fixture and predictor caches. [I7](../../../research/ghcn-rs/snotel/climate/i7/replay.sh)
and [Porter Canyon](../../../research/ghcn-rs/snotel/climate/porter/replay.sh)
build on prior versions. Retain the GHCN daily database while establishing
a portable daily source. The original daily tarball was absent from its
acquisition directory at design time.

## Calendar and inventory

Ran the [inventory](artifacts/inventory.sql) with DuckDB 2.0.1 against
both read-only references. From the repository root, with DuckDB on PATH,
run the following command.

```sh
dir=docs/work-packages/20261230-cligen-build-design/artifacts
duckdb -csv :memory: < "$dir/inventory.sql" | cmp - "$dir/inventory.csv"
```

The [counts](artifacts/inventory.csv) cover local dates 1996-01-01 through
2025-12-31 inclusive. The existing fixed-offset UTC interval-start keys
and partial station windows remain authoritative. Daily hours in span
sum to the hourly row count in each database. The inventory distinguishes
24-hour dates and includes February 29. Neither implies complete direct
observations. This is a metadata check on unmasked research outputs.
No new observation transform, mask, fit or full rebuild ran. B0 must
freeze station bounds, source coverage and per-field mask checks.

## Verification and disposition

Author verification covers the documentation links, package order,
example syntax, repeatable inventory and repository formatting, strict
Clippy and tests. No scientific calculation or grading rules changed.
The inventory alone does not establish reproducibility. B5 requires an
independent clean build before any reliance on the new system for recovery.
