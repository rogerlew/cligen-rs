# Quality cost, retention and independent climate series

Status SCAFFOLDED · 2026-12-24 · Mixed evidence

## Objective and scope

Measure the cost of full quality reporting on the WEPPpy New Meadows sample
and optimize elapsed time with unchanged outputs. Quantify storage and
throughput for independent series. Prioritize wall time over memory.
Exclude live project deletion, consumer rollout and changes to scientific
behavior, quality requirements, or default profiles.

## Authority and plan

ADR-0001, ADR-0002, SPEC-QUALITY-REPORT, SPEC-CLI-TEXT and the existing
runtime and K10 packages. Start from rogerlew/cligen-rs origin/main
6e87f31 on perf/quality-spatial. Reproduce the timing comparison, measure
quality computation and serialization, preserve exact output identity,
then run the independent series benchmark. Coordinate scope with the
separate perf/wepppy-walltime worktree.

## Data calendar and missingness preflight

Not applicable. Continuous synthetic weather only.

## Execution and gates

Run AGENTS.md gates for changed files. Require identical daily bytes for
matched burns, and all Rust products byte-identical against the base at
the same version. Report failed hypotheses as well as speedups. No speed
claim from disabling quality. Keep input selection, timing and artifacts
in this package.
