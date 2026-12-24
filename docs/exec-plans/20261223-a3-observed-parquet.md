# A3 observed weather interchange ExecPlan

## Purpose / Big Picture

Run cligen-rs on a wepppy daily Parquet file without rewriting its
columns. Produce typed climate that a future WEPP reader can use for
hourly humidity. This plan coordinates one multi-step implementation
in [A3](../work-packages/20261223-a3-observed-parquet/package.md).
The present dispatch covers design and scaffolding only.

## Progress

- [x] 2026-12-23 16:40 PST — inspected both producer and consumer seams.
- [x] 2026-12-23 16:49 PST — recorded proposed contract, examples,
  archive preflight, independent numerical vectors and baseline gates.
- [x] 2026-12-23 17:06 PST — corrected the v2 contract to daily RH
  or VPD pairs and verified the two interpolation paths independently.
- [x] 2026-12-23 17:13 PST — reviewed cross-repository interfaces,
  preserved scalar TD and required self-contained forcing metadata.
- [ ] Freeze implementation fixtures and machine schemas.
- [ ] Implement input resolution and the observed generation seam.
- [ ] Publish v2, verify readback, record review and disposition.

## Surprises & Discoveries

The A1 Parquet surface is output only. Existing inputs use ordinary
filenames and pandas physical index columns. Some Daymet files have
no VP. The archived Blackwood series contains seven reversed air
temperature ranges. PRISM must interpolate VPD before recovering
actual pressure. See the
[review and transcripts](../work-packages/20261223-a3-observed-parquet/artifacts/review.md).

## Decision Log

Use typed YAML bindings and accept existing Parquet names alongside
`.prn.parquet`. Trust supplied Daymet dew point. Keep VP conversion
explicit. Derive Daymet RH extrema at constant daily VP in cligen-rs.
Preserve gridMET RH and PRISM VPD extrema. WEPP owns the hourly H4
or VPD interpolation at its own temperature. Keep the frozen PRN input,
text column count and v1 writer intact.
A3 has no authority to ship code in either adjacent application.

## Outcomes & Retrospective

Scaffold only. At close compare actual input coverage, weather fidelity,
failure behavior and remaining consumer work with the purpose above.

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

From the cligen-rs repository root on main, run the baseline commands
below. The first two use only tracked wepppy fixtures and a Python
environment with PyArrow and PyYAML. The optional archive command is
in the design review. Use offline miniature fixtures for routine tests.

```sh
a=docs/work-packages/20261223-a3-observed-parquet/artifacts
/workdir/wepppy/.venv/bin/python -B "$a/preflight.py" /workdir/wepppy
cargo test --test cli_parity --test runspec_cli --test parquet_output
```

After implementation, exercise the archived layout in a fresh directory.
The bundled station is a software test donor only.

```sh
out=$(mktemp -d)
cp fixtures/mt-wilson-ca/ca046006.par "$out/station.par"
cp "$a/gridmet.yaml" "$out/inp.yaml"
cp /workdir/wepppy/docs/work-packages/20261208_gridmet_thredds_fallback/artifacts/gridmet_2020-2020.parquet "$out/"
cargo run --bin cligen -- run "$out/inp.yaml"
/workdir/wepppy/.venv/bin/python -B -c 'import sys, pyarrow.parquet as pq
t = pq.read_table(sys.argv[1])
assert t.num_rows == 366
assert set(t["humidity_method"].to_pylist()) == {"melodist_h4_v1"}
assert all(t[k].null_count == 0 for k in ("rhmin_pct", "rhmax_pct"))
assert all(t[k].null_count == t.num_rows for k in ("vpdmin_pa", "vpdmax_pa"))' "$out/gridmet.cli.parquet"
```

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
Keep external archives outside the repository and pin fixture hashes.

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
