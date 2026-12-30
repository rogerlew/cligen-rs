# B1 — Rust build engine on synthetic stations

**EXECUTED-COMPLETE** · 2026-12-30 · `feat/ghcn` from `6b025de5`

[Contract](../../specifications/SPEC-CLIGEN-BUILD.md) ·
[Plan](../../exec-plans/20261230-cligen-build.md) ·
[Run the fixture](../../../research/cligen-build/README.md) ·
[Release measurements](artifacts/acceptance.json)

## Acceptance

The Rust package implements the offline CLI for the synthetic adapter.
The original GHCN and SNOTEL databases were never opened. Production
input export, model execution, archive parity and deletion remain B2–B6.
No station eligibility, estimation or grading changed.

A fresh release-mode run on this host took 585 ms for 12 partitions and
two publications. A repeat took 58 ms and executed zero partitions. A
read-only plan changed from 12 scheduled stages to zero. These are
single-run fixture measurements, including CLI startup, hashing and
run reporting. They do not estimate national throughput.

| Change | Executed partitions | Observed scope |
|---|---:|---|
| Empty store | 12 | 6 inputs, 4 completed targets, 2 assemblies |
| Unchanged sources | 0 | Same object, release and pointer mtimes |
| GHCN A humidity | 3 | Its input, target and GHCN assembly |
| GHCN B rain | 4 | Donor input, both rain targets and GHCN assembly |
| Shared rain grid | 6 | Grid input, three rain targets and both assemblies |
| Fallback order only | 2 | A rain target and GHCN assembly |
| Damaged Parquet or receipt | 1 | Only the damaged partition |
| Damaged release with healthy terminal object | 0 | Reverified copy and restored publication |

The [CLI tests](../../../research/cligen-build/tests/cli.rs) assert these
sets by name. They cover duplicate and missing inputs, multiple invalid
source digests, path escapes, links, the exclusive writer lock, disallowed
cleanup, resource refusal, a missing fallback, schema drift despite updated
byte hashes, baseline mismatch, separate network updates, and equivalent
one- and four-thread builds with reordered declarations.

## Fixture authority

Six series cover 26 UTC interval starts each, Unix hours 474767–474792.
Zero local offset means the axis contains one complete leap day and
two partial days. There are no complete months or years. The first
available raw reading in declared priority order supplies a missing
value. Never extend the axis. This deterministic rule exercises real
dependencies without fitting a reconstruction model.

The separate [expected signatures](../../../research/cligen-build/fixtures/baseline.json)
were computed directly from the source arrays in target and time order
before the first Rust build. The reference is SHA-256 over compact UTF-8
JSON arrays of rows with ordered fields `series`, `utc_hour`, `value` and
`origin`. The station measurements are synthetic integer counts. The
74 direct and 4 filled GHCN rows and 25 direct and 1 filled SNOTEL rows
matched. No output values were missing. A full check binds all source
digests and the full manifest. This verifier rejects the production B0
schema until the archive adapters exist.

## Operational decisions

The Rust graph accepts typed normalization, ordered fallback and assembly
nodes. Unknown or forward parents, cycles and duplicate edges fail during
construction. Sorting declaration lists makes key generation independent
of submission order. Fallback priority remains part of the configuration.
A network-specific release uses the digest of its dependency closure so
a change in another network does not republish it. Shared predictors
are computed once. Stage receipts seal key material, byte and row hashes,
bounds and masks. B1 conservatively fingerprints the complete fixture
adapter, graph and lockfile. B3 and B4 need separate kernel identities.

An OS lock serializes writers. The runner checks the manifest again under
lock, validates input data and uses bounded Rayon batches with one
DuckDB CLI thread per worker. Stage and release directories move into
place only after sync and checking. The final atomic mapping rename
activates both networks together. Runs retain previous mappings and
failed private work. A damaged object is quarantined during repair.
Tests injected failure immediately before and after an object commit,
then before pointer replacement. The prior mapping survived every case.
Retries scheduled six, five and zero partitions respectively. The final
retry activated the verified pair without recomputing either archive.

The clean preview listed 10 files totaling 10,294 bytes. B1 skips absent
object directories when a verified descendant suffices, and repairs
present but damaged entries. B6 must distinguish an intentionally pruned
payload with a retained receipt from an incomplete entry. Never apply a
preview manually. No B0 data or real intermediates were reclaimed.

The [measurements](artifacts/acceptance.json) include parent and largest
child peak RSS separately via getrusage. These are not simultaneous
aggregate memory. A 20 ms sampler covers active run, object and release
paths in logical bytes. It can miss brief peaks. Admission uses conservative
reservations and rechecks free space at each batch and publication.
No full-dataset resource claim follows from these measurements.

## Verification and independent review

Root and package formatting, strict all-target Clippy and tests passed.
The package used Rust 1.95.0, locked offline dependencies and DuckDB
2.0.1 (8d78114e90). The package suite passed one graph test and eight
CLI tests. The release CLI passed plan, build, full verification, repeat,
second plan and preview. A relative DuckDB override and a store reached
through a linked ancestor also passed verification.

Independent reviewer `engine_review` reconstructed both baseline signatures
and reviewed the working revision based on `6b025de5`. Fixes included
resource admission for release-only repair, explicit schema type and
column order checks, canonicalized tool and parent paths, and warnings
for logging or directory-sync problems after publication. Added negative
tests for the resource and schema cases. The reviewer verified the fixes
and found no remaining blockers. Explicit prune state remains assigned
to B6. B2 can proceed with portable intake and lossless daily controls.
