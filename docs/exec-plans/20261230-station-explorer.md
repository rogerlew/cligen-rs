# Combined climate station explorer

## Purpose / Big Picture

A user can find GHCN and SNOTEL records on one map, inspect the observations behind a particular monthly statistic and compare nearby stations over the same dates. The [specification](../specifications/SPEC-STATION-EXPLORER.md) defines the site and package acceptance tests. This plan coordinates the work. Each implementation package gets a dated directory under `docs/work-packages/` with fixtures, gates, review and disposition.

## Progress

- [x] 2026-12-30 01:46 UTC — Inspected the US 2027 explorer and both research archives. Recorded the [inventory](../work-packages/20261230-station-explorer-design/artifacts/inventory.txt) and design.
- [x] 2026-12-30 01:55 UTC — [Q0](../work-packages/20261230-station-explorer-q0/package.md) produced the catalog, field dictionary and verified archive adapters.
- [x] 2026-12-30 02:16 UTC — [Q1](../work-packages/20261230-station-explorer-q1/package.md) publishes 215,208 monthly evidence records.
- [x] 2026-12-30 02:11 UTC — [E0](../work-packages/20261230-station-explorer-e0/package.md) links the searchable 854-station directory to the offline map.
- [x] 2026-12-30 02:29 UTC — [E1](../work-packages/20261230-station-explorer-e1/package.md) connects all 854 station profiles to climate plots, monthly evidence and Q2.
- [x] 2026-12-30 02:28 UTC — [Q2](../work-packages/20261230-station-explorer-q2/package.md) links applicable routes to 24 independent cohort results.
- [x] 2026-12-30 02:43 UTC — Restored the [US 2027 station and directory conventions](../work-packages/20261230-station-explorer-consistency/package.md) and verified the complete-year summaries.
- [x] 2026-12-30 03:00 UTC — Added [Guide, Methods and About](../work-packages/20261230-station-explorer-reader/package.md) with a fresh-reader review and checked links and examples on desktop and mobile.
- [x] 2026-12-31 01:06 UTC — [Refreshed Q0–Q2 and E0–E1](../work-packages/20261231-station-explorer-refresh/package.md) from the 1,729-station B5 pair.
- [x] 2026-12-31 01:12 UTC — [Q3](../work-packages/20261231-station-explorer-q3/package.md) retains descriptive evidence after independent review of all 21 parameters.
- [x] 2026-12-31 01:21 UTC — [E2](../work-packages/20261231-station-explorer-e2/package.md) adds calendar drill-down, hourly traces and Parquet downloads.
- [ ] E3 — Compare stations using explicitly aligned data.
- [ ] E4 — Verify a reproducible static release candidate.

## Surprises & Discoveries

Both archives support the same six weather mask bits but use different meanings for review. A SNOTEL station may have almost all daily precipitation totals locally constrained while lacking direct measurements of timing. The two sources therefore need distinct adapters. Only Porter Canyon has complete direct precipitation days in the SNOTEL observed baseline.

Current-day precipitation masks missed preceding-day fills in 159 GHCN transition cells. Q2 checks both dates. A rejected pulse at a SNOTEL site affects only that date. The other eligible outages in the month retain their evidence.

## Decision Log

Reuse US 2027 renderers, styles and interaction patterns for every station explorer view. Keep its six-link directory and one-click navigation. Follow the seasonal summary with the monthly matrix and selected line chart. Keep network identity visible through shape and color. Preserve the original DuckDB files. Expose support counts first. Decide grading separately with independently reviewed evidence. Use the station's available local record within 1996–2025.

## Outcomes & Retrospective

The refresh retained the 854 original stations and added 875 GHCN sites. Each of the 435,708 monthly cells has descriptive evidence. There are 219,396 cells with at least one validation link, including 150,156 with partial coverage. Q3 confirmed that these tests cannot grade monthly accuracy. E2 covers 37,837 station-years. No public deployment is authorized.

## Context and Orientation

Start from the repository root on `feat/ghcn`. Use the [B5 pair](../work-packages/20261230-cligen-build-b5/package.md) pinned by the [refresh](../work-packages/20261231-station-explorer-refresh/package.md). Use `tools/pages/static/index.html`, `app.js` and `guide.htm` in that directory as UI references. Place new offline build code under `research/ghcn-rs/station-explorer/` and static sources under `tools/station-explorer/`. Keep the US 2027 build and deployment untouched.

