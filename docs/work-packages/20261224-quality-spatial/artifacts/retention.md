# Retention experiment and proposed WEPPpy policy

## Ran locally

[storage.py](storage.py) uses fresh temporary directories and the unmodified
WEPPpy adapter and verified checkout binary for the first two cases. The
last case uses the candidate directly. [Raw counts](storage.jsonl) include
the ZIP directory and path index in archive sizes. Counts are logical bytes.

| Case | All loose | Keep live files and archive attempts | Archive entire closed build | Paths restored |
|---|---:|---:|---:|---:|
| Published 6.0.0, New Meadows | 2,565,276 | 1,171,431 | 359,054 | 10 |
| Repeat build after a failed attempt, edit active copy | 4,318,888 | 1,172,670 | 599,702 | 21 |
| 12 independent native runs with active CLI copies | 30,679,321 | 13,861,129 | 4,203,440 | 72 |
| 1,000 independent native runs with active CLI copies | 2,556,353,181 | 1,154,162,094 | 349,372,616 | 6,000 |

The first sample reproduces the integration benchmark's byte count. Its
quality JSON compresses from 937,116 to 113,268 bytes of DEFLATE payload.
The station, log and weather each have an exact duplicate. Deduplication
alone brings the closed build to 1,752,869 distinct bytes before indexing.
Keeping the three live files separate from the archived attempt saves
54.3%. At 1,000 repetitions of the first sample that projects to **1.17 GB
live plus evidence**, or **0.36 GB** with every build fully archived.
No cross-series savings are assumed in that projection.

The second case gives the adapter a malformed station, then retries with
the correct file. Two successes share identical raw weather. A deliberate
edit to the active file tests that it restores independently. All attempt
receipts survive, including the failure. The third case includes only
station, runspec, native products and one active copy per series. Twelve
combinations of four donors and three burn settings give 43 distinct objects across
72 paths. There is no project-level overhead in this case.

An additional [1,000-series run](scale.jsonl) tested the projection
directly at the native boundary. Four donors each used K10 burns 1
through 250. Twelve workers launched fresh 31-year runs. There were
1,000 distinct daily bodies across 11,322,000 days. The 6,000 files
included a separate active CLI for each series, using the same inventory
as the 12-case test. Archiving the 5,000 closed attempt files reduced
combined storage by 54.9%. This is a storage test only. It does
not add 1,000 comparisons against Fortran or simulate project-level costs.
Run `/usr/bin/python3 -B "$d/scale.py" target/release/cligen` from the
repository root with the evidence directory as `d`. The script holds
the inventory in memory for independent byte verification.

The script stores one blob per SHA-256 with a path index, using ZIP
DEFLATE level 1. It reads every file back, checks the index, recomputes
the digest and compares every byte to the source. Temporary directory
names affect the compressed index by a few bytes. The archive covers path
and file contents only. Permissions, ownership, links and disaster recovery
are outside this experiment. The one-shot pack costs in the receipt
exclude input reads and verification. Keep this work off the run path.

## Static proposal for the owner of the build lifecycle

| State | Retain | When to change storage |
|---|---|---|
| Running or queued | All attempt data and staging, including retries | Leave untouched until the writer and all readers release it. |
| Current, complete | Active CLI, station, logs and current consumer paths | Archive closed attempt evidence only once consumers can resolve archived paths. Retain full raw CLI and quality even when the active file changes. |
| Failed or timed out | Every attempt identity, status, log, input, partial output and retry link | Archive after closure. Preserve evidence through investigation and rollback. |
| Superseded build | Complete restorable snapshot, all attempts and project references | After successful replacement and verification, move the prior build to cold storage. Retain the last known good build for rollback. |
| Prepared staging | Unique bytes and preparation lineage | Release a temporary copy only when an identical verified source survives and all consumers have finished. |
| Mapped climate | Original input, mapping and v2 products with provenance | Treat as separate objects unless bytes match. No mapped storage estimate from continuous runs. |

Before removing any loose file, the consumer should publish the archive
atomically, independently verify its index and restored bytes against the
build inventory, switch references, and exercise rollback. On failure,
retain the originals. Avoid hard links from mutable active files into
evidence. Use existing project retention and hold decisions for eventual
expiry. No new time limit or automatic deletion is authorized here.
This package changes no WEPPpy paths, worker policies or existing builds.
