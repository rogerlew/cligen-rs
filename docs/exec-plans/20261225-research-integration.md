# Integrate the research branches on protected main

## Purpose / Big Picture
Bring the station notebook and the stochastic evaluation onto main without
changing the scientific decisions, the generator or its default collection.

## Progress
- [x] Checked branch ancestry, active PRs and working trees.
- [x] Resolve integration conflicts and reproduce the reviewed output.
- [x] Verify the GHCN source, data-only publication and anonymous sync.
- [x] Review the combined diff and record the local gates.
- [x] Hand off final checks and merge tracking to the protected PR. See Validation and Acceptance.

## Surprises & Discoveries
The proposed GHCN URL was missing. The operator lifted the publication
hold for the source and the data-only upload to station-db-2026.07.
The new asset works with a fresh anonymous cache.

## Decision Log
Base integration/us-2027-research on origin/main 7eb856c and fast-forward
to the reviewed station snapshot. Merge the remaining histories explicitly.
Keep 5618fa7 as a local backup of the pre-rebase history.

## Outcomes & Retrospective
The two site trees match the reviewed builds. All eight replays agree.
The GHCN payload adds no changes outside the 86 header records. The
protected PR records the final GitHub checks and merge transaction.

## Context and Orientation
See docs/work-packages/20261225-research-integration/package.md.

## Plan of Work
Preserve PR 12 and PR 10 as separate parents. Check equivalent B1/B2
content before closing PR 11. Require cligen-required at the current head.

## Concrete Steps
Compare Git trees, run the package checks, open a PR to main, check threads
and current test jobs, merge through GitHub and fetch main to check ancestry.

## Validation and Acceptance
Reproduce site trees and station version identities. Preserve the holds.
Require a green cligen-required check on the PR head, resolved threads
and identical trees at the PR head and the fetched merge commit.

## Idempotence and Recovery
Keep existing worktrees and remote branches. Use isolated build outputs.
Apply a reviewed revert via a new PR if an integrated change needs rollback.

## Artifacts and Notes
Keep local caches and private evidence out of the commit.

## Interfaces and Dependencies
Use the existing CLI and protected branch settings.
