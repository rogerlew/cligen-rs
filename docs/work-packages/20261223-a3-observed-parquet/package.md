# A3 — Observed Parquet input and humidity-aware climate output

Status: `EXECUTED-COMPLETE` · Date: 2026-12-23 · Evidence mode: Ran (offline)

[Execution and gates](artifacts/results.md) · [Independent review](artifacts/implementation-review.md) · [Input hashes](artifacts/freeze.txt) · [Output hashes](artifacts/verification.txt)

A3 implemented the explicit cligen-rs profile on main from `ab15fe1`.
The six offline examples passed standalone readback and the required
gates. See the [CLI guide](../../cli-guide.md#run-a-mapped-observed-series)
and [masked VP example](artifacts/vp.yaml). Existing production defaults
remain unchanged. The working assumption is one writer per output set.
Handled errors roll back. Crash recovery requires reconciliation.
Downstream integrations remain deferred pending operator direction.

[Flow contract](../../observed-weather-flow.md) · [Specification](../../specifications/SPEC-OBSERVED-PARQUET.md) · [Living ExecPlan](../../exec-plans/20261223-a3-observed-parquet.md) · [Design evidence](artifacts/review.md) · [Interface review](artifacts/interfaces.md)

## Objective

Let `cligen run inp.yaml` produce an observed climate directly from
a mapped daily Parquet series. Preserve the supplied weather at source
precision, synthesize the storm once and deliver RHmin/RHmax for MELODIST H4
or VPDmin/VPDmax for hourly vapor pressure on WEPP Forest's clock.
Accept exactly one prepared file per series from any producer. wepppy
owns all joins and site preparation. Keep the reader independent of
dataset names and route all choices through explicit roles and units.
Melt response is expected. ET work is deferred.

## Scope and authority

Implement only the cligen-rs side. The operator reopened the observed
input and substitution portion of deferred A3. Keep general calendar
imputation, native f64 engine, automatic station selection, PyO3,
wepppy changes, WEPP reader changes, phase calibration and adoption out
of scope. Existing station selection stays explicit. Use synthetic and
redistributable fixtures, without research confirmation data or network
dependencies for tests.

[ADR-0001](../../decisions/0001-source-code-authority-port.md) governs
faithful behavior. Preserve `reference/cligen532/cligen.f:3052–3083`
(PRN), 3086–3176 (daily generation and output), 3189 (stop) and
3524–3572 (year resolution) in legacy mode. A3 is an explicit extension
under `observed_parquet_v1`. Apply
[ADR-0002](../../decisions/0002-quality-metrics-authority.md) to quality
reporting. No scientific promotion follows from file interoperability.

## Plan

1. **Freeze fixtures before code.** Start with the [generic site](artifacts/site.yaml).
   Test [gridMET](artifacts/gridmet.yaml),
   [Daymet](artifacts/daymet.yaml) and both PRISM layouts
   ([current fields](artifacts/prism.yaml), [future VPD](artifacts/prism-vpd.yaml))
   as proposed runspecs. Create small offline Parquet fixtures, hashes,
   expected normalized rows, humidity reference vectors and rejection
   fixtures. Exercise single-file mappings and an independent reader.
   Freeze updated runspec, profile, provenance, mapped-input and v2
   output contracts and field manifest. Keep v1 artifacts immutable.
2. **Resolve input.** Add typed role bindings, explicit units and a
   date-aware observed cursor. Enable the pinned parquet crate's `snap`
   feature and update the lockfile. Exercise Rust readback on the
   freshly generated Snappy inputs without re-encoding. Check
   agreement between schema and semantic resolver.
   Reject mixed sources, unknown mappings and invalid data before RNG
   initialization or output creation.
3. **Generate and publish.** Feed the existing observed storm seam,
   retain mapped f64 values, calculate humidity once, and produce
   `.cli.parquet` v2 and text with shared provenance. Cover quality
   envelope 3 with metrics 3, staging, overwrite and failure cleanup.
   Keep unmapped generation and the legacy route unchanged.
4. **Verify the boundary.** Run the CLI and independent readback.
   Reconstruct H4 and linear VPD at hourly test temperatures using only v2.
   Report first differences, source retention and text rounding, masks,
   quality and reproducibility. Publish usage and migration notes.
   Update the registry, catalog and roadmap at disposition.

## Data calendar and missingness preflight

Before scientific execution freeze an offline verifier receipt under
`artifacts/`. The [design preflight](artifacts/preflight.txt) checks
producer layouts. The implementation must independently reproduce it
and add negative cases. Use Gregorian [start, end) at midnight. Require
all mapped values daily. Only complete source masks admit observational
months or years. Count padded dates separately from usable forcing.

| Case | Window | Axis / source / masked | Required observation |
|---|---|---|---|
| gridMET and synthetic leap fixture | 2020-01-01 to 2021-01-01 | 366 / 366 / 0 | Feb 29 and Dec 31 present |
| Ordinary Daymet and synthetic PRISM | 2021-01-01 to 2022-01-01 | 365 / 365 / 0 | No leap day or year-end loss |
| Producer-padded Daymet | 2020-01-01 to 2021-01-01 | 366 / 365 / 1 | Keep supplied Dec 31 forcing, exclude it from observed counts |
| Raw official Daymet leap year | same leap window | 366 expected / 365 / 1 | Reject incomplete forcing without shifting Feb 29 |

Use `gregorian_v1` for all-observed input or `masked_gregorian_v1`
with a mapped Boolean `source_observed` for producer-supplied padding.
Also test an interior masked day unrelated to any source convention.
Reject missing, null or non-Boolean masks for the masked calendar.
[Official Daymet](../../specifications/SPEC-A10-CORPUS.md#daymet-calendar-contract)
retains February 29 and omits December 31 in leap years. Test boundary
duplicates across row groups, missing interior and last rows, and a
missing humidity measure on a dry day. No implicit dates or imputation.

## Execution and dispatch

One cligen-rs implementation owner executes all four steps after
dispatch. Repository `/workdir/cligen-rs`, start on `main` from current
`origin/main` including this scaffold or its local unpushed continuation.
Keep commits local. No push target is authorized for this assignment.
Do not reset local work. Read `AGENTS.md`, the coding standard, spec,
review and ExecPlan first.

## Gates

Run from the repository root. The production coverage and complexity
gates apply to the implementation.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov --workspace --lcov --output-path target/lcov.info
cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above
```

- All 12 faithful CLI goldens stay byte-identical. Preserve PRN
  sentinel/EOF behavior, v1 Parquet, station parameter identity, profile
  defaults and prior provenance vectors. Never regenerate old goldens
  to clear a failure.
- Preserve `RunInputs` and the PRN caller surface. Reject A3 through
  `generate_climate_v1`. Use a distinct resolved input variant and v2
  typed output. Verify the Parquet echo, exact span and default-enabled
  quality report with a v2 provenance payload.
- Verify PRISM 800 m metric values and MJ/m²/day radiation conversion.
  Read inline wind only. Reject `observed.wind`, path lists, globs and
  missing mapped columns even if a matching file is nearby. Changing
  inline wind must change input identity. Current PRISM fields
  must reject the VPD method. Use a separate synthetic extension for
  the positive VPD test.
- Test `.prn.parquet` and ordinary `.parquet`, renamed/reordered
  physical columns, pandas timestamps, supplemental columns and
  explicit unit conversions. Equivalent inputs produce equal normalized
  weather. Change only the free-form source label and require identical
  weather, masks, storm draws and RNG state. Distinct mappings, labels
  and bytes retain distinct lineage. Test every humidity method with
  arbitrary labels and no dataset registry.
- Prove exact canonical source retention, including sub-PRN wet amounts,
  dry days and unchanged supplied Daymet TD with conflicting unused VP.
  Exercise a separately mapped scalar with RH and VPD. Vary the scalar
  alone and verify unchanged hourly reconstruction. Check liquid and
  ice pressure on both sides of freezing. Use a dry PRISM day whose
  endpoint pressures are valid but midpoint pressure is negative.
  Validate actual pressure only for invoked phase hours.
  Test derived Daymet RH against constant VP, saturation counts, cold
  dry air, equal temperatures and exact gridMET RH retention. Verify
  PRISM hPa conversion, midpoint VPD subtraction and rejection of
  nonpositive hourly vapor pressure. Reject incomplete or mixed pairs.
  Require agreement to the published precision of the independent [vectors](artifacts/preflight.txt).
- Read v2 alone with arrow-rs and an independent reader in an empty
  directory. Verify the four monthly arrays, positional flags, generator
  version and resolved span. Exercise both donor geometry and a distinct
  target. Changing only target geometry must change identity and the
  effective header while preserving generator draws.
- Include 0.02 mm with positive storm duration, typed wet count 1 and
  text wet count 0 on that day. Reject numeric field overflow even with
  quality disabled. Check schema, dates, masks, projection,
  conditioning, humidity reconstruction and
  lineage. Changing humidity alone must leave generated storm fields
  and RNG state unchanged. Check invalid paths, collisions, bad columns,
  nonfinite values and handled late publication failures leave no new
  final artifacts or damage to previous ones. Document crash recovery.

## Exit criteria and artifacts

`EXECUTED-COMPLETE` requires all gates and a reviewed offline end-to-end
example for each method. Record fixture and artifact hashes, preflight,
commands, tool versions, first divergences, reader comparison and
disposition under `artifacts/`. For `EXECUTED-HOLD-<reason>` retain the
smallest failing input, exact observation, violated contract and first
corrective action. The [evidence record](artifacts/results.md) meets
the completion criteria. The dispatch ends at local operator review.
