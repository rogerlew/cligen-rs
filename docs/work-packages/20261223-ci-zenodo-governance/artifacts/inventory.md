# Read-only inventory

Inspected 2026-12-23 Pacific (2026-12-24 UTC). GitHub readback used an
administrator account on both repositories. Recheck before changing policy.
No access tokens, webhook endpoints, runner hosts or private contacts belong
in the evidence.

## Ran — GitHub and Git

| Observation | CLIGEN | WEPP-Forest |
| --- | --- | --- |
| Public repository, default `main` | [rogerlew/cligen-rs](https://github.com/rogerlew/cligen-rs/tree/3d0980efc610c70bb87aafdf9662f426ee212a18) at `3d0980efc610c70bb87aafdf9662f426ee212a18` | [wepp-in-the-woods/wepp-forest-rs](https://github.com/wepp-in-the-woods/wepp-forest-rs/tree/46a71e61447d2da7e3290ef2eb051d0a99aeaf71) at `46a71e61447d2da7e3290ef2eb051d0a99aeaf71` |
| Classic `main` protection | HTTP 404 “Branch not protected”, rulesets empty | PR required with zero approvals, administrators included, conversations resolved, force push and deletion disabled, no required checks |
| Effective branch rules from rulesets | Empty | Empty |
| Actions | Enabled, all actions allowed, default read, PR approval disabled, zero workflows | Same permissions, [latest inspected CI run](https://github.com/wepp-in-the-woods/wepp-forest-rs/actions/runs/51421933205) used hosted Ubuntu |
| Repository runner listing | 0 | 0, `WEPP_MAIN_RUNNERS_READY=false`, repository `WEPP_SELF_HOSTED_ENABLED` absent |
| Access | Owner `rogerlew` only | Six admins and one read role, no implied CLIGEN access |

The runner reviewer received HTTP 403 for the Forest organization group
listing. This leaves group provisioning unknown. The [group policy](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/46a71e61447d2da7e3290ef2eb051d0a99aeaf71/docs/dev-infrastructure.md)
currently names Forest workflows alone. GitHub [scopes organization runners](https://docs.github.com/en/actions/concepts/runners/self-hosted-runners)
to repositories within the organization and [warns about public repositories](https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/manage-access).
Labels alone cannot grant access or enforce trust.

CLIGEN has one active Zenodo web hook subscribed to `release`. No delivery
or DOI is established by this check. Immutable releases were disabled.
Three published releases exist, `prism-normals-2026.07` (2 assets),
`station-db-2026.07` (6) and `q3-evidence-2026.07` (1). Preserve them.
[Zenodo ingests new releases](https://help.zenodo.org/docs/vcs/enable-repository/).
A tag naming convention alone cannot separate future data from software.

Repeat these GETs from the CLIGEN root, with the appropriate account.

```sh
for repo in rogerlew/cligen-rs wepp-in-the-woods/wepp-forest-rs
do
  gh api "repos/$repo" --jq '[.visibility,.default_branch,.permissions.admin]'
  gh api "repos/$repo/branches/main/protection"
  gh api "repos/$repo/rules/branches/main"
  gh api "repos/$repo/actions/permissions"
  gh api "repos/$repo/actions/permissions/workflow"
  gh api "repos/$repo/actions/runners" --jq .total_count
  gh api "repos/$repo/actions/variables" --jq '.variables[] | select(.name=="WEPP_MAIN_RUNNERS_READY" or .name=="WEPP_SELF_HOSTED_ENABLED") | {name,value}'
  gh api "repos/$repo/collaborators" --paginate --jq 'group_by(.role_name)|map({role:.[0].role_name,count:length})'
done
repo=rogerlew/cligen-rs
gh api "repos/$repo/rulesets"
gh api "repos/$repo/actions/workflows" --jq .total_count
gh api "repos/$repo/hooks" --jq '.[]|{name,active,events,zenodo:(.config.url//""|contains("zenodo.org"))}'
gh api "repos/$repo/immutable-releases"
gh api "repos/$repo/releases" --jq '.[]|{tag_name,draft,prerelease,assets:(.assets|length)}'
git ls-remote origin HEAD
git -C /workdir/wepp-forest-rs ls-remote origin refs/heads/main
git lfs ls-files -l --json | python3 -c 'import json,sys; f=json.load(sys.stdin)["files"]; print(len(f),sum(x["size"] for x in f))'
git ls-tree -rl HEAD | awk '{total+=$4}END{print total}'
```

## Static — consequences for this port

- Use Forest `origin/main` at the pinned revision. Its checked-out feature
  branch lacked the merged protected-main routing. Inspect with
  `git -C /workdir/wepp-forest-rs show 46a71e61:.github/workflows/ci.yml`.
  Read `build.yml`, `trusted-native.yml`, `docs/dev-infrastructure.md`,
  `docs/requirements/release-framework.md`, `release/source-distribution.md`,
  `tools/release_sidecars.py` and `release/README.md` at that same revision.
- Moving CLIGEN affects `Cargo.toml`, `crates/cligen/src/provenance.rs` and
  `crates/cligen/schemas/provenance-v1.schema.json` (constant repository),
  `crates/cligen/src/stations/manifests.json` and
  `crates/cligen/src/prism/distribution.json` (asset URLs). Require migration
  tests for old provenance, downloads and hashes, existing citations, webhook
  delivery and DOI continuity. Do not assume redirects preserve all clients.
- The tree at `3d0980e` totals 375,482,983 Git blob bytes when counted by
  path. 141 LFS pointers refer to 351,480,588 bytes. [GitHub defaults to
  pointers in source archives](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/managing-git-lfs-objects-in-archives-of-your-repository).
  Actual archive contents remain to be measured. Check `.gitattributes`,
  `references/open-access/README.md` and its manifest (17 PDFs including a
  CC BY-NC-ND 3.0 paper), `crates/cligen/tests/fixtures/stations/au-2026.07.1.tar.gz`
  and observed fixture terms. Cargo's package exclusion does not govern a
  GitHub archive. Inventory automatic and curated archives independently.
- Preserve `LICENSE`, `CREDITS.md`, `reference/cligen532/PROVENANCE.md`,
  `crates/cligen/src/libm_pinned.rs` and both texts under `docs/work-packages/`,
  `20260709-rng-deviates-port/artifacts/arm-optimized-routines-LICENSE.txt`
  and `20260709-par-monthlies-port/artifacts/fdlibm-sunpro-LICENSE.txt`.
  Retain the test inputs under `20260709-golden-fixture-harness/artifacts/`.
  Inventory redistributed dependencies including platform-specific crates.
- Forest's [software management plan](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/46a71e61447d2da7e3290ef2eb051d0a99aeaf71/docs/software-management.md)
  describes proposed NASA SMD coverage under 80NSSC26K0800 and separate
  I-CREWS credit under NSF OIA-2242769. CLIGEN's
  [computing guide](../../../c3-lemhi-gpu-computing-for-agents.md) documents
  I-CREWS priority on Lemhi. Neither establishes a CLIGEN award deliverable.
  Check the executed award, approved plan and [agency guidance](https://science.nasa.gov/researchers/science-information-policy/)
  with the PI. Keep private institutional evidence outside the repository.
