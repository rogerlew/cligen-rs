# SPEC-STOCHASTIC-PARQUET — Continuous climate v2

**Active for [A4a-STOCH](../work-packages/20261224-a4a-stochastic-parquet/package.md).**
The development executable advertises these selectors. This contract defines the
producer and standalone readback in cligen-rs. WEPPpy and WEPP Forest
must explicitly qualify support before selecting it.

## Selection

Use [runspec 1](SPEC-RUNSPEC.md), one existing fixed-monthly station
(`par` or `document`), `mode: continuous`, explicit begin-year index
and years, required `output.cli` and distinct `output.parquet` ending
in `.cli.parquet`. Choose one of the following profiles explicitly.

| YAML profile | Daily control | RNG scheme | Required command marker |
|---|---|---|---|
| `stochastic_parquet_v1` | `faithful_5_32_3` | `cligen_randn_5_32_3` | `--generation-profile stochastic-parquet-v1` |
| `stochastic_parquet_wepppy_k10_v1` | `wepppy_k10_v1` | `cligen_randn_wepppy_k10_v1` | `--generation-profile stochastic-parquet-wepppy-k10-v1` |

Retain [profile rules](SPEC-GENERATION-PROFILES.md) for interpolation,
QC (default faithful, explicit off), burn order and warm-up. Use 0–99,999
inclusive for the new profiles to fit the v2 text header. Omission means
zero. Zero never changes the selected profile. Append the marker to the
base echo even for custom text, before any QC suffix. Preserve old runs
including existing v1 output selection. Reject observed input, storm
modes, out-of-range burns, missing paths, aliases and contradictory
options at their owning boundaries. No implicit upgrade or fallback.

## Daily values and precipitation

Use the existing continuous run once. The authority is
`reference/cligen532/cligen.f` lines 1206–1510 for daily generation and
3770–3772 for the Gregorian year index. Keep precipitation occurrence,
amount, duration, peak fraction and intensity ratio together with their
original day, including dry-day conventions. Temperature, solar, wind,
dew point, QC and process counters must also match the corresponding
control. No additional draws, retries, reordered days or changed bounds.

Write the existing [23 fields](cli-parquet-v2.fields.json) with
[climate v2](SPEC-CLI-PARQUET.md) types, units, metadata and physical
policy. Use a new run ID and selected profile. Preserve the control's
station identity, indices, dates and all ten numeric weather fields by
exact f32 widening before text formatting. Require contiguous complete
Gregorian years. Set `source_observed=false` on every generated row.
All rows are eligible for forcing, zero for observational scoring.
These are generated days, with no missing observation or imputation.

## Derived humidity

Reuse the [daily TD conversion](SPEC-OBSERVED-PARQUET.md#daily-humidity-in-cligen-rs)
on the unrounded generated Celsius values. Preserve scalar `tdew_c`.
In binary64 using pinned libm, compute

```text
E(T)      = 611 exp(17.3 T / (237.3 + T)) Pa
vp        = E(tdew_c)
rhmin_pct = min(100, 100 × vp / E(tmax_c))
rhmax_pct = min(100, 100 × vp / E(tmin_c))
```

Set `humidity_method=melodist_h4_v1` throughout. Both VPD fields are
null. Require finite valid inputs, Tmin ≤ Tmax, positive pressures and
0 < RHmin ≤ RHmax ≤ 100. Count strict exceedances before bounding RH.
At equal temperatures the pair coincides. A daily dew point above Tmin
is retained. The constant daily vapor pressure assumption supplies the
endpoints only. Hourly interpolation belongs to the downstream consumer.

## Identity and readback

Use [provenance 5](provenance-v5.schema.json) for both new profiles and
[quality envelope 6](quality-report-s6-m3.schema.json) with
metrics 3. Preserve envelopes 1–4 and quality 1–5. Extend the
[continuous effective runspec](SPEC-PROVENANCE.md) in canonical order,
keeping observed and storm null. Append `humidity` with ordered fields
`scalar_origin=generated_tdew`, `derivation=daily_tdew_v1` and
`method=melodist_h4_v1`. Hash the compact effective object as usual.
Require generated origin, continuous mode, the matching profile/RNG
pair and null `observed_input`. Keep station hashes and actual span.
Set `artifact.numeric_origin=generated_f32_derived_rh_f64` on both artifacts.

Use the [standalone header](climate-header-v2.schema.json) with the
actual donor geometry and record length, generated span and command.
Include `diagnostics` with donor `station_id`, `station_location` and
`station_observed_years` matching the header, `generated_days` equal to row count,
`observed_days=0`, `saturated_at_tmin`, `saturated_at_tmax`,
`typed_wet_days`, `text_wet_days` (strictly positive precipitation in
each representation) and `climate_header_sha256` over the compact header.
Never invent a mapped source or overload the mapped mask count.

Keep text schema 1, its content hash and the embedded Parquet null
self-hash. Only the declared echo may differ in the text control.
Run quality on the text projection, with observed passthrough false,
unchanged metric groups and process, and the new text provenance.
Quality opt-out never disables product validation. Publish the full set
using [v2 staging and rollback](SPEC-OBSERVED-PARQUET.md#publication-and-recovery).

## Public Rust API and discovery

Use `runspec::PreparedRun::generate_stochastic_climate_v2(&self) ->
Result<GeneratedStochasticClimateV2, RunspecError>` for one in-memory
projection. Use `generate_and_write` for publication. The result has
`legacy_cli`, `header`, `rows`, text `provenance` and `process`.
Use `parquet_output::read_stochastic_cli_parquet_v2(path: &Path) ->
Result<StochasticParquetReadbackV2, ParquetOutputError>` for a standalone
copy with header, rows and embedded provenance. Both APIs use
`runspec::ClimateRowV2` and `runspec::StochasticProvenanceV5`.
Mapped and v1 APIs reject this family. Check the canonical footer,
header, identities, complete dates, precision, counts and source flags.
Recompute RH exactly and count printed wet days using F5.1 rounding.

Require the [v3 probe](capabilities-v3.schema.json), including the
exact profile, climate 2, provenance 5 and quality 6/3. The 6.0.1
distribution and its frozen v2 sidecar remain separate.