## Plan of Work

**First milestone — find a station and inspect a value.** Q0 produces a common catalog and field dictionary. Check source identities and reproduce the inventory below. Q1 and E0 can run independently once it passes. Test search for Niwot and Boulder 14 W, which lie within 400 m of one another. E1 joins the results. Open Porter Canyon's July precipitation cell, reload its link and check that measured daily support and reconstructed hourly timing remain distinguishable.

**Evidence milestone — understand the limits.** After Q1, Q2 associates validation receipts with matching network, variable, reconstruction route and gap class. Exercise a supported route and a case without applicable evidence. Q3 tests proposed rules separately. Record exclusions and require independent review before applying a grade. If the evidence cannot support grades, close that decision explicitly and continue with the descriptive matrix.

**Record and comparison milestone — evaluate nearby sites.** E2 expands an E1 profile into a calendar and hourly trace. Check the two missing primary controls at Porter Canyon on July 14–15, 2024. E3 aligns station records. Compare Niwot and Boulder 14 W, inspect the matched denominators and reproduce the values independently against the two databases. Include separate fixtures with different offsets and no shared dates.

**Release milestone — reproduce the site.** E4 rebuilds the site from pinned archives in a clean directory, compares output manifests and exercises bookmarks, data downloads and unavailable versions. Test with external network requests blocked. Record the site size and initial requests. Archive the evidence before any hosting decision.

## Concrete Steps

From the repository root with the pinned local B5 releases, DuckDB 2.0.1 and Playwright available, run the following commands.

```sh
x=research/ghcn-rs/station-explorer
bash "$x/verify.sh"
bash "$x/evidence/replay.sh"
bash "$x/validation/replay.sh"
bash "$x/record/replay.sh"
bash docs/work-packages/20261231-station-explorer-q3/replay.sh
node tools/station-explorer/build.cjs
node tools/station-explorer/verify.cjs
node tools/station-explorer/verify-records.cjs
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Each replay checks the frozen receipts. The historical design inventory refers to the earlier 854-station archives. Use the refresh fixtures for current comparisons.

## Validation and Acceptance

Apply [repository gates and review policy](../../AGENTS.md#independent-agent-review-and-disposition) to each package, including independent review of numerical or grading changes. Supplement the repository checks with tests in affected Rust workspaces. Use the [package tests](../specifications/SPEC-STATION-EXPLORER.md#work-packages) to verify browser behavior and archive parity. Capture desktop and mobile evidence, including an unchanged US 2027 page. No unmasked release data enters model evaluation.

## Idempotence and Recovery

Open both archives read-only. Write generated files beneath the active package's ignored `raw/` directory in a new staging folder. Validate hashes and coverage before promoting a version. A retry may reuse only assets with matching source and policy identities. Retain the last verified version and remove only disposable staging files from the current run. Missing inputs must direct the operator to the corresponding source package.

## Artifacts and Notes

Keep small receipts, fixture identifiers, review findings and release manifests with their owning packages. Exclude databases, local paths, bulk downloads and generated station bundles from version control.

## Interfaces and Dependencies

[Station explorer contract](../specifications/SPEC-STATION-EXPLORER.md) · [GHCN climate schema](../specifications/SPEC-STATION-CLIMATE.md) · [SNOTEL climate schema](../specifications/SPEC-SNOTEL.md#porter-canyon-reconciliation). The build uses Rust and DuckDB. The site opens directly from disk or from static HTTP assets.

Revision 2026-12-30 — Established the design and parallel work sequence. Added the verified Q0 read model, then completed Q1 and E0 in parallel. Completed E1 and Q2 in parallel and verified both builds against the frozen archives. Restored US 2027 navigation and the seasonal station summary after user review. Added the US 2027 reading pages after reviewing the terminology with a fresh reader. E2 and Q3 are ready to start.

Revision 2026-12-31 — Rebased the local explorer on B5, added year-partitioned records and closed Q3 with descriptive evidence. E3 is next.
