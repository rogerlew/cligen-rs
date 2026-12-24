# Protect CLIGEN development and release citable software

## Purpose / Big Picture

Every change to `main` should pass an observable pull request check.
A user should be able to cite the exact source, rebuild offline and identify
which executable can produce a requested climate file. The
[work package](../work-packages/20261223-ci-zenodo-governance/package.md)
records operator decisions and scope. This is the implementation plan.
Execution began with the bootstrap dispatch on 2026-12-23 Pacific.

## Progress

- [x] 2026-12-24 02:15 UTC — Checked both default branches, GitHub settings,
  release history and the local licensing and archive boundaries.
- [x] 2026-12-24 02:16 UTC — Ran baseline repository gates and dispatched
  a consumer analysis and independent validation following the infrastructure,
  release and governance reviews.
- [x] 2026-12-24 02:21 UTC — Documented the feature inventory, reviewed
  runner and release decisions and corrected bootstrap and tag sequencing.
- [x] 2026-12-24 02:26 UTC — Recorded the operator's 6.0.0 release target
  and choice of separate runners on shared machines under unchanged ownership.
- [x] 2026-12-24 02:31 UTC — Dispatched `/workdir/cligen-rs` from
  `origin/main` at `3d0980e` with both scaffold commits to `origin/ci/bootstrap`.
  Use the hosted matrix and one always-run summary job for protection.
- [x] 2026-12-24 02:37 UTC — Merged bootstrap PR #1 at `3b01edf` and
  enforced strict app-bound checks on main. Dispatched `/workdir/cligen-rs`
  from this origin/main to `origin/release/6.0.0` via PR #2.
- [x] 2026-12-24 02:41 UTC — Observed blocked contract-only commit
  `3829fda` and verified the correction at `9662b6b` in run 51493634808.
- [x] 2026-12-24 02:46 UTC — Recorded both Windows alias failures,
  corrected the fixture and added NTFS file identity checks. Prepared
  independent candidate mode, source and final artifact verification.
- [x] 2026-12-24 02:48 UTC — Verified private dispatch authorization on
  a hosted job. The disabled route skipped machine allocation.
- [x] 2026-12-24 03:00 UTC — Merged qualified PR #2 at `92f7df1`.
  Dispatched a fresh main build with the operator's chosen release scope.
- [x] 2026-12-24 03:11 UTC — Verified the merged revision on all three
  native platforms and a clean offline extraction for each.
- [x] 2026-12-24 03:13 UTC — Published source on the approved commit
  and verified the Zenodo record, both DOIs and 619 exported files.
- [x] 2026-12-24 03:14 UTC — Published the binaries, verified all eight
  downloads and checked capabilities on each hosted platform.
- [x] 2026-12-24 03:16 UTC — Prepared the public record and index in
  `/workdir/cligen-rs` from `origin/main` at `92f7df1` for the protected
  documentation PR from `origin/docs/6.0.0-record`.

## Surprises & Discoveries

Forest's main branch has PR protection without required checks. Its runner
switch is off. CLIGEN is personally owned. Forest groups cannot directly
route this repository today. Three earlier GitHub Releases carry data or
research evidence. The Zenodo hook received two release events for the same
version and deduplicated the second. The current wepppy strict CLIGEN verifier recognizes only
`cligen532` and its random stream contract differs from this port.

The Windows run exposed a hard-link alias that Unix preflight already
caught. File identity checks now protect mapped inputs on both platforms.
Native and offline executable hashes differed. The optimized outputs and
capability probes agreed across source paths. The GitHub and Zenodo
snapshot downloads were byte-identical for this release.

## Decision Log

- 2026-12-23 Pacific — Preserve Apache-2.0, upstream notices, historical
  distribution and production defaults. Reuse Forest's verification steps.
  Use CLIGEN-specific metadata, thresholds and a single packaged role.
- Start with hosted CI so protection never depends on unavailable hardware.
  Zero approvals applies while the owner is the only maintainer.
  Roger Lew is the software author. Use the Forest funding scope and
  separate the I-CREWS acknowledgment from proposed NASA coverage.
- 2026-12-23 Pacific — Keep `rogerlew/cligen-rs` and its URLs. Share the
  physical hosts with Forest using separate disposable CLIGEN runners.
  Target `v6.0.0` for the first software release based on faithful-mode
  parity with the pinned CLIGEN 5.32.3 reference.

