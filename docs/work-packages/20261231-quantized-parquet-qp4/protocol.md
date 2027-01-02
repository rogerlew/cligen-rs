# QP4 acceptance · 31 December 2026

Use `f7b06fdc` on `feat/ghcn` as the base. Reproduce the
[private release](../20261231-quantized-parquet-qp3/artifacts/release.json)
from a fresh local checkout with empty Cargo target and export store.
Allow the existing B5 and E2 releases, cached crates and pinned tools.
No weather acquisition or publication. Require identical catalog bytes,
every station digest and the total byte count after relocating the release.

Run the QP3 preflight first. Require the same B5 fingerprints, roster,
[axis](../20261231-station-explorer-refresh/artifacts/axis.csv),
[boundary tests](../20261231-station-explorer-refresh/artifacts/boundaries.csv)
and [observed counts](../20261231-quantized-parquet/artifacts/counts.csv).
UTC interval starts plus the fixed station offset give local Gregorian
standard hours. Keep every in-span slot including leap day and partial
dates. Require every expected hour for complete periods. Track original
reports separately from assembly.

1. Query daily numeric columns across the full release using DuckDB.
   Reconcile 1,729 station histories, 13,560,476 dates, 9,446 leap dates,
   2,122 partial days and 325,427,975 hours. Check complete-day selection
   and compare daily aggregates with an independent consumer.
2. Use the four QP2 interop sites to join actual v1 observations by UTC
   across three offsets and both networks. Cover the common span, year
   transitions, leap dates and both boundaries. Require each key once,
   no extrapolation and exact overlap counts. Compare against raw clocks
   and QP1 numerical tolerances using independent SQL.
3. Exercise a separate Rust application consuming only the catalog,
   station files and decoder. Convert all channels to SI forcing, keep
   origin, overrides and optional bearing, and reject malformed inputs.
   Keep simulation sensitivity and Forest integration outside this test.
