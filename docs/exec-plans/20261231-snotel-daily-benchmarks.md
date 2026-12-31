# Daily SNOTEL holdouts in the local explorer

## Purpose / Big Picture

Show the scope of reproducible daily development tests separately from
the explorer's independent validation. Only authenticated comparisons
may place external scores beside native errors.

## Progress

- [x] 2026-12-31 20:15 UTC. Checked feat/ghcn at 8c1a12be, local edits and dispatch.
- [x] 20:16 UTC. Pinned development protocol, saved pre-edit views and manifest.
- [x] 20:21 UTC. Restored forecast identities, froze daily fixtures and tested scoring.
- [x] 20:23 UTC. Fixed missing visible agreement and failure authentication. Independent reviewer verified both.
- [x] 20:24 UTC. Verified five repeats after warm-up, refreshed the notebook and checked the local site.
- [x] 20:25 UTC. Reproduced the fixture and native aggregate from a second clean staging directory.
- [x] 20:41 UTC. After operator clarification, registered a separate external dispatch and D1 predictor hashes.
- [x] 20:48 UTC. Completed synthetic checks for both methods and all three panels. Registered D2 full calendar years without changing a target.
- [x] 20:57 UTC. PHIGI temperature and MICE solar passed the full D2 gate. Checked the solar aggregate against a zero reference.
- [x] 21:08 UTC. Both methods passed for temperature and wind.
- [x] 21:10 UTC. Completed the PHIGI solar groups. No solar PHIGI result cleared the gate.
- [x] 21:12 UTC. Verified all 17 attempts, replayed staging, closed review findings and passed the browser and root gates.

## Surprises & Discoveries

A fresh conversation still shares filesystem access. This session has
no per-agent filesystem or network boundary. A process sandbox alone
would leave the agent with access to reference answers.

## Decision Log

Initially recorded isolation_unavailable before external preflight.
Reproduced the masked development workloads locally, removing temperature
controls on incomplete dates and using the existing shifted physical solar
masks. Model code stayed fixed.

The operator clarified the ephemeral roles and instructed us to proceed.
The [dispatch amendments](../work-packages/20261231-snotel-daily-benchmarks/dispatch.md)
record the resulting agent access assumption and fallback rules.
Use a separate non-inheriting agent, a one-use capability, sandboxed
station processes and a private scoring service for each real attempt.
Retain the earlier hold as history. Report any zero-equivalent result
explicitly without changing an accepted run or inferring its cause.

## Outcomes & Retrospective

Native development scoring and notebook verification passed. The shift to
interval starts leaves 3,232 complete solar days. Suppressing incomplete
temperature controls avoids direct reuse of the hidden extrema. The
full D2 batches ran serially. The calendar extension preserved station
observations and group membership. [Five accepted batches](../work-packages/20261231-snotel-daily-benchmarks/artifacts/matched.json)
cover 21,324 temperature days, 11,410 wind days and a 3,232-day solar
diagnostic. All eight PHIGI solar attempts failed visible agreement.
The local release contains only the accepted comparisons. No grade,
station data or independent validation score changed.

## Context and Orientation

Start at the repository root. Read docs/work-packages/20261231-snotel-daily-benchmarks/protocol.md
and docs/work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md.
The development caches belong to the 20261229-snotel packages. Keep
2022–25 validation retired. Use public summary files only for the existing page.

## Plan of Work

First reproduce all historical digests and stage the daily sample.
Then exercise a synthetic private handoff and verify repeated native
outputs before aggregation. Finally check the static page and unchanged
station data against the previous manifest and screenshots.

## Concrete Steps

Use the replay commands in docs/work-packages/20261231-snotel-daily-benchmarks/package.md.
Run node tools/station-explorer/verify.cjs and node tools/station-explorer/verify-records.cjs
with the existing Chromium installation. For a full site rebuild follow
docs/work-packages/20261231-station-explorer-e2/package.md. The local
refresh used tools/station-explorer/reader.cjs against tools/pages/static
with relief enabled in a temporary directory. Compare all unchanged reader
assets against site.json before replacing benchmarks.html and its SHA-256
entry. Check that the release, payload and record catalog digests match
the previous site.json.

## Validation and Acceptance

Require mask and forecast parity, complete local keys, rejected malformed
receipts and independent numerical review. Check the displayed values,
links and tables at 390 and 1440 px. Run root Cargo gates.

## Idempotence and Recovery

Use fresh ignored scratch directories. Dispose of private files after
verification. Keep aggregate pins separate. A future dispatch requires
a new isolated environment and a fresh registration for each attempt.

## Artifacts and Notes

Keep only public evidence under the new package's artifacts directory.

## Interfaces and Dependencies

Use Rust SNOTEL examples, Polars, DuckDB 2.0.1, Node and Playwright.
No production interface, archive or grade changes.

Revision 1, 20:17 UTC. Recorded isolation decision and development replay.

Revision 2, 20:25 UTC. Recorded the review fixes, replay, browser verification and external hold.

Revision 3, 20:58 UTC. Recorded the amended dispatch and public aggregate checks.

Revision 4, 21:12 UTC. Recorded final review and outcomes.
