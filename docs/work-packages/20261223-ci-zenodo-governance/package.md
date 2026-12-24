# Protect main and qualify citable CLIGEN releases

Status: `SCAFFOLDED`

Date: 2026-12-23

Evidence mode: Mixed

## Objective

Give contributors a tested pull request route, release maintainers a repeatable
way to publish source through GitHub and Zenodo, and downstream users a way
to identify the exact executable and supported climate interfaces before use.
Adapt the WEPP-Forest process while keeping CLIGEN's licenses and behavior.

## Scope

This dispatch covers the scaffold, read-only inventory, independent reviews
and recommendations. Implementation, changing GitHub settings, registering
runners, inviting people, filing reports and publishing a release are pending.
The [ExecPlan](../../exec-plans/20261223-ci-zenodo-governance.md) separates
these operations so a hosted CI rollout can proceed independently of a DOI,
a runner allocation or an award determination.

The intended implementation includes protected `main`, CI, native qualification,
executable JSON sidecars, an offline source bundle, citation, contributor and
conduct guidance, software management and a release record. Exclude changes
to model behavior, generation defaults, data distribution contracts, existing
tags, license terms, wepppy and WEPP-Forest. No package registry upload, Pages
migration, deployment or blanket adoption of Forest workflows.

## Authority

- Operator direction of 2026-12-23, [AGENTS.md](../../../AGENTS.md),
  [LICENSE](../../../LICENSE), [CREDITS.md](../../../CREDITS.md),
  [pinned Fortran provenance](../../../reference/cligen532/PROVENANCE.md)
  and the [interface registry](../../specifications/README.md).
- [Baseline and sources](artifacts/inventory.md) pin both repositories.
  Forest supplies the release process. CLIGEN's specifications and tests
  govern every advertised capability.
- [Consumer analysis](artifacts/sidecars.md) defines the proposed boundary.
  The future registered specification must precede implementation.

## Operator decisions

- **Release cligen-rs 6.0.0 under tag `v6.0.0`.** The version reflects
  demonstrated faithful-mode parity with the pinned CLIGEN 5.32.3 build.
  [All twelve golden CLI runs](../20261223-a3-observed-parquet/artifacts/results.md)
  retained byte identity. Preserve model and schema version identifiers.
  The [wepppy K10 difference](artifacts/sidecars.md) still applies.
- **Keep `rogerlew/cligen-rs` under its current owner.** Reuse Forest's
  physical machines through separate CLIGEN registrations and disposable
  VMs. Keep Forest's groups, credentials, caches and workspaces separate.
  No ownership transfer or change to repository URLs.

## Remaining decisions for the operator

| Decision | Recommendation and condition for changing it |
| --- | --- |
| Branch policy | Require PRs for everyone, including admins, zero approvals while there is a single maintainer, resolved conversations, one current required GitHub Actions check and no force pushes or deletion. Move to one independent approval when a second active reviewer has merge access. |
| Runner access | Confirm the private, administrator-controlled location for runner registration and available capacity with the host owner. Keep public workflows hosted. |
| Release contents | Reserve new GitHub Releases here for software. Publish source first. Qualify only `cligen` for optional binaries on the three Forest targets. Decide future data hosting separately before another data release. |
| Executable discovery | Adopt `<executable>.json` and a matching read-only capability query. Approve the [minimum claims and exclusions](artifacts/sidecars.md) before freezing the interface. Keep the current wepppy generator selection unchanged. |
| Attribution and access | Propose Roger Lew, University of Idaho as initial software author and maintainer. Confirm author order, identities, private reporting contact and alternate. Confirm any GitHub handles and need for write access individually. Default to public PRs and no invitations. |
| Award scope | Ask the PI and university to establish whether NASA or I-CREWS covers this work, which enhancements, and required wording and reporting. Adopt Forest's review process now. Withhold unverified funding statements. |

## Plan

1. Record settings, consumer requirements and review dispositions. Resolve
   choices at the milestone they affect.
2. Specify sidecars and fixtures, prepare the contribution and citation
   surfaces, bootstrap hosted CI and switch agent instructions to PRs.
3. Prove required checks, apply protection and verify effective enforcement.
   Qualify isolated CLIGEN runners on shared hardware with the host owner.
4. Rehearse native builds, source reconstruction and sidecar verification.
   Complete the rights, attribution and award checklist before publication.
5. On explicit release authorization, verify the Zenodo deposit, then
   finalize any approved binaries and record the public evidence.

## Data calendar and missingness preflight

Not applicable. This package inspects interfaces and runs repository tests.
It schedules no observational study or scarce compute. Any new observed
study requires its own preflight before data processing.

## Execution & dispatch

The integrator owns changes in `/workdir/cligen-rs`. This scaffold starts on
`main` at `3d0980e` with local commits only. Reviewers inspect without writes.
For bootstrap, explicitly dispatch the integrator from current `origin/main`
in this repository to push only `origin/ci/bootstrap` and open a PR targeting
`main`. Carry this approved scaffold into that PR if absent upstream. Use
the local tip if it consists solely of scaffold commits atop the current
base, otherwise apply just those commits in order to the named topic branch.
After merge reconcile local main with the merged history, preserving any
unpublished work. No branch switch or remote write during scaffolding.
Merge the branch guidance with CI before enforcement. Subsequent dispatches
must name the repository, current `origin/main` base and specific topic push
target, with integration via PR. The GitHub admin owns protection, the
host owner controls runner isolation, the PI and university own award
decisions and the release operator alone authorizes publication.

## Gates

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
`cargo test` for every stage. Changes to production functions under `crates/`
also require `cargo llvm-cov --workspace --lcov --output-path target/lcov.info`
and `cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above`.
Keep the CRAP 30 limit. Require the ExecPlan's live checks and release
rehearsals for their respective stages. Preserve faithful CLI byte parity.

## Exit criteria

Keep this scaffold open. Completion requires evidence of enforced PR checks,
verified CLIGEN runner isolation and routing, published project guidance,
qualified source and sidecars, a verified version DOI and reconciled records
for all approved assets. A decision to defer sharing or publication requires
an explicit scope disposition. Record `EXECUTED-HOLD-RUNNERS` for unavailable
isolation or scope, `EXECUTED-HOLD-RIGHTS` for unresolved distribution terms
or `EXECUTED-HOLD-ARCHIVE` for an unverified deposit if execution reaches
that boundary. Continue independent milestones and name the first recovery
step in the evidence.

## Artifacts

- [Inventory and reproducible readback](artifacts/inventory.md)
- [Executable sidecar and wepppy compatibility review](artifacts/sidecars.md)
- [Independent review and local gates](artifacts/review.md)
