# A3 observed weather interchange ExecPlan

## Purpose / Big Picture

Run cligen-rs on a wepppy daily Parquet file without rewriting its
columns. Produce typed climate that a future WEPP reader can use for
hourly humidity. This plan coordinates one multi-step implementation
in [A3](../work-packages/20261223-a3-observed-parquet/package.md).
The implementation dispatch starts at ab15fe1 on main. Commit locally and stop for operator review.

## Progress

- [x] 2026-12-23 16:40 PST — inspected both producer and consumer seams.
- [x] 2026-12-23 16:49 PST — recorded proposed contract, examples,
  archive preflight, independent numerical vectors and baseline gates.
- [x] 2026-12-23 17:06 PST — corrected the v2 contract to daily RH
  or VPD pairs and verified the two interpolation paths independently.
- [x] 2026-12-23 17:13 PST — reviewed cross-repository interfaces,
  preserved scalar TD and required self-contained forcing metadata.
- [x] 2026-12-23 17:24 PST — traced active wepppy dispatch and verified
  fresh producer frames with synthetic responses. Superseded the earlier
  PRISM mapping and file-based design evidence.
- [x] 2026-12-23 17:30 PST — specified one producer-prepared file per
  series and verified renamed roles, inline wind and a Boolean mask.
- [x] 2026-12-23 17:37 PST — Freeze implementation fixtures and machine schemas.
- [x] 2026-12-23 17:47 PST — Implement input resolution and the observed generation seam.
- [x] 2026-12-23 17:47 PST — Exercise six CLI examples and independent input and output reviews.
- [x] 2026-12-23 17:57 PST — Verified v2, both reviews and all gates. Recorded EXECUTED-COMPLETE.

## Surprises & Discoveries

The A1 Parquet surface is output only. The active Prism800m route
persists metric sources, including daily TD and solar energy, with a
separate watershed wind file. It omits VPD extrema. The similarly named
ObservedPRISM route selects Daymet. See the
[producer checks](../work-packages/20261223-a3-observed-parquet/artifacts/review.md).

## Decision Log

Use typed YAML bindings and accept ordinary Parquet names alongside
`.prn.parquet`. The producer aligns wind by date before writing a
single daily file. Only roles, units, calendar and method govern reading.
Use a Boolean column for masked calendars. Keep the source label opaque.
Preserve gridMET RH. Trust supplied Daymet TD and keep VP selection
explicit. Use constant daily VP for TD-derived RH extrema, including
the proposed current-field PRISM example. The separate PRISM VPD
extension requires both deficit fields. WEPP owns hourly interpolation.
Melt response is expected. ET work is deferred. Preserve the frozen
PRN input, text column count and v1 writer. A3 covers cligen-rs only.

## Outcomes & Retrospective

[Execution evidence](../work-packages/20261223-a3-observed-parquet/artifacts/results.md)
records all six examples, calendar masks, the 180-year boundary check
and rollback. Supplied values survived canonical conversion. The trace
storm shows why full-precision consumers need v2. Both readers verified
the standalone file. Hourly reconstruction was audited offline and
remains future consumer work. No adoption or production default changed.

## Context and Orientation

Read [the handoff](../observed-weather-flow.md) and
[proposed interface](../specifications/SPEC-OBSERVED-PARQUET.md).
In `crates/cligen/src/`, `runspec.rs` resolves input and destination
paths, `observed.rs` handles legacy PRN, and `modes.rs` runs the daily
loop. `typed_output.rs`, `parquet_output.rs` and `provenance.rs` own
the v1 artifact. Do not teach a PRN parser to guess Parquet.

## Plan of Work

1. Freeze miniature, offline examples and negative cases in the package.
   Exercise calendar and field masks before model execution. Compare
   independent readback to the recorded role and unit expectations.
2. Introduce the profile, mapping validation and typed source with
   schema and resolver tests. Run the mapped-input tests and prove
   malformed inputs fail before publication. Test the existing PRN
   reader independently.
3. Assemble typed weather in the daily loop and add humidity
   derivation, provenance and publication. Use the CLI below to prove
   all methods preserve dates and canonical values. Compare storm rows
   at fixed precipitation, temperature and RNG settings across methods.
4. Run all package gates. Document the successful command and actual
   compatible products. Review evidence and reconcile the catalog,
   registry and roadmap without declaring downstream support.

## Concrete Steps

From the cligen-rs repository root, use the pinned wepppy checkout
and its Python environment for the design check. Preserve the fresh
inputs for the future CLI checks.

