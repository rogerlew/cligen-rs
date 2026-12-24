# Native performance and quality evidence

## Ran on 2026-12-24

Full quality reporting remained enabled throughout the primary comparison.
Median elapsed time fell about 45% at both worker counts. The candidate
**did not beat the deployed Fortran executable**.

| Workload | Fortran ms | Rust base ms | Rust candidate ms | Rust reduction | Candidate / Fortran |
|---|---:|---:|---:|---:|---:|
| New Meadows, one 31-year run | 93.263 | 245.371 | 135.340 | 44.8% | 1.45 |
| 12 series, one worker | 1,648.389 | 5,796.664 | 3,180.479 | 45.1% | 1.93 |
| 12 series, four workers | 523.662 | 2,610.657 | 1,447.248 | 44.6% | 2.76 |

[Single-series samples](step4.json) and [batch samples](spatial.jsonl)
follow the [frozen protocol](protocol.md). The four donors are New Meadows,
Mt Wilson, Fish Springs and Jeogla. Each used an omitted burn and positive
burns 17 and 12345. The latter use the explicit K10 profile. Workers are
simultaneous child processes. Cold schema compilation can use one short
helper thread per Rust child. Four workers improved candidate throughput
from 3.77 to 8.29 series per second. The batch exercises independent
generation, with no WEPP project orchestration or hillslope assignment.

[Untimed per-series replay](counters.jsonl) found substantial variation
behind those batch medians. Two cases, Jeogla with burn 17 and Mt Wilson
with burn 12345, account for 67% of all 16,518,849 observed RANDN draws.
Jeogla alone goes from 177,065 draws with no burn to 7,314,583 with burn
17, including 86 cap give-ups. Report sizes varied by less than 1%.
The counters show uneven work even though each output covers the same
number of days. The batch timing includes that imbalance.

