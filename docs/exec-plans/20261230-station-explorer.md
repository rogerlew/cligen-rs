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
- [ ] Q3 — Record the grading decision after independent review.
- [ ] E2 — Inspect station records down to individual hours.
- [ ] E3 — Compare stations using explicitly aligned data.
- [ ] E4 — Verify a reproducible static release candidate.

## Surprises & Discoveries

Both archives support the same six weather mask bits but use different meanings for review. A SNOTEL station may have almost all daily precipitation totals locally constrained while lacking direct measurements of timing. The two sources therefore need distinct adapters. Only Porter Canyon has complete direct precipitation days in the SNOTEL observed baseline.

Current-day precipitation masks missed preceding-day fills in 159 GHCN transition cells. Q2 checks both dates. A rejected pulse at a SNOTEL site affects only that date. The other eligible outages in the month retain their evidence.

## Decision Log

Reuse US 2027 renderers, styles and interaction patterns for every station explorer view. Keep its six-link directory and one-click navigation. Follow the seasonal summary with the monthly matrix and selected line chart. Keep network identity visible through shape and color. Preserve the original DuckDB files. Expose support counts first. Decide grading separately with independently reviewed evidence. Use the station's available local record within 1996–2025.

## Outcomes & Retrospective

The design milestone records existing coverage and defines proposed behavior. Q0 verified a byte-identical replay of the combined bundle. E0 works locally on desktop and mobile. Q1 supplies counts, source distinctions and denominators. E1 displays those records and Q2 limitations. Independent review matched 1,260 assembled values and their observed baselines to Q1 across five stations. Q2 found applicable component evidence for 108,031 cells, including 70,232 with partial coverage. Guide, Methods and About explain how the two networks supply each statistic and why the observed and assembled samples may differ. No grading policy or public deployment is in place. At E4 compare the delivered views with the three tasks in the purpose, record any missing evidence and link each package's final disposition.

## Context and Orientation

Start from the repository root on `feat/ghcn`. See [GHCN](../work-packages/20261229-station-national/package.md) and [SNOTEL](../work-packages/20261230-snotel-porter/package.md) for the two local archives. Use `tools/pages/static/index.html`, `app.js` and `guide.htm` in that directory as UI references. Place new offline build code under `research/ghcn-rs/station-explorer/` and static sources under `tools/station-explorer/`. Keep the US 2027 build and deployment untouched.

## Plan of Work

**First milestone — find a station and inspect a value.** Q0 produces a common catalog and field dictionary. Check source identities and reproduce the inventory below. Q1 and E0 can run independently once it passes. Test search for Niwot and Boulder 14 W, which lie within 400 m of one another. E1 joins the results. Open Porter Canyon's July precipitation cell, reload its link and check that measured daily support and reconstructed hourly timing remain distinguishable.

**Evidence milestone — understand the limits.** After Q1, Q2 associates validation receipts with matching network, variable, reconstruction route and gap class. Exercise a supported route and a case without applicable evidence. Q3 tests proposed rules separately. Record exclusions and require independent review before applying a grade. If the evidence cannot support grades, close that decision explicitly and continue with the descriptive matrix.

**Record and comparison milestone — evaluate nearby sites.** E2 expands an E1 profile into a calendar and hourly trace. Check the two missing primary controls at Porter Canyon on July 14–15, 2024. E3 aligns station records. Compare Niwot and Boulder 14 W, inspect the matched denominators and reproduce the values independently against the two databases. Include separate fixtures with different offsets and no shared dates.

**Release milestone — reproduce the site.** E4 rebuilds the site from pinned archives in a clean directory, compares output manifests and exercises bookmarks, data downloads and unavailable versions. Test with external network requests blocked. Record the site size and initial requests. Archive the evidence before any hosting decision.

## Concrete Steps

From the repository root, with the existing archives and DuckDB 2.0.1, verify the design snapshot.

```sh
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
audit=docs/work-packages/20261230-station-explorer-design/artifacts
duckdb -list :memory: < "$audit/inventory.sql" | diff -u "$audit/inventory.txt" -
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

An empty diff confirms the snapshot counts and example identities. Run `bash research/ghcn-rs/station-explorer/verify.sh` to build or verify the ignored Q0 bundle. Run `bash research/ghcn-rs/station-explorer/evidence/replay.sh` for Q1. Run `bash research/ghcn-rs/station-explorer/validation/replay.sh` for Q2. Build E1 with `node tools/station-explorer/build.cjs` and run `node tools/station-explorer/verify.cjs` with Playwright available. Create the dated E2 and Q3 packages from `docs/work-packages/templates/package.md`. Before numerical work, pin the local-date transforms, expected observed and masked counts, first and last hours, leap dates, incomplete periods and eligibility rules. Record the executable build and test commands as each implementation lands.

## Validation and Acceptance

Apply [repository gates and review policy](../../AGENTS.md#independent-agent-review-and-disposition) to each package, including independent review of numerical or grading changes. Supplement the repository checks with tests in affected Rust workspaces. Use the [package tests](../specifications/SPEC-STATION-EXPLORER.md#work-packages) to verify browser behavior and archive parity. Capture desktop and mobile evidence, including an unchanged US 2027 page. No unmasked release data enters model evaluation.

## Idempotence and Recovery

Open both archives read-only. Write generated files beneath the active package's ignored `raw/` directory in a new staging folder. Validate hashes and coverage before promoting a version. A retry may reuse only assets with matching source and policy identities. Retain the last verified version and remove only disposable staging files from the current run. Missing inputs must direct the operator to the corresponding source package.

## Artifacts and Notes

Keep small receipts, fixture identifiers, review findings and release manifests with their owning packages. Exclude databases, local paths, bulk downloads and generated station bundles from version control.

## Interfaces and Dependencies

[Station explorer contract](../specifications/SPEC-STATION-EXPLORER.md) · [GHCN climate schema](../specifications/SPEC-STATION-CLIMATE.md) · [SNOTEL climate schema](../specifications/SPEC-SNOTEL.md#porter-canyon-reconciliation). The build uses Rust and DuckDB. The site runs from static HTTP assets.

Revision 2026-12-30 — Established the design and parallel work sequence. Added the verified Q0 read model, then completed Q1 and E0 in parallel. Completed E1 and Q2 in parallel and verified both builds against the frozen archives. Restored US 2027 navigation and the seasonal station summary after user review. Added the US 2027 reading pages after reviewing the terminology with a fresh reader. E2 and Q3 are ready to start.
