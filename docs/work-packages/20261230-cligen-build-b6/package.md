# B6 — Incremental benchmarks, recovery and cleanup

EXECUTED-COMPLETE • feat/ghcn • base 89156c37

Exercise change propagation on the B1 graph with a small two-network
fixture drawn from B5. Use the 26 UTC interval starts spanning
2024-02-28 23:00 through 2024-03-01 00:00, including 24 leap-day hours.
Select stations with unique complete temperature and precipitation
support, use integer fixture units and introduce documented masks.
Require 24 observed A rain, 25 B rain, 25 C rain and 25 A humidity
values plus both complete controls. No month or year qualifies. Change
one local value, a donor and a shared predictor independently. Compare
all outputs with fresh builds. Exercise process interruption, missing
partitions, stale plans, links, locking and a shared live dependency.

Use an isolated copy of the B5 current releases and objects for real
cleanup and reconstruction. Keep the B2 source manifest fixed.
Recheck B2 hashes, clock probes and both release receipts before
cleanup. The unchanged 1980–2025 UTC GHCN and fixed-offset SNOTEL
axes contain 403,248 hours. The 1996–2025 station windows, 1,729
stations and 325,427,975 hours retain the B5 observed, filled, reviewed
and outside masks. Require byte equality for exact restoration. Never
apply cleanup to the original store, snapshot or earlier work packages.

## Scope and procedure

The [fixture benchmark](../../../research/cligen-build/tests/incremental.rs)
uses B5 GHCN stations USW00004141 and USW00004237 as A and B.
The controls use USW00004223 as a stand-in for a shared grid cell.
Station C is 1109:WA:SNTL. Extract reconstructed precipitation in
thousandths of a millimeter and RH in hundredths of a percentage
point. Verify a continuous axis and complete source values, then
mask A rain at offsets 2 and 3, B and C rain at 3 and A RH at 0.
The fixture's observed status means present after this masking step.
These labels do not describe the original sensors.

Change one unit at A RH offset 1, B rain offset 2 or shared rain
offset 3. A takes B before the common fallback. B and C use the
common fallback directly. Check which final rows and source labels
change, then compare the whole result to a clean build. For interruption,
use an independent two-unit shared change and one worker. Send SIGKILL
to a private process group after the changed normalization commits.
Require the previous pointer to survive. Resume and compare both
releases with fresh results. Separately remove one filled rain
partition, repair it and compare with cold results.

This measures the scheduler on 104 output rows. The national adapter
still accepts only the pinned B2 snapshot and uses whole-network
scientific stages. These timings cannot predict the cost of changing
a real donor, station or forcing grid in a national database.

## National rehearsal

The [rehearsal](rehearsal.sh) requires macOS, APFS, the B5 store, kits,
relocated snapshot and a release build of the CLI. Run from the
repository root with `bash docs/work-packages/20261230-cligen-build-b6/rehearsal.sh`.
The [copy helper](clone.rs) uses native clonefile and fails without
clone support. Each clone has a different inode. Recreate publication
links inside the copy. Only the current objects, receipts and releases
are needed. Exclude existing run directories. Give the GHCN intake
files private blocks. Move the copy's SNOTEL solar data directory
aside to simulate loss. Restore it and verify its digest before
previewing cleanup. The first measurement here used the B5 CLI for
the pre-maintenance no-op. The reproducible script uses the installed
binary for every step.

The cold B5 build took 1,376.160 s from an empty store. A B5 no-op
on the disposable clone took 159.728 s. Loss recovery rebuilt exactly
one SNOTEL stage in 82.876 s. Its 652 files and 633,412,040 bytes
matched the frozen solar payload. The new preview took 113.613 s
and apply took 123.450 s including a fresh verification. No acquisition
occurred.

| Cleanup measurement | Result |
|---|---:|
| Intermediate payloads | 22 |
| Files removed | 37,061 |
| Planned logical bytes | 28,364,364,182 |
| Removed logical bytes | 28,364,364,182 |
| Store allocation before, KiB | 41,058,968 |
| Store allocation after, KiB | 13,264,960 |
| Volume free-space increase, bytes | 681,082,880 |