```sh
a=docs/work-packages/20261223-a3-observed-parquet/artifacts
scratch=$(mktemp -d)
out="$scratch/inputs"
PYTHONPATH=/workdir/wepppy /workdir/wepppy/.venv/bin/python -B \
  "$a/preflight.py" "$out" > "$scratch/receipt"
diff -u "$a/preflight.txt" "$scratch/receipt"
cargo test --test cli_parity --test runspec_cli --test parquet_output
```

Exercise the producer examples below. For the full six-example run,
including the VP fixture, follow the [reproduction commands](../work-packages/20261223-a3-observed-parquet/artifacts/results.md#reproduction). The donor
is for software testing only.

```sh
cp fixtures/mt-wilson-ca/ca046006.par "$out/station.par"
for name in site gridmet daymet prism prism-vpd
do
  cp "$a/$name.yaml" "$out/$name.yaml"
  cargo run --bin cligen -- run "$out/$name.yaml" || exit 1
done
/workdir/wepppy/.venv/bin/python -B - "$out" <<'PY'
import sys
from pathlib import Path
import pyarrow.parquet as pq
for name, days in [("site", 366), ("gridmet", 366), ("daymet", 365), ("prism", 365)]:
    t = pq.read_table(Path(sys.argv[1]) / f"{name}.cli.parquet")
    assert t.num_rows == days
    assert set(t["humidity_method"].to_pylist()) == {"melodist_h4_v1"}
    assert all(t[k].null_count == 0 for k in ("rhmin_pct", "rhmax_pct"))
    assert all(t[k].null_count == days for k in ("vpdmin_pa", "vpdmax_pa"))
vpd = pq.read_table(Path(sys.argv[1]) / "prism-vpd.cli.parquet")
assert set(vpd["humidity_method"].to_pylist()) == {"linear_vpd_v1"}
assert vpd["vpdmin_pa"].to_pylist() == [150.] * 365
assert vpd["vpdmax_pa"].to_pylist() == [400.] * 365
PY
```

In a fresh directory bind the VPD example to `prism.prn.parquet` and require failure
on missing deficit columns. Reject a second weather path at resolution.

## Validation and Acceptance

Repeat the reader check with only the v2 file in a fresh directory.
Check `cligen.climate_header` against the donor and a distinct target.
Include Snappy input support in Cargo and a quality envelope 3 test
before treating the CLI example as complete.

Require all [package gates](../work-packages/20261223-a3-observed-parquet/package.md#gates)
including the independent numeric and calendar fixtures, paired typed
and text checks, 12 golden replays and coverage gates for production
code. Archive first differences and failure reproduction instructions.

## Idempotence and Recovery

Use a fresh directory per run. Keep inputs read-only. Do not use
overwrite to clear collisions. On failure inspect staged and final
artifact names and hashes, retain the failing input and log, fix the
cause and repeat in a fresh directory. Remove only owned temporary
outputs after preserving evidence.

## Artifacts and Notes

Record design and implementation evidence separately under
`docs/work-packages/20261223-a3-observed-parquet/artifacts/`.
Pin hashes for the offline implementation fixtures.

## Interfaces and Dependencies

Enable Snappy in the existing Parquet dependency. Retain pinned math. No PyO3,
live climate service or downstream build is required. The YAML and
climate schema revisions are independent of the station model.

Revision 2026-12-23 — initial plan with explicit column mapping,
producer-authoritative Daymet TD and the observed input boundary.

Revision 2, 2026-12-23 — operator clarified the output quantities.
Use RH extrema for H4 and VPD extrema for the deficit path. Keep
daily dew point for scalar consumers only.

Revision 3, 2026-12-23 — [interface review](../work-packages/20261223-a3-observed-parquet/artifacts/interfaces.md)
added the standalone header, independent scalar TD binding, converted
PRISM example and compatibility checks.

Revision 4, 2026-12-23 — replaced the converted PRISM example with
the active metric source and separate wind mapping. Isolated the future
VPD path and replaced the design preflight with fresh producer checks.

Revision 5, 2026-12-23 — moved assembly entirely to the producer.
Replaced the dataset-specific calendar with a mapped observation mask.

Revision 6, 2026-12-23 — froze direct Snappy frames and offline rejection
vectors in artifacts/inputs. Run freeze.py on the preflight output and
compare freeze.txt before generation. Added the masked VP example.

Revision 7, 2026-12-23 — added A3 dispatch and review results. Preserve
the donor and the text path, reject positional locations and impossible
I5 burn values before RNG, and check v2 header and mask diagnostics.
The mapped engine consumes the same existing observed storm calls.

Revision 8, 2026-12-23 — closed the implementation after the corrected
numeric coverage gate, duplicate independent readback and review
verification. Local commits only. Stop for operator review.
