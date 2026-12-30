# B5 — Clean rebuilds and local publication

EXECUTED-COMPLETE • private pair, distribution on hold • 2026-12-30 • feat/ghcn from dc438a8d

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

## Execution and isolation

The two standalone commands ran from a clean detached checkout of
`dc438a8d`. Build the kernels offline with the B3 and B4 compile
scripts, a fresh Cargo target directory and cached crate sources.
Use standard release settings, disable incremental compilation and
omit debug information for test and dev builds. DuckDB is the
pinned external tool. The standalone runs overlapped each other,
compilation and other checks. Their times include those costs of
contention. The SNOTEL run took 815.074 s, the GHCN run 1,628.556 s.
Each produced a new object at every stage.

Scientific stages ran with a cleared environment under macOS
`sandbox-exec`, denying network access and reads outside the system
allowlist, their own kit, snapshot, declared parent data and private
attempt. Only the attempt and /dev/null were writable. The standalone
B2 verification process had a network denial and validated the
canonical snapshot inventory. For the paired run B5 also applied the
filesystem policy to this verifier without a writable attempt. The
orchestrator and separate post-build verifiers are outside the kernel
sandbox. Tests exercise permitted reads and rejected historical reads,
undeclared parents and input writes.

The independent audits finished before retiring the disposable
standalone stores. The two stores occupied 23,630,676 and 18,251,988
KiB. Available space rose from 31,752,508 to 73,656,828 KiB.
The B0 references, B2 snapshot, previous B3/B4 candidates and
historical caches remained in place. Only B5 temporary outputs and
recompilable B5 tooling were eligible for retirement.