The filesystem measurement includes concurrent volume activity. Most
clone blocks remain shared with the untouched B5 store. The restored
solar and copied intake payloads occupy private blocks. Neither the
logical total nor the measured delta is a prediction for a different
volume. The first post-cleanup build took 89.797 s, verified the
snapshot and reused both terminal stages without repopulating the
22 retired intermediates.

The selective GHCN intake restore took 75.728 s. All four files
matched the original 36,277,541-byte payload. The final read-only
verification took 84.520 s and reported 21 retired stages and three
intact ones. The [national receipts](artifacts/national.json) record
both restored digests. The mapping, all 24 stage receipts and both
release receipts matched their pre-cleanup hashes. The two DuckDB
files retained their inodes, sizes and modification times. The paired
reader reproduced [B5's result](../20261230-cligen-build-b5/artifacts/reader.json)
byte for byte across 213,529,709 GHCN and 111,898,266 SNOTEL hours.

## Incremental work

Ran three release builds of the same controlled experiment in new
scratch directories. Each row gives the median CLI time over the
[three runs](artifacts/fixture.json). Fresh comparisons start from
an empty store with the same changed inputs. Each takes 12 partitions.

| Case | Partitions executed | Median ms | Fresh ms | Rows changed |
|---|---:|---:|---:|---|
| Cold | 12 | 566 | — | — |
| Repeat | 0 | 61 | — | None |
| Local humidity | 3 | 397 | 577 | A RH |
| Donor precipitation | 4 | 396 | 567 | A and B rain |
| Shared precipitation | 6 | 486 | 573 | A, B and C rain |
| Forced stop | 1 committed | 89 | — | Publication unchanged |
| Resume shared change | 5 | 426 | 562 | A, B and C rain |
| Missing A rain fill | 1 | 146 | — | None after repair |
| Repeat after cleanup | 0 | 72 | — | None |

All changes matched fresh release IDs and logical digests for both
networks. Full verification against the fresh digests passed. Only
the expected values changed. Times and source labels were stable.
The local and donor edits reused the SNOTEL release. After SIGKILL
the shared normalization was durable and the prior pair was readable.
The resume time excludes work before the interruption. Removing one
filled partition did not require rerunning assembly.

Input and output counts are logical lengths of direct inputs, stage
dependencies, committed outputs and any publication copies. Hash
counters cover the CLI's file hashing separately. They exclude reads
inside the snapshot verifier and DuckDB. The B5 CLI lacked that
counter. The fixture records parent and largest child peak RSS
separately. Temporary file samples every 5 ms peaked at 1,075,604
bytes and can miss short spikes. The interrupted run uses 1 ms
sampling, wait4 and the first committed receipt as a lower bound
on work. National peak RSS comes from `/usr/bin/time -l`. The
largest was 7,072,907,264 bytes for intake restoration.

## Verification and review

Ran the repository formatting, Clippy with warnings denied and test
gates (256 passed, 10 ignored). Repeated the gates in
`research/cligen-build` with locked offline dependencies (25 passed,
two opt-in checks). Ran both opt-in checks separately, including
portable intake and the release benchmark. No production crate,
scientific calculation or grade changed. The benchmark used Rust
1.95.0, DuckDB v2.0.1 (8d78114e90) and the build crate lockfile
`0c4da3572bb743515ac625c778d1c6673c280c0488a989d0e0a8e609b56a97da`.
See the [operator guide](../../../research/cligen-build/README.md#b6-cleanup-and-recovery)
for the commands and restore limits.

Independent reviewer `b6_review` examined the changes against
`89156c37`. The initial review identified three ways cleanup could
proceed with an invalid plan. Verify the entire current graph and
sibling receipts before a subset sweep. Check existing retirement
markers even while the payload is present and bind them to the plan.
Reject unexpected empty directories during preflight. The reviewer
verified all three fixes and their regression tests before the sweep.

Final review passed. The reviewer reproduced the national evidence,
checked the three fixture runs and verified all 37,061 planned file
identities, 24 receipt payloads and both restorations. No finding
remains open. After review we removed the disposable store and held
solar copy, retained the run logs and repeated the reader against
the original pair with the same result.

Recovery requires an intact receipt and byte-identical regeneration.
We tested one stage from each network. If a writer produces different
bytes, build a new store and run the external audits before use.
The strict B0 distribution hold remains in effect.
