# Integrate the reviewed research and policy branches

25 December 2026 · integration/us-2027-research · [ExecPlan](../../exec-plans/20261225-research-integration.md)

## Scope and decisions

Bring active work onto protected main at 7eb856c. Keep the station notebook
and 2027.b6.7 exactly as reviewed at 57c1e81. The pre-rebase snapshot
5618fa7 has the same tree as 502d839. PR 11's B1/B2 package at 46d8baf
matches be2b136 exactly. Subsequent work adds 24 lines of context to that
package. Retire PR 11 as superseded after integration.

Merge the targeted change policy from PR 12 and the A4b–A4d research
record from PR 10 with their original histories. Reconcile the catalog
and roadmap using completed package dispositions. Preserve the A4d hold,
the provisional status of station snapshots and the hosted publication
switch. Leave the discarded B3.11 and B3.12 alternatives, duplicate branch
tips and unrelated uncommitted drafts alone.

The operator separately approved merging the GHCN source corrections and
publishing the qualified data on the existing release. Pin only that
collection to its verified asset. See [GHCN verification](../20261224-ghcn-headers/artifacts/verification.md).
No generator functions, defaults or new scientific estimates are involved.
The integration uses existing artifacts without reading daily observations.

## Evidence

- Git comparisons against 57c1e81 found no changes to the station tools,
  notebook or US packages. A4b–A4d packages match 7056ce8.
- Built and checked the 54-file public site twice and the 2,735-file
  review site with staged packages and comparisons. Both trees matched
  their reviewed builds byte for byte. The review hash list passed.
- Six notebook tests and 14 model tests passed. The initial project test
  found the pinned executable missing in this new worktree. After staging
  the verified executable, all five project tests passed. Replay of all
  eight versions matched the [archived project results](../20261225-us-2027-dew-point/artifacts/project.json).
- The independent integration_review agent checked the producer before
  publication and reviewed the combined changes through 8075208. The
  reviewer confirmed 43 matching pairs of repaired headers, unchanged
  payload bodies and catalog, matching online and offline evidence,
  preserved A4d conclusions and reconciled grades across 2,765 stations.
  Checks included single-source, historical, unresolved and graded
  stations, the Seligman case and the source periods and omissions.
  The reviewer flagged the stale publication hold and asked for the
  successful project rerun. Updated the GHCN package, plan and catalog
  and recorded the rerun above.
  The reviewer verified both corrections, all eight project and CLI
  outputs and six California cases. No remaining findings.
- Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` with 256 passing, 10 ignored and zero failures.
  After an interrupted first scan, the separate ignored conversion test
  passed for all 18,119 entries across five collections.

## Reproduction and disposition

Use the [station replay instructions](../20261225-us-2027-dew-point/artifacts/replay.md)
for the staged inputs and the GHCN verification commands linked above.
Run `git diff --exit-code 57c1e81 -- tools/pages 'tools/us2027*' 'docs/work-packages/2026122*-us-2027-*'`
and compare the prior site directories using `diff -qr`.

EXECUTED-COMPLETE for combined qualification. The pull request records
the required GitHub checks and final disposition. Hosted publication
remains a separate roadmap item.
