# AGENTS.md

Conventions and validation gates for coding agents working in cligen-rs.

## Posture

Read [docs/decisions/0001-source-code-authority-port.md](docs/decisions/0001-source-code-authority-port.md)
before touching generator code. The vendored Fortran is the faithful-mode
specification. Port fidelity questions are answered by reading
`reference/cligen532/cligen.f`, not by intuition or external CLIGEN
documentation.

## Hard rules

The normative elaboration of these rules — naming, symbol glossaries,
attribution headers, Fortran state-translation patterns, numerics
discipline — is
[docs/standards/rust-scientific-coding-standard.md](docs/standards/rust-scientific-coding-standard.md);
read it before writing port code. Summary:

- **Never enable fast-math** or float-reordering optimizations, anywhere.
- **Respect the precision map**: faithful-mode code uses f32 where the
  Fortran uses REAL*4 and f64 exactly where the source declares double
  precision. Do not "upgrade" widths in faithful paths.
- **Transcendentals in faithful paths** go through pinned
  implementations — f64 via the `libm` crate, f32 via
  `cligen::libm_pinned` — never `std` float methods. New faithful-path
  transcendentals are adjudicated empirically against captured
  reference values first (standard §1.3).
- **`reference/cligen532/` is read-only.** Fixes go upstream; refreshes
  update PROVENANCE.md.
- **Extensions declare themselves**: new behavior lives behind a
  generation profile and appears in output provenance. No silent
  divergence from faithful mode.
- Fail closed on malformed input; no inferred defaults for missing
  parameters.

## GHCN imputation and external comparisons

- Develop the hourly engine independently in Rust. For meteorological
  source references, verify a permissive license for the exact files and
  revision first. Record attribution and obligations in the
  [work package](docs/work-packages/20261228-ghcnh-imputation/package.md).
- Do not inspect WEPPCLIFF-Python MICE or PHIGI source, local adapters,
  patches or implementation descriptions. Exclude them from searches,
  indexing, reviews and model development. Do not run historical comparison
  scripts or import the comparator in development or CI.
- Every WEPPCLIFF-Python comparison or retry requires a **fresh agent**
  without inherited conversation or implementation context. Follow the
  [isolated dispatch](docs/work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md).
  Treat the comparator as a black box. The runner submits private predictions
  to the scorer or a failure code to the gate. Only validated aggregate
  receipts reach developers. Never relay implementation details.
  This instruction supersedes earlier pilot replay directions.

## Workflow

- Work runs as work packages: `docs/work-packages/YYYYMMDD-<slug>/`
  (template in `docs/work-packages/templates/`). Fixture/spec work precedes
  implementation where either applies.
- Specs for any new interface surface go in `docs/specifications/`
  (registry in its README) with or before the implementing code.
- **Branch discipline**: start from current `origin/main` in cligen-rs.
  Dispatches name the repository, base and topic push target. Use a focused
  topic branch, push only to that branch and integrate by pull request to
  `main`. If no target is supplied, use a descriptive topic branch for the
  package and state its name. Never push directly to main. Resolve review
  threads and require the current GitHub Actions `cligen-required` check.
  Historical direct-main instructions describe earlier packages only.
- Completed roadmap items move from `docs/ROADMAP.md` to the work-package
  catalog.
- Multi-package, multi-hour, or operationally stateful changes use one living
  ExecPlan under `docs/exec-plans/`, maintained according to
  [`.agent/PLANS.md`](.agent/PLANS.md). The ExecPlan coordinates packages but
  does not replace their independent authority, evidence, or terminal state.

## Minimal changes for targeted requests

Preserve existing behavior and appearance by default. For a targeted
refinement, the requested change defines the scope of autonomous work.

- Identify what should change and what must stay the same before editing.
  A scoring correction leaves the grading scale, map, charts and controls
  intact unless the operator asks to change them.
- Preserve colors, typography, spacing, layout, marker shapes, fills, sizes,
  line weights and dash patterns outside the requested change.
- When asked to match an existing convention, inspect and reuse its
  implementation. For example, changing how historical points appear
  must leave estimated points and other series unchanged.
- Keep adjacent improvements as suggestions. Implement them only when
  requested. Keep independent refinements in separate, reversible commits
  where practical.
- For visible changes, capture before and after screenshots with the same
  data, selection, viewport and interaction state. Compare affected views
  and an unchanged example at desktop and mobile widths. Before deployment,
  investigate unexpected differences and revert unintended changes.
- Review the final diff against the request. Every change must support
  the requested outcome or its verification.

## Autonomy and campaign continuity

Agents are expected to advance the operator's scientific objective, not merely
administer the current package. Apply the repository's safeguards without
turning them into avoidable handoffs.

- Before declaring a package blocked or asking what comes next, inspect the
  roadmap, the package catalog, recent related packages and dispositions, and
  relevant git history. Established campaign decisions and transition patterns
  are working context, not questions to return to the operator.
- Treat an instruction to scaffold or execute a campaign stage as authority to
  perform its ordinary, reversible, in-repository follow-through: complete the
  evidence record, update the roadmap and catalog, and scaffold or execute the
  directly required bounded corrective successor when the intended scientific
  stage remains reachable. Do not stop at the first administrative boundary.
