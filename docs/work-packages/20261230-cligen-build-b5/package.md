# B5 — Clean rebuilds and local publication

In progress • feat/ghcn • independent runs from dc438a8d

Run each network from an empty disposable store in a detached checkout.
Then rebuild the pair serially in a separate empty store, with relocated
B2 inputs and a different Rayon worker count. Keep the pair for B6.
Retire only B5 disposable work after recording its independent audit.
Use the same offline cached dependency sources and DuckDB v2.0.1
(8d78114e90). Scientific jobs may read only the pinned inputs, tools,
declared parents and their own work, plus system resources.

## Frozen checks

Use the [B2 calendar probes](../../../research/cligen-build/src/portable/calendar.json)
before every construction. The UTC GHCNh and fixed-offset AWDB 1980–2025
axes have 403,248 hours each. In the 8,784-hour leap fixtures require 8,781
hourly temperatures from 105,408 GHCN reports and 8,783 AWDB temperatures,
including the February 29 and year boundary checks. Apply the original
observed/filled/reviewed/outside masks by month and year, clipping local
1996–2025 windows to actual support. Require the unchanged B3 and B4
station, element and control checks in each kit. Expect 213,529,709 hours
at 1,077 GHCN sites and 111,898,266 hours at 652 SNOTEL sites.

Compare every relation and station against [B0](../20261230-cligen-build-b0/artifacts/baseline.json).
Keep strict discrepancies visible. Separately require the [B3 lineage
audit](../20261230-cligen-build-b3/artifacts/lineage.json) for GHCN
identity and sources, including typed equality for regenerated weather
and wind. For SNOTEL require the exact [B4 table digest](../20261230-cligen-build-b4/artifacts/comparison.json)
and the independent [serial replay](../20261230-cligen-build-b4/artifacts/reductions.json).
No numerical tolerance. Local publication only. Any strict failure
continues to block distribution. Do not replace a historical reference.
