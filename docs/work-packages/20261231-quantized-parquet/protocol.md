# QP0 frozen comparison · 2026-12-31

The two B5 release files identified in the [refresh](../20261231-station-explorer-refresh/artifacts/q0.json)
and the E2 [catalog hash](../20261231-station-explorer-e2/artifacts/catalog.sha256)
define the population. Compare the complete calendar and
[hourly counts](artifacts/counts.csv) before scoring. No station selection,
weather exclusion, holdout reuse, model fitting or Forest simulation.
This is a representation and I/O study. No scientific release gate follows.

One file per network/station, one row group per local year, seven assembled
channels. Compare a matched dense LIST<DOUBLE> control against Q8 LIST of
unsigned bytes, fixed 24-byte binary, and variable binary. Use identical
scalar controls, dates, masks and provenance, including grade codes and
precipitation exceptions. Sparse arms store positive-hour rain and solar
weights in clock order. Fixed keeps their zero slots. Dense variable
channels retain 24 slots. Compare physical column bytes to distinguish
sparsity gains from binary layout gains. Same Rust Arrow writer and
Parquet settings for every arm. Zstandard level 3, dictionary enabled.
Rotate write order across stations. Retain actual files for cross-reader
checks. Count header, footer and index overhead. Primary outcome is the
ratio of summed whole-file bytes, separately by network and pooled.
Do not equate an hourly array with a complete climate file.

Check every round trip. A single mismatch disqualifies a layout. Report
field-wise errors on valid hours relative to source f64, wrap direction
and check wet-hour support and integrated daily depth and energy. Record
the impact on cold/wet hours and inconsistent dew points. Preserve the
raw-report availability, fills, supplemental and review bits separately.
Raw report values remain in E2. They are outside every arm here.

Measure total elapsed time and per-layout work. Separately replay a
deterministic subset of 16 evenly spaced stations per network with
compressed buffers resident in memory. Rotate layouts, warm up, then
report median of three single-threaded passes reading all columns and
materializing hourly f64 values. Exclude file I/O for this comparison.
Cross-check physical types and representative records with DuckDB.
Prefer the smallest passing layout. Report speed and interoperability
tradeoffs. If network or variable winners differ, report those differences
before recommending a profile. Avoid claiming a universal winner.
