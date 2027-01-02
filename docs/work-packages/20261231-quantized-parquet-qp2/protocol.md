# QP2 decoder acceptance · 2026-12-31

Base `c828f664` on `feat/ghcn`. Follow the [schema](../../specifications/SPEC-QUANTIZED-PARQUET.md).
Run [QP1 replay](../20261231-quantized-parquet-qp1/replay.sh) for B5 and E2
preflight and research files. Pin the [source counts](../20261231-quantized-parquet/artifacts/counts.csv),
[leap and endpoint cases](../20261231-station-explorer-refresh/artifacts/boundaries.csv)
and [station and date counts](../20261231-quantized-parquet-qp1/artifacts/costs.csv).
UTC interval start plus fixed offset gives Gregorian local standard hour.
Keep all valid hours of partial periods. Complete months and years need
every expected hour, including leap days. Report availability remains
independent of coverage.

Require a checked, dependency-free numerical core, default Parquet
reader, distinct explicit QP1 compatibility entry point, and separate
consumer builds. Exercise both networks using small synthetic v1 files
and verify all 1,729 selected QP1 files. Compare every golden code with
independent decoded values within 1e-9. Reject all negative fixtures.
Require exact agreement between projections, range and concurrent reads,
including leap, partial and UTC year boundaries. Test malformed metadata,
pages, budgets, flags and controls. Check all four QP1 interop histories
independently. No changes to precision, source data or generator.
