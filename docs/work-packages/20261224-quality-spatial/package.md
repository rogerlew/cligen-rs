# Quality cost, retention and independent climate series

Status EXECUTED-COMPLETE · 2026-12-24 · Mixed evidence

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
then run the independent series benchmark. Leave WEPPpy adapter elapsed-time work to the
separate perf/wepppy-walltime worktree.

## Data calendar and missingness preflight

Not applicable. Continuous synthetic weather only.

## Execution and gates

Run AGENTS.md gates for changed files. Require identical daily bytes for
matched burns, and all Rust products byte-identical against the base at
the same version. Report failed hypotheses as well as speedups. No speed
claim from disabling quality. Keep input selection, timing and artifacts
in this package.

## Disposition

Ran the [protocol](artifacts/protocol.md) and retained the full quality
contract. Native wall time fell 44.8% on the single donor and 44.6–45.1%
on independent batches. Fortran remained faster. The
[performance record](artifacts/results.md) includes the raw samples,
quality costs, per-series counters and reference provenance. Quality JSON
encoding alone was a small cost. Reuse of immutable results, direct field
formatting and less repeated quality work preserved exact output.

The [storage experiment and proposed policy](artifacts/retention.md)
reproduced the WEPPpy layout, retained failure history and restored all
bytes. With 1,000 separately generated native series and active copies,
archiving closed attempts reduced 2.56 GB to 1.15 GB. A fully archived
build took 349 MB. All 6,000 files restored byte for byte. Consumer integration remains a
WEPPpy decision. No release, deployment, project cleanup or memory tuning
is part of this package. No corresponding roadmap entry was open.

All local gates passed on Rust 1.92.0. The standard test run had 249
passes and 10 ignored tests. The additional release runs exercised the
full local formatting and RNG captures. Coverage produced the LCOV input
and all 930 production functions passed the CRAP 30 threshold.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov --workspace --lcov --output-path target/lcov.info
cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above
```
