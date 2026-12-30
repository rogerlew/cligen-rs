# SNOTEL climate database

Build a single research DuckDB on feat/ghcn from 8d541808. Use the 652 screened sites in the [panel](../20261229-snotel-precip/package.md), including the nine strict-only sites. Keep 1980–2025 observed support and restrict summaries to 1996–2025. The earliest eligible hour falls in 1996. Never lengthen station records. Keep this unmasked archive outside validation.

## Preflight

Use only station metadata from the fixture. The [calendar checks](../../../research/ghcn-rs/snotel/climate/pre.sql) pinned [panel digests](artifacts/panel.sha256) and [accepted counts](artifacts/counts.csv) from the independent screen before filling. Expect 111,898,267 hours, 4,662,394 complete dates, 54 partial first and 22 partial last dates before air clipping. Verify leap day, the exclusive stop and interval shifts. See [contract](../../specifications/SPEC-SNOTEL.md#station-climate-archive) and [execution plan](../../exec-plans/20261230-snotel.md).