The [WEPPpy worker check](https://github.com/rogerlew/wepppy/blob/8ef9d509036927523a30d0d23fdbe23dd554459d/docs/work-packages/20261223_cligen_rs_integration/artifacts/runtime-check.md)
reports 373.382 vs 115.918 ms at the Python call boundary. Here the
[deployed binaries](deployed.json) took 253.230 vs 97.176 ms natively.
These measurements exclude verification of the release installation,
adapter staging, timed waits and post-run companion checks. Do not
subtract the two experiments to assign a cost to Python or claim an
end-to-end speedup. The checkout and deployed Rust builds differ.

## Quality cost and interventions

The [before](quality-before.csv) and [after](quality-after.csv) diagnostic
uses the public API with a warm validator. Median milliseconds follow.
Each column times a separate operation, so the rows overlap.

| Operation | Before | After |
|---|---:|---:|
| Generate text | 128.339 | 74.926 |
| Generate and construct validated report | 209.066 | 118.989 |
| Revalidate existing report | 14.797 | 14.889 |
| Public validated encoding | 16.890 | 16.539 |
| Pretty encoding alone | 1.990 | 2.101 |
| Compact encoding alone | 1.188 | 1.096 |

Large pretty JSON costs disk space. Switching to compact JSON would save
less than a millisecond in the initial screen and would change canonical
bytes. The expensive duplication was validating an already validated,
unmodified report. The publication path serializes that private value
directly. The public mutable DTO still validates before serialization,
including finite values, provenance, schema and relationships.

| Cumulative native change | Candidate median ms |
|---|---:|
| [Unmodified base](screen.json) | 246.442 |
| [Reuse exact DSTN1 result, rendered bytes and report validation](step1.json) | 174.813 |
| [Append fields directly into reserved output](step2.json) | 153.612 |
| [Index months per scope and use fixed field storage](step3.json) | 143.466 |
| [Overlap first schema compilation with report work](step4.json) | 135.340 |

These are successive screens. Differences do not isolate individual
changes within a step. The compiler and pinned math are unchanged.
RANSET uses the exact same two REAL*4 arguments twice at cligen.f
4196–4197 before updating last_r. It now reuses the identical f32.
Group A indexes the full period and each decade separately. Dates stay
ordered. A transition is attributed to its destination month within the
scope. Compilation failures still surface through the original validator.
Thread creation failure falls back to synchronous compilation.

[Seven temporary step 2 probes](step2-phases.txt) used Instant elapsed
milliseconds. Each block starts with generation. The first three fields
and end are cumulative from generation start. Parse times intake alone.
Hashed, groups, tails and validated share the start of report construction
from the parsed table. Finite, values and schema share validation start.
Built times the validator lookup and cold build alone. Median intake was
9.38 ms and cold schema setup 8.89 ms. Probe code was removed before
primary timings.

[One separate diagnostic](diagnostic.json) measured 91.673 ms with
quality disabled, 141.816 ms with quality and 99.792 ms for Fortran.
Disabling the report fails the delivery contract. A step 2 diagnostic
profile with quality off attributed 42% of sampled user cycles to
software fused multiply-add on this CPU. No pinned operations were
approximated. Repeating the batch on a worker with hardware FMA is the
next useful comparison before drawing hardware-independent conclusions.

## Reproduction and boundaries

Linux x86-64, Xeon E5-2697 v2 without hardware FMA, glibc 2.39, Rust
1.92.0, ordinary Cargo release profile. The unmodified base at 6e87f31
has local binary SHA-256
`799bfe102fe75fd83841bde613bf61c57d688e9a98b4e7a77a29701545bd75e2`.
The measured 8cb8bf4 binary has SHA-256
`693bd2189cf4f6309f004727f1c8f8f0545656b3f0b46a58b5ff19205af44482`.
Use WEPPpy 8ef9d5090 and the [deployed comparator provenance](../../20261224-k10-release/artifacts/evidence.md).
That executable is a deployment comparison only. Reference acceptance
uses the independent captures below. The deployed Rust 6.0.0 SHA-256 is
`6a23dbf0d25227974520c42a7022e02998d1858066215592b31db2e9f4d4e7d9`.

Run from the repository root. Set WEPPPY to the checkout and BASE to a
saved release binary built at 6e87f31. Repeat the single comparison for
intermediate candidate builds bce37b8 and 2e4659f. Step 1 precedes the
direct formatter in bce37b8. Use 3055b7d for the original example.
The example accepts the New Meadows inp.yaml created by bench.stage,
with the station beside it. Keep Python assertions enabled.

```sh
export RUSTUP_TOOLCHAIN=1.92.0
d=docs/work-packages/20261224-quality-spatial/artifacts
w="$WEPPPY/wepppy/climates/cligen"
f="$w/bin/cligen532"
cargo build --release --bin cligen --example quality_cost
python3 "$d/bench.py" "$f" "$w/bin/cligen-rs-6.0.0/cligen"
python3 "$d/bench.py" "$f" "$BASE"
python3 "$d/bench.py" "$f" "$BASE" target/release/cligen
python3 "$d/bench.py" "$f" "$BASE" target/release/cligen --diagnose
python3 "$d/bench.py" "$f" "$BASE" target/release/cligen --spatial
python3 "$d/bench.py" "$f" "$BASE" target/release/cligen --counters
/usr/bin/python3 -B "$d/storage.py" "$w" target/release/cligen
target/release/examples/quality_cost "$INPUT/inp.yaml" 2>quality.log
```

For the diagnostic profile, run the step 2 binary repeatedly with
`quality: false`, overwrite enabled and the same station under
`perf record -F 999 -e cycles:u`, then inspect
`perf report --stdio --no-children`. QC retry caps still occur for
this donor. They appear in the report and the generator's stdout.
Identical output does not imply that every QC target was attained.

## Fidelity gates

Ran on the final Rust sources. The [golden build record](../../20260709-golden-fixture-harness/artifacts/build-provenance.md),
[format probe](../../20260709-output-cli-port/artifacts/stage-c-report.md)
and [tap manifest](../../20260709-rng-deviates-port/artifacts/tap-manifest.md)
record the controlled build provenance. The deployed K10 comparison
uses the separate binary described above.

```sh
cargo test --release --test runspec_cli
export CLIGEN_FMT_SWEEP=/path/to/stage-c-fmt/fmt_pairs.txt
cargo test --release --test format_identity --test tap_identity -- --ignored --nocapture
```

Used the existing local tap-runs capture under the RNG package and the
recorded format probe with digest df8596f4…a877777. All 12 golden cases
and 10 K10 vectors passed. All 57,341,160 formatted fields matched.
Full replay matched 19,784,955 RANDN, 26,402,148 DSTN1, 30,268 DSTG and
2,584 RANSET calls. The 12-case batch compared all daily bytes including
the trailer against deployed Fortran. Candidate climate, provenance and
quality bytes matched the base for every case. Native command headers
differ by engine. The New Meadows body also passed the integration
digest check after the worker's newline normalization.
