# Scaffold review and evidence

Reviewed 2026-12-23 Pacific on local `main` based at `3d0980e`.
Three independent agents inspected the repository and its precedents.
The consumer analysis and validation were separate assignments to two
of those agents. All reviewer work was read-only.

## Review dispositions

| Reviewer | Finding | Resolution in the scaffold |
| --- | --- | --- |
| `input_review` — GitHub and runner access | The personal repository cannot select Forest's organization groups. The group API was inaccessible and the routine flag was off. Direct-main guidance and skipped paths would conflict with a required check. | Bootstrap an unconditional hosted job, merge revised guidance, verify App and check identity, then protect main. The operator selected hardware reuse with separate CLIGEN runners. |
| `output_review` — credit and award applicability | Lemhi priority and Forest's funding record cannot establish CLIGEN support. Contributor credit, authorship and repository access have different owners. | Scope review by PI and university, CFF and conduct contacts subject to confirmation. Keep CLIGEN credits and licensing. No copied roster or award statement. |
| `release_review` — source and native qualification | Three data releases, LFS, third-party articles and station fixture bytes complicate automatic archiving. Moving owners affects stable provenance and URLs. | Require separate inventory for the automatic archive and offline bundle. Preserve the existing assets and repository owner. |
| `input_review` — wepppy trace | Strict basename, legacy invocation, K10, modified stations, PRN, log guards and postprocessing constrain dispatch. | Added [consumer matrix and proposed JSON](sidecars.md) with precise feature limits. No launcher changes. |
| `output_review` — independent validation | Confirmed both wepppy revisions and challenged the matrix against local Rust and Forest. Lists alone could imply invalid combinations. Existing text edits invalidate companion hashes. | PASS for proposed inventory, HOLD for drop-in use. Added profile constraints, immutable output sets, exact types and explicit exclusions. Final draft review clarified manifest array order, units and quality defaults. |
| `release_review` — draft recheck | A local scaffold could be lost at bootstrap. Metadata edits could invalidate a candidate. | Carry the scaffold into the first PR and requalify the final merged revision including citation and notices. Match the tagged tree, run identity, offline source and downloaded archive. |

## Ran — integrator

From `/workdir/cligen-rs` with Rust 1.92.0, using the same production and
test sources as the package base. Only Markdown changed in this scaffold.

| Command or check | Result |
| --- | --- |
| `cargo fmt --check` | PASS |
| `cargo clippy --all-targets -- -D warnings` | PASS |
| `cargo test` | PASS, 238 passed, 10 ignored, 0 failed. Local capture replays remain ignored. |
| Read-only GitHub API and source inventory | [Recorded separately](inventory.md). No remote writes. |
| Parse example JSON, check local links and `git diff --cached --check` | PASS |

The conditional coverage and CRAP gates did not apply to this documentation
change. The GitHub checks, branch policy, runner isolation, release matrix,
sidecar probe, consumer execution, offline rebuild and Zenodo deposit checks
are future acceptance tests. No release, transfer, collaborator change,
award assertion or downstream integration was attempted.