For the pair, use the [operator recipe](../../../research/cligen-build/README.md#b5-local-release-pair)
from another detached checkout at `59f2e388`. The two freshly prepared
tool kits used the same scientific binaries. The only kit differences
were the two dispatch scripts setting and logging the worker count.
Create a separate input tree with `cp -Rl` on the same filesystem.
This tests relocation of all paths, with the original immutable file
contents shared by hard link. It does not test transporting 97 GiB
to a second machine. Rehash every file on each invocation.

The first paired plan found 61,962,825,728 bytes available while
standalone stores were active. It correctly reported insufficient
space and left the destination absent. The final plan found
75,424,579,584 available and 68,719,476,736 required. Both plans
were read-only. SNOTEL runs first so its archive transition finishes
before GHCN adds its larger intermediate objects. The largest planned
increment is then 22 GiB retained plus 27 GiB for GHCN and 5 GiB
for spill and WAL. Keep 10 GiB free. The terminal files use
same-volume hard links, so publication cannot require another
copy. This budget supersedes the B0 estimate for the serial B5
layout only.

## Local publication and readers

The second cold build took 1,376.160 s wall time, including snapshot
verification, stage hashing and publication. All 24 stages executed.
SNOTEL took 334.920 s including shared preflight. GHCN took 1,014.804 s.
The remaining time covers preparation and publication. Both networks
ran with Rayon set to six, one Polars worker per job and the existing SQL
settings. GHCN's explicit initial screen still used all ten logical CPUs.
The stage logs and SNOTEL screen confirm the worker settings.

The first completed archive remained private while the second network
ran. Both release receipts were checked before one rename of the current
mapping. The [reader check](../../../research/cligen-build/paired/reader.sh)
ran DuckDB with filesystem reads limited to its executable, system
resources and the two archive files. It exercised the explorer views,
using the native GHCN v4 MX30 method and existing hourly peak column.
The historical explorer still targets v2 and its site was unchanged.
The standalone and paired reader results agree on all 1,729 stations,
20,748 station-months and 325,427,975 hourly rain and temperature values
per variable. The 19 GHCN and 139 SNOTEL I7 stations retained their
method. See the [counts](artifacts/reader.json).

Store paths under this package are `raw/build`, `raw/kits/{ghcn,snotel}`
and `raw/relocated/snapshot.json`. Retain these for B6. Use
`--rayon-workers 6` for verified reuse. The two release IDs can be
resolved from `raw/build/current.json`. Do not distribute either file.

## Repeat and verification

The identical build took 280.803 s. Read-only verification took
232.443 s. Both rehashed the full B2 inventory and reused every
stage. The aggregate receipts contain zero planned output bytes.
All stage keys, payload signatures, release IDs and file digests
matched the cold run. File identities, sizes and modification times
of the current mapping, the two archives and the stage and release
receipts were unchanged, as were receipt hashes and the transaction
list. The private store occupies about 40 GiB. These wall times
include concurrent external audits. For a controlled performance
baseline, measure them separately in B6. In particular, the same
terminal file is hashed in inventory, candidate and release checks.

The [replay record](artifacts/replay.json) contains the timings,
workers, budgets and file identities. The [evidence script](evidence.mjs)
reads the two sets of audit receipts and the local store. For each
command the observation file `raw/pair/<command>.stat` records
`stat -f '%i %m %z %N'` for current.json, receipts and databases,
the sorted run directories, then SHA-256 for the pointer and receipts.
The paired [comparison tool](../../../research/cligen-build/paired/report.mjs)
checks every B0 table descriptor and the full station signatures before
compacting them to portable hashes. Each table hash covers canonical
JSON with sorted object keys, retaining array order, typed schema,
counts, null totals, key ranges, partition hashes and station signature
identity where applicable.

## External verification

The [table report](artifacts/comparison.json) distinguishes exact
B0 equivalence from independent checks of the differences. In both
runs GHCN matched all 25 scientific tables and every station signature.
Only `identity` and `sources` changed. Of 39,965 source rows, the
standalone run changed 725 and the paired run changed 730. The
[changed source digests](artifacts/sources.json) identify the two
binder edits, the regenerated weather file and respectively 722 and
727 regenerated wind partitions. An omitted run-specific digest
means that source had the B0 hash in that run. Each audit rehashed
the changed material and checked both binders against the pinned
revisions. Both verified all 161,220,270 typed wind pairs, six
upstream weather relations including all 213,529,709 hours, and the
rainfall recovery, veto and extreme-hour diagnostics.

SNOTEL matched the B0 signatures of all 652 stations and 21 tables.
The two B5 runs also matched the B4 signatures of every table.
Both independent serial replays returned zero mismatches in the six
summaries. Compared with the historical parallel reductions, the
changed row counts were 377 each for daily and daily_controls,
2,907 for monthly, 2,415 for monthly_change, 2,845 for
observed_monthly and 119,465 for wind_sectors. These are the
[same differences measured in B4](../20261230-cligen-build-b4/package.md).
All 4,018 Porter Canyon days matched. The 997 previously conflicting
totals remain reconciled.

The supplemental checks explain every discrepancy. Strict B0 equivalence
still fails for both files. Local publication succeeded. Distribution
remains on hold. Neither historical reference has been replaced.

## Gates and review

Root formatting, Clippy with warnings denied and 256 tests passed,
with ten ignored. The offline locked build crate passed formatting,
Clippy and 21 tests, plus the opt-in intake test against the relocated
snapshot. The scientific kits passed 24 GHCN and 99 SNOTEL tests.
No production crate, model, station window or grade rule changed.

An existing CLI test caught conflicting kit selection after introducing
paired commands. Reject nested or identical kits, validate requested
programs before opening the pair and defer the candidate-only lock
until inputs pass. The original regression and the new incomplete
second-kit case passed.

Independent reviewer `b5_independent` examined `caaf0023`, the
`59f2e388` implementation and the final evidence against `dc438a8d`.
The initial review found that a bad candidate could occupy a valid
release ID before validation, and that the final disk check and WAL
guard were insufficient. Validate in private staging before rename,
require 12 GiB above reserve before GHCN publication and assembly,
and reject a terminal WAL before moving the database. Regression
checks cover missing and damaged second files, successful retry,
unchanged prior mappings, preservation of an unselected sibling,
unexpected release WALs and damaged releases. The plan checks the
current release when its key matches, and the CLI supplies explicit
reader paths.

The reviewer verified the fixes, recomputed all 24 stage keys and
67 parent links and checked both read-only release identities.
They reproduced the comparison report byte for byte, matched the
reader and replay records and checked all 835 distinct changed
sources against the two audit lists. The private release passed
review with no unresolved findings. After retiring both temporary
checkouts we repeated the isolated reader and evidence checks. The
B5 store, both current kits and relocated input paths remain local.
The next package is B6, covering incremental work, interruption,
recovery and reclamation on disposable copies.
