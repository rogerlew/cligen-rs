# US 2027 · Scientific notebook, precipitation revision and release replay

Status: EXECUTED-HOLD-DEPLOYMENT · 2026-12-24 · Mixed

## Objective and authority

Connect a station to the evidence behind its estimates and reproduce a pinned
project after an explicit upgrade. Operator requested B5a, B5b and B6 as one
package. Follow [the contract](../../specifications/SPEC-US-2027-B6.md),
[plan](../../exec-plans/20261224-us-2027-b5a-b6.md) and B1–B5 safeguards.
Preserve existing releases, production defaults, generator behavior and
A4d-STOCH and independent calibration holds.

## Scope and plan

1. Freeze fixtures and method. Publish a chronological notebook and Daymet
   investigation with the explorer, separating exploratory from tested claims.
2. Test the no-Daymet precipitation revision on fit only. Apply to grids,
   measure coverage, discrepancy and fixed-grade changes. Retain regressions.
3. Stage both opt-in snapshots, verify imports, project replay and Pages
   builds. Keep restricted material local. Document external dependencies.

## Data calendar and missingness preflight

Ran B3 preflight before scientific work. [Receipt](artifacts/preflight.json)
matches B3. Use proleptic Gregorian [1991-01-01, 2021-01-01), 10,958 dates.
[Daymet](../../specifications/SPEC-A10-CORPUS.md) retains February 29, lacks
eight leap-year December 31 dates, has 10,950 labels and 10,942 adjacent pairs.
See [mask rules](../../specifications/SPEC-US-2027-B3.md#sampling-and-variables).
Use B1 pinned counts and B3 tests for missing leap days, window boundaries
and the gridMET cutoff. A complete year requires all twelve months.

## Execution, gates and exit

rogerlew/cligen-rs, research/us-2027-b5a-b6 only. Stack on bba3c4d
because origin/main (329953b) lacks the required B1–B5 series. No merge.
Require cargo fmt --check, cargo clippy --all-targets -- -D warnings,
cargo test, reproducible numerical and release builds, interactive checks,
source review and failed-input tests. Record release holds separately
from scientific eligibility. See [artifacts](artifacts/).

## Execution and disposition

**B5a complete.** The static notebook adds daymet.html, decisions.html,
releases.html and a linked B3.2 station comparison. The [approved public
file list](artifacts/site.json) excludes the private research tree.

**B5b executed, promotion failed.** [Results](artifacts/results.md) show
the threshold reversal and coverage loss. B3.2 excludes Daymet before all
rain calculations. The experiment is opt-in. Preserve the sealed evidence.

**B6 staged, deployment held.** [Verification](artifacts/verification.md)
and the [runbook](artifacts/replay.md) cover both releases and project
readback. The operator data directory B6-1/verified contains staged (the
site with verified downloads), public (no downloads), approved (the two
release files only) and full (private B4 detail). GitHub Pages is disabled
and the repository has no registered self-hosted runner. Integrate B1–B5
first, then open the isolated package PR against main. Require current
cligen-required, resolve review threads and leave integration to the
operator. Deploy only after runner isolation and release review. Compare
the live downloads and both original station URLs before closing B6.
