# Protect main and qualify citable CLIGEN releases

Status: `EXECUTED-COMPLETE`

[Release evidence](artifacts/execution.md) covers [v6.0.0](../../../release/DOIS.md).
The operator authorized private scheduling with activation deferred until
host isolation is demonstrated. Hosted CI and builds cover the release.

Date: 2026-12-23

Evidence mode: Mixed

## Objective

Give contributors a tested pull request route, release maintainers a repeatable
way to publish source through GitHub and Zenodo, and downstream users a way
to identify the exact executable and supported climate interfaces before use.
Adapt the WEPP-Forest process while keeping CLIGEN's licenses and behavior.

## Scope

The execution dispatch covers implementation, PRs, protection and release
qualification. Retain Roger Lew as sole software author. Follow Forest's
I-CREWS acknowledgment and proposed NASA scope. No invitations or filings.
The [ExecPlan](../../exec-plans/20261223-ci-zenodo-governance.md) separates
these operations so a hosted CI rollout can proceed independently of a DOI,
a runner allocation or an award determination.

The implementation includes protected `main`, CI, native qualification,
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
- [Consumer analysis](artifacts/sidecars.md) informs the
  [implemented contract](../../specifications/SPEC-EXECUTABLE-METADATA.md).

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

- **Use Roger Lew, University of Idaho, as sole software author.** No
  invitations. Preserve [Forest's funding scope](../../software-management.md).
- **Protect main for all contributors.** Require PRs, resolved threads and
  current GitHub Actions results with zero approvals for the sole maintainer.
- **Separate scheduling.** The operator authorized a private runner repository
  and gated activation. Verify disposable machines before registration.
- **Source first.** The operator approved publishing the final PR #2 merge
  with verified generator binaries for Linux x64, Windows x64 and
  Apple Silicon after native and offline qualification and archive review.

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

The integrator worked in `/workdir/cligen-rs` from `3d0980e`. The
scaffold and CI bootstrap went through PR #1 from `ci/bootstrap`.
PR #2 from `release/6.0.0` qualified the software. The evidence dispatch
from `origin/main` at `92f7df1` targets `origin/docs/6.0.0-record` via
a documentation PR to `main`. The release tag stays on PR #2's merge.
See the [execution record](artifacts/execution.md) for gate and review
results. Future dispatches follow [AGENTS.md](../../../AGENTS.md).

## Gates

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
`cargo test` for every stage. Changes to production functions under `crates/`
also require `cargo llvm-cov --workspace --lcov --output-path target/lcov.info`
and `cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above`.
Keep the CRAP 30 limit. Require the ExecPlan's live checks and release
rehearsals for their respective stages. Preserve faithful CLI byte parity.

## Disposition

Strict PR checks blocked a failing revision and admitted the corrected
one. All six builds passed, Zenodo archived the verified source and
fresh downloads passed native checks on all three platforms. The
[release record](../../../release/records/v6.0.0.json) pins the artifacts.

The operator explicitly limited shared-hardware work to the private
repository and disabled route. Activation remains a separate
[roadmap item](../../ROADMAP.md#active-queue). Require a host-owner
demonstration of disposable VM isolation and cleanup before enabling it.
No shared hardware was used for qualification.

## Artifacts

- [Inventory and reproducible readback](artifacts/inventory.md)
- [Executable sidecar and wepppy compatibility review](artifacts/sidecars.md)
- [Independent review and local gates](artifacts/review.md)
- [Implementation, qualification and publication](artifacts/execution.md)
