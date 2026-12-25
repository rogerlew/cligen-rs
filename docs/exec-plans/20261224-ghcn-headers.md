# Restore GHCN station selection and generation

## Purpose / Big Picture

Users should be able to generate weather from every international catalog
entry. Preserve every source name and all climate parameter bytes.

## Progress

- [x] 2026-12-24 09:58 UTC. Located the 43 names and confirmed both SQLite files agree.
- [x] 2026-12-24 10:01 UTC. Repaired 86 headers and tested the producer.
- [x] 2026-12-24 10:02 UTC. Matched independent builds and synced offline.
- [x] 2026-12-24 10:04 UTC. Verified all 12,704 entries and paired 43 runs.
- [x] 2026-12-24 10:05 UTC. Formatting, Clippy and the full Rust suite passed.
- [x] 2026-12-25. Operator approved data publication. Merged the source,
  added the archive to station-db-2026.07 and verified anonymous sync.

## Surprises & Discoveries

The trailing 4 in ASN00026058.par is accepted as an integer. Parser success
alone misses this station.

## Decision Log

Correct only the data producer. Keep the original catalog, parser and
2026.07 release intact. Work on jimf-cligen532 fix/ghcn-headers from
origin/master and cligen-rs data/ghcn-2026.12 from origin/main.

## Outcomes & Retrospective

The revised export passed the complete five-collection conversion gate.
The silent overflow now fails tests at production and consumption boundaries.
The published payload matches the qualified archive byte for byte.
The K10 worktree is independent.

## Context and Orientation

In jimf-cligen532, db/GHCN_Intl_Stations/all_years contains the files
selected by db/ghcn_stations.db. The three record-length folders hold
duplicate copies. CLIGEN-RS ships manifests in crates/cligen/src/stations.

## Plan of Work

First compare the SQLite display strings with record 1, proving the defect
on all 43 stations. Repair both copies and validate the complete collection.
Then build the new archive twice, compare its contents with the original,
and run the offline consumer gates before any public integration.

## Concrete Steps

Run python3 -m unittest discover -s test -p 'test_ghcn*.py' at the source
root. At the Rust root follow the package evidence for staging and sync,
then run the repository gates and the ignored station collection test.

## Validation and Acceptance

Require the 43 repaired labels to fit without truncation, blank numeric
columns, identical tier copies and 12,704 successful GHCN conversions.
Verify the new asset hash before completing a public sync.

## Idempotence and Recovery

Use fresh output and cache directories. Preserve every published asset.
Reconcile any existing tag, release and uploaded digest before resuming.
A prior binary still resolves its original cache. Keep the candidate
off main until its public URL works.

## Artifacts and Notes

See [the package](../work-packages/20261224-ghcn-headers/package.md) and
[the commands and hashes](../work-packages/20261224-ghcn-headers/artifacts/verification.md).

## Interfaces and Dependencies

Use Python with SQLite, GNU tar, gzip, Cargo and the existing stations sync
--from interface. No new runtime dependency.

Revision 1 records the operator hold and fixes the acceptance criteria.

Revision 2 records the local gates and the outstanding public sync.

Revision 3 records the authorized data-only upload and public sync.