- 2026-12-23 Pacific — Operator approved a private repository with
  activation gated, and publication of source and all three verified
  binary packages from the final merge of PR #2. Keep the release on
  hosted infrastructure. Treat hardware activation as a separate task.

## Outcomes & Retrospective

[Execution evidence](../work-packages/20261223-ci-zenodo-governance/artifacts/execution.md)
records effective protection, the blocked PR revision, corrections, clean
offline reconstructions, [publication](../../release/DOIS.md) and native
download tests. The approved release scope is complete. Maintain the
private route in its disabled state until disposable VM isolation and
cleanup are proven. Legacy launcher integration stays deferred.

## Context and Orientation

Work from `/workdir/cligen-rs`. Read `AGENTS.md`, `.agent/PLANS.md` and
the package. Use the [inventory](../work-packages/20261223-ci-zenodo-governance/artifacts/inventory.md)
to inspect Forest at its pinned main revision, and the
[sidecar matrix](../work-packages/20261223-ci-zenodo-governance/artifacts/sidecars.md)
for wepppy. A sidecar is JSON beside a specific executable. It describes
the build, separate from the provenance of each generated climate.
A version DOI identifies one Zenodo release. The concept DOI groups versions.

## Plan of Work

### 1. Bootstrap the pull request path

Dispatch a named topic branch as specified in the package. Verify that
the PR contains this scaffold if it is still local. Prepare
`.github/workflows/ci.yml` for every `pull_request` into `main` and every
push to `main`, including docs changes. Give one Linux job the unique fixed
name `cligen-required`. No path filters or conditional skips on the required
job. Use GitHub-hosted `ubuntu-24.04`, read-only contents, no persisted
checkout credentials, no secrets, bounded timeouts, SHA-pinned actions,
no privileged checkout of PR code and no cache shared across trust levels.
See [Actions security guidance](https://docs.github.com/en/actions/reference/security/secure-use).
Use Rust 1.92.0 initially, rustfmt, Clippy, llvm-tools-preview,
cargo-llvm-cov 0.8.7 and cargo-crap 0.2.2 with locked installs. Keep local
`rust-toolchain.toml` unchanged. Start with all five gates on CI for
simplicity. Run tests locked, retain golden fixtures and report ignored
local-capture tests. Measure time and disk before changing frequency.

Update `AGENTS.md` branch rules, future dispatch examples and
`CONTRIBUTING.md` together. Preserve historical records. Document minimal
reproducers, model units and references, required tests and private handling
of site data and security reports. Draft `CODE_OF_CONDUCT.md` with agreed
contacts, confidentiality, conflict escalation and enforcement responsibility.
No inherited access roster. Check [personal repository permissions](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/repository-access-and-collaboration/permission-levels-for-a-personal-account-repository)
before any separately approved invitation. Verify an accepted role by API.

Merge the reviewed bootstrap PR after checking the run and the resulting
main SHA. If the new workflow needs a second PR to surface, use a real
documentation follow-up. Capture the actual check name and App ID from a
successful recent run before requiring it. [GitHub's check guidance](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks)
describes seven-day eligibility and skipped workflow behavior.

### 2. Protect main and qualify trusted execution

The admin snapshots current policy, diffs the desired settings, then uses
Settings → Branches → classic protection for exact `main`. Require PRs,
zero approvals initially, resolved threads, up-to-date branches and the
observed `cligen-required` check from GitHub Actions. Include administrators.
Disallow force pushes, deletion and bypass. No merge queue, new merge
strategy or extra reviewer gates. Confirm [effective protection](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
by readback and a PR that fails, is corrected, passes and merges. Never
test deletion or force pushing against `main`.

Keep public CI, PRs and release qualification on GitHub-hosted runners.
Share the physical machines with Forest through separate CLIGEN runner
registrations. Leave both Forest groups and their policies unchanged.
[GitHub's security guidance](https://docs.github.com/en/actions/reference/security/secure-use)
explains the risk of untrusted workflows on public repositories. A label
or condition inside a PR-editable workflow cannot enforce host access.

The approved private Actions repository is administrator-controlled.
Public workflows have no scheduling access. Recheck the access list and
demonstrate isolation before registration.
Use a fresh, single-job registration and VM per build. Isolate workspaces,
Cargo caches, credentials and network access from Forest and the host.
No host mounts, private network services, signing keys or deployment tokens.
Destroy the VM and reconcile registration on success, cancellation or failure.

Start with an administrator dispatch in the private repository. A hosted
job resolves the current protected `rogerlew/cligen-rs` main SHA, verifies
a successful `cligen-required` run on that push and selects an allowed
native target. Accept no user-supplied refs, commands or artifacts. Check
out that SHA with read-only access and verify it before running locked
tests and a release build. Reject API errors, unexpected actors, reruns,
forks and stale revisions. Exercise those denials before enabling access.
Record the source SHA, job ID, target and VM disposal. For routine Linux
checks, poll protected main from the same trusted repository after the
manual path passes. Keep this supplemental work independent of PR checks.
If private scheduling or isolation is unavailable, retain hosted builds
and record the outstanding runner condition.

### 3. Specify and rehearse a software release

Set the workspace package version to `6.0.0` in `Cargo.toml` and update
the local package entry in `Cargo.lock` without dependency upgrades before
building release candidates. Match Cargo metadata, producer provenance,
Parquet writer metadata, quality tool identity, sidecars, citation and
Zenodo version to `6.0.0` and the release tag to `v6.0.0`. Preserve the
5.32.3 model reference, all independent schema versions and defaults.
Require all twelve faithful CLI goldens to pass unchanged. Limit the
parity statement to the tested pinned reference. The separate wepppy
K10 behavior remains outside that claim.

Register `docs/specifications/SPEC-EXECUTABLE-METADATA.md` and schemas
in `docs/specifications/README.md` before implementing the query or packager.
Freeze the positive and negative fixtures in the sidecar matrix. Add
`.github/workflows/build.yml` for manual dispatch and `build/**` pushes.
Use a read-only hosted native matrix matching Forest. Exercise
`x86_64-unknown-linux-gnu` on Ubuntu 22.04, `x86_64-pc-windows-msvc` on
Windows 2025 with automatic CRLF conversion off and `aarch64-apple-darwin`
on macOS 26. Recheck image availability. Record compiler host, linker and
target. Use locked tests, release builds and native executable probes.
Check package contents, dependencies and notices. Build all targets from
the same commit and retain run ID, manifest and candidate hashes. Compare
features across targets and require the same golden bytes. Document any
unsupported platform before narrowing the approved target set.

Create `release/source-distribution.md`, `docs/release-checklist.md` and a
tested source builder. Stage the reviewed tree plus locked vendored crates,
Cargo source replacement config, toolchain prerequisites and license texts.
Record inclusions, exclusions, LFS identities and hashes. Keep station
collections and PRISM downloads external. Extract in clean directories and
rebuild without external crate downloads on each target. Compare tests,
outputs and capabilities. Record binary hashes independently. Rehearse
finalization without a release, DOI claim, publication credentials or upload.

### 4. Approve metadata, archive source and verify the handoff

Maintain `docs/software-management.md` with scope by component, preexisting
work, covered enhancements, rights, restrictions, approved acknowledgment
and disclaimer, responsible contacts, deadlines and links to public evidence.
PI and university review award amendments, management plan, reporting,
software catalog, disclosure and data duties separately. Record a public
applicability decision and keep supporting private receipts institutionally.
Prepare a CLIGEN-specific `NOTICE`, `README.md` citation and `CITATION.cff`
1.2.0 with approved creators, repository, license, model references and
release version/date only when known. Preserve `CREDITS.md` including AI
disclosure. Validate CFF and check it against Cargo and release notes.
Prefer CFF alone. [Zenodo ignores CFF if .zenodo.json is present](https://help.zenodo.org/docs/vcs/describe-software/).
If structured grants require both, validate parity before tagging.

After all metadata and source edits, repeat qualification on the final
merged commit. Invalidate candidate hashes after any edit. Match the trusted
workflow path, successful run ID and head SHA to the release commit,
vendored source revision, generated GitHub snapshot and peeled tag. Verify
the GitHub-generated archive for the exact SHA before publication.
Stop on unclear rights, missing required fixtures, ambiguous pointers or
metadata conflicts. Review the automatic snapshot separately from the
vendored source. If unsuitable, plan an approved alternate deposition
before triggering the hook. Confirm that release mutability still permits
the proposed asset sequence. Obtain explicit operator approval for tag,
commit, assets and publication. Publish one [GitHub software release](https://help.zenodo.org/docs/vcs/archive-software/vcs-upload/)
with the verified offline source and instructions. A draft is for rehearsal.
Verify the downloaded Zenodo record against repository, tag, peeled commit,
authors, version, license and actual archive contents. Record version DOI,
concept DOI and separate archive hashes. Demonstrate the archived build
inputs match the qualified tree or reconstruct with the corresponding
locked dependencies and repeat native checks. Never assume attached
assets are included in the deposit.

Only after deposit verification, finalize any authorized binaries without
changing candidate executables. Include notices, source instructions,
citation, notes and sidecars. Verify anonymous downloads against `SHA256SUMS`
and rerun native probes. Store a per-tag record in `release/records/` and
generate `release/DOIS.md` by follow-up PR. Keep the verified concept DOI
in the README and use version DOIs for reproducibility. Retain evidence
outside expiring workflow artifacts.

## Concrete Steps

From the CLIGEN root, refresh the inventory readback and run the following.
Require a clean candidate checkout on the approved base.

```sh
git status --short --branch
git ls-remote origin refs/heads/main
rustc -vV
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov --workspace --lcov --output-path target/lcov.info
cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above
```

For the bootstrap PR, substitute its number for `NUMBER`. Record the tested
SHA, check issuer, conclusion and admin enforcement. Use the merged or
tested merge SHA if GitHub reported checks there.

```sh
repo=rogerlew/cligen-rs
gh pr checks NUMBER --repo "$repo"
sha=$(gh pr view NUMBER --repo "$repo" --json headRefOid --jq .headRefOid)
gh api "repos/$repo/commits/$sha/check-runs" --jq '.check_runs[] | [.name,.app.id,.conclusion,.head_sha]'
gh api "repos/$repo/branches/main/protection"
gh api "repos/$repo/rules/branches/main"
```

After the source builder and query exist, use each extracted bundle root
with the target's native toolchain and a fresh empty Cargo home. On Windows
use Bash and append `.exe` to the executable. Retain stdout for comparison.

```sh
export CARGO_HOME="$(mktemp -d)"
cargo test --workspace --frozen
cargo build --release --frozen --bin cligen
target/release/cligen capabilities --json
```

## Validation and Acceptance

Observe a docs-only PR check, blocking failure and successful correction,
administrator enforcement, no untrusted self-hosted allocation, a disabled private
route pending VM isolation, three clean offline reconstructions, truthful sidecars,
anonymous verified downloads, reconciled citation and per-version evidence.
An ignored local replay stays identified as ignored. No release or change
to defaults follows from a passing build.

## Idempotence and Recovery

Compare current policy and check names to the saved readback before retry.
Repair a broken check via PR. If locked out, an authorized administrator
restores only the affected setting from the snapshot and records recovery.
For unavailable hardware suspend private dispatch and polling, cancel jobs
and remove outstanding CLIGEN registrations. Verify VM disposal and keep
hosted checks running. Isolate compromised machines. Clean
only disposable directories created by the job. Before retrying publication,
reconcile the existing tag, release ID, asset hashes, webhook delivery and
Zenodo record. Resume the same identity where possible. Never move a tag,
overwrite issued bytes or create a duplicate deposit. Stop promotion on
mismatch and obtain a new approved release for changed content.

## Artifacts and Notes

Store sanitized settings before and after, workflow links, routing evidence,
review findings, rights decisions and gate summaries in the package's
`artifacts/`. Use `release/records/` for durable public release evidence.

## Interfaces and Dependencies

GitHub Actions and branch protection, isolated runner provisioning, Zenodo
release ingestion, Git LFS, Cargo.lock and platform toolchains are external
dependencies. Keep the executable contract independent of the runspec,
climate provenance and downstream launcher. No new generation profile.

Revision 2026-12-23 — Created from operator direction, Forest main and
the GitHub audit. Added executable discovery and wepppy validation scope.
Review clarified how the scaffold reaches main and tied fresh native and
offline evidence to the final metadata-complete release commit.

Revision 2026-12-23 — Recorded the 6.0.0 software release target and scoped
parity claim. Replaced the proposed organization transfer and group routing
with separate registrations on the same physical machines.

Revision 2026-12-23 — Recorded PR enforcement, hosted qualification and
review corrections. The first Windows builds exposed an absent hard-link
guard and premature normalization of test paths. The host owner approved
private scheduling with activation gated on disposable VM isolation.

Revision 2026-12-24 UTC — Recorded the approved publication scope, verified
archive, executable receipts and explicit deferral of runner activation.
The documentation follow-up preserves the release commit and tag.