- A `HOLD` disposition records what the evidence does not yet support. It is not
  automatically a command to stop work. Preserve the hold and its artifacts,
  then continue with the simplest in-scope successor that addresses the failed
  prerequisite. Stop only when the evidence establishes a genuinely terminal
  result or the next step requires a material scientific, product, licensing,
  external-data, or destructive-action decision that has not already been made.
- Confirmation firewalls constrain access to reserved confirmation evidence;
  they do not prohibit development work. If no candidate is available, leave
  confirmation data untouched, close the confirmation package honestly, and
  continue under a new development-package identifier. A later confirmation
  attempt also receives a new identifier so versions and audit records remain
  independent.
- Do not create package theater: a package whose only result is restating an
  already-known unmet prerequisite is insufficient unless the audit itself
  produces necessary evidence. If such a package is required for traceability,
  close it minimally and proceed to the corrective scientific work in the same
  campaign sequence.
- Prefer the least complex mechanism that can answer the frozen hypothesis.
  Accept and document known data limitations when the operator has already
  judged them fit for purpose. Do not respond to sparse evidence by adding
  selectors, fallback layers, estimands, or model families unless a simpler
  bounded test has failed and the added complexity has a stated falsifiable
  purpose.
- Make reasonable choices autonomously when they are reversible and consistent
  with recorded decisions. Record the assumption in the work package. Ask the
  operator only when alternatives would materially change the scientific claim,
  public interface, compatibility contract, cost, or irreversible state.
- Report genuine blockers with the evidence already gathered, the exact
  condition that prevents progress, and the smallest decision needed. Do not
  present routine uncertainty, an unfulfilled gate, or the existence of another
  work package as a blocker.
- Execution is end-to-end: inspect inputs, implement or analyze, run the required
  gates, write artifacts and dispositions, reconcile roadmap/catalog state, and
  identify or begin the established successor. A passing command log alone is
  not package completion.

## Independent agent review and disposition

Classify changes by impact when planning and check the final diff and outputs
again before completion. Existing verification and pull request gates apply
at every level.

- **Always require independent review for any change to grades.** This
  includes grading rules, eligibility, thresholds, aggregation, grade
  meanings and changes to assigned or displayed grades caused by data,
  model or UI edits.
- **Always require independent review for changes to numerical calculations,
  stochastic behavior, random number generator (RNG) sequencing or scientific
  parameter estimation.** This applies to Rust and other implementations,
  including one-line changes to precision, operation order or RNG draws.

These requirements take precedence over the size guidelines below.

- **Large changes** require independent review. Examples include extending
  a climate record, changing scientific methods or generator behavior,
  and rebuilding a published dataset.
- **Medium changes** such as a bounded refactor or a new view of existing
  results leave independent review to the operator's discretion. Proceed
  with author verification unless the operator requests review.
- **Small changes** such as copy edits and localized UI refinements need
  no second reviewer once the implementing agent verifies the change and
  confirms that grades and their meaning are unchanged.

For required or requested reviews, have an agent independent of the author
check the diff and evidence against the operator's objective. For data
extensions, compare fields available, acquired and used by source across
both periods and account for omissions. For grading, compare before and
after assignments and check representative cases, including missing and
single-source inputs where applicable.

Record the reviewer, revision, findings and disposition in the work package
or linked review, including an explicit clean result if there are no findings.
For each finding, document the fix and verification, explain rejection with
evidence, or link a deferred nonblocking item with rationale. Have the reviewer
verify fixes to blocking findings. Complete any required or operator-requested
review and resolve all blockers before marking work complete, merging or
deploying.

## Gates (every package)

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

For any package that adds or changes production functions in `crates/`,
additionally (adopted 2026-07-09, operator decision — present from the
first function so no burndown debt ever accumulates):

```
cargo llvm-cov --workspace --lcov --output-path target/lcov.info
cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above
```

No production function above CRAP 30. Because `CRAP = comp²·(1−cov)³ +
comp`, complexity ≥ 30 fails at any coverage — the gate is a complexity
cap plus a coverage requirement that scales with complexity. For faithful
port code this forces decomposition of large Fortran units along the
source's own internal structure, which is numerically safe in Rust
(f32/f64 values cross function boundaries exactly; there is no
excess-precision hazard) and is the decomposition the module map wants
anyway. Do not satisfy the gate by `--allow`-listing a function without a
recorded justification in the package artifacts.

Plus package-specific evidence gates (fixture identity, byte-parity on
`.cli` output, etc.). Evidence from the reference binary is valid only with
recorded build provenance (compiler, flags including `-ffp-contract=off`,
libm, source hash).

Any package that consumes calendarized observed data must complete its
calendar and missingness preflight before reserving scarce compute or starting
the scientific run. The package must name the source-calendar transform and
normalized axis, pin expected axis/observed counts, exercise leap-year and
window-boundary fixtures, and state mask-based month/year eligibility. Never
infer observational completeness from a complete date axis or a generic
"365-day" label. A10 Daymet consumers follow
[SPEC-A10-CORPUS](docs/specifications/SPEC-A10-CORPUS.md) and its canonical
calendar profile.

## Commit style

Imperative subject line, ≤ 72 chars, body only when the diff doesn't speak
for itself.
