# SPEC-OBSERVED-PARQUET — Mapped daily weather and humidity

**Active revision 6 · A3 · 2026-12-23** · [Flow and examples](../observed-weather-flow.md) · [Work package](../work-packages/20261223-a3-observed-parquet/package.md)

The cligen-rs input and output contract is implemented. Hourly reconstruction
defines the downstream handoff and remains deferred. [ADR-0001](../decisions/0001-source-code-authority-port.md)
governs the split from faithful 5.32.3. The existing
[observed input](SPEC-OBSERVED-INPUT.md), [runspec](SPEC-RUNSPEC.md),
[profiles](SPEC-GENERATION-PROFILES.md), [text](SPEC-CLI-TEXT.md),
[Parquet v1](SPEC-CLI-PARQUET.md) and [provenance](SPEC-PROVENANCE.md)
remain authoritative for legacy paths. See the [runspec schema](runspec.schema.json),
[normalized mapping](observed-parquet-v1.schema.json), [v2 fields](cli-parquet-v2.fields.json),
[header](climate-header-v2.schema.json), [provenance](provenance-v2.schema.json)
and [quality envelope](quality-report-s3-m3.schema.json).

## WEPPpy K10 extension in 6.0.1

The [WEPPpy K10 matrix](SPEC-GENERATION-PROFILES.md#wepppy-k10-revision-6-cligen-rs-601) extends every mapped rule below to
`observed_parquet_wepppy_k10_v1` with three substitutions. Apply the
ten-stream burn, append the mapped K10 marker, and use provenance 4 with
quality 5/3. Keep masked forcing, calendar, humidity and climate v2 unchanged.
The original profile remains available with its original identities.

## Producer authority

A producer supplies exactly **one daily Parquet file per observed
series**. It selects the site, aligns dates, combines all contributing
sources and supplies suitable values before PRN quantization or legacy
text replacement. The [wepppy examples](../observed-weather-flow.md#what-the-active-producers-supply)
illustrate bindings for one producer. They impose no dataset vocabulary
or physical column names on other producers.

## Selection

cligen-rs reads one file and resolves all mapped roles against its schema.
No discovery, joins, implicit source priority or downloads belong in the
reader. Reject a path list, directory, glob, secondary weather binding
such as `observed.wind`, or a column referencing another file. The
runspec and station parameter file retain their existing roles.

- Extend `cligen_runspec: 1` with the opt-in profile `observed_parquet_v1`
  in `mode: observed`. Require exactly one of the unchanged `observed.prn`
  or the new `observed.parquet`. Only the latter uses this profile and
  requires `source`, `calendar`, `location`, `humidity` and `columns`.
  Reject combinations with other modes, legacy PRN, implicit
  profile selection, missing or duplicate keys and unknown fields.
- `observed.parquet` is a nonempty lexical path ending in `.parquet`.
  Prefer `.prn.parquet`. Existing ordinary `.parquet` paths work unchanged.
  Reject a CLIGEN climate artifact as observed input by its schema identity.
  Require distinct `output.cli` and `output.parquet` (`.cli.parquet`).
  Preserve runspec relative paths, station selection, interpolation,
  burn, conditioning, overwrite and quality semantics. Check all input,
  output, companion and staging aliases before writing.
- The input identity is `org.openwepp.cligen.observed.parquet/1`,
  comprising Parquet bytes **and** the resolved mapping. Do not require
  custom producer metadata, pandas or a particular physical column order.
  Read uncompressed, Snappy and Zstd columns directly. Report unsupported
  codecs with the affected column. Keep the existing Zstd output policy.
  `source` is a nonempty free-form provenance label. No allowlist,
  method selection, unit inference, calendar rule or validation may
  depend on it. Changing only this label changes provenance and run
  identity. Weather, masks, storm draws and RNG state must stay identical.
- Declare `observed.location: station` to use the selected station
  geometry, or provide the complete target
  `{latitude_deg: 39.13545, longitude_deg: -120.21865, elevation_m: 2057.4}`
  (illustrative). Use finite WGS84 degrees north/east in [−90,90] and
  [−180,180] and elevation in metres. This chooses WEPP forcing geometry.
  The selected station still supplies generator parameters, station ID,
  record length and monthly normals. A target never mutates the donor or
  changes storm draws. Record both locations and the choice in provenance.
  Do not infer a site from a filename.

## Column bindings

`observed.columns` maps canonical roles to exact, case-sensitive,
top-level Arrow names. A string asserts the canonical unit. An object
`{column: "vpdmin(hPa)", unit: hPa}` declares a conversion. Accept only
the following roles and units. Do not parse bracketed units, pandas
metadata, expressions or positional indices. Reject duplicate or ambiguous
bindings, including one physical column assigned to two roles. Ignore
unmapped columns including alternate humidity values and auxiliary dates.

| Role | Canonical unit or representation | Other accepted units |
|---|---|---|
| `date` | Date32 or timezone-free midnight Timestamp (s, ms, µs, ns), or exact UTF8 YYYY-MM-DD | string binding only |
| `source_observed` | Boolean, required only for a masked calendar | string binding only |
| `precip_mm` | `mm` of water per day | — |
| `tmin_c`, `tmax_c`, `tdew_c` | `degC` | `K` − 273.15 or `degF` with (x − 32) × 5 / 9 |
| `rhmin_pct`, `rhmax_pct` | `percent` | `fraction` × 100 |
| `vp_pa`, `vpdmin_pa`, `vpdmax_pa` | Pa | `hPa` × 100 or `kPa` × 1000 |
| `solar_langley_day` | langley/day | `MJ/m2/day` × (1 000 000 / 41840) or `J/m2/day` divided by 41840 |
| `wind_velocity_m_s` | m/s | — |
| `wind_direction_deg` | `degree` clockwise from north | — |

Require date, precipitation, Tmin, Tmax and the selected humidity roles
on **every** day, dry days included. Solar is optional. Wind
speed and direction are optional together. Omission explicitly retains
the generated variable across the series. A mapped null never requests
generation. For numeric roles accept scalar Float32, Float64 and exactly
f64-representable integer values. Reject null, nonfinite, invalid cast or unit, negative
precipitation, solar or speed, direction outside [0,360], reversed air
extrema and invalid humidity domains. No PRN sentinel semantics apply.
Errors name path, role, physical column, row and date where available.
Producer owns product suitability, unit truth, missing-value cleanup,
pixel choice and any adjustment. Never estimate or correct a supplied TD.

## Dates and missingness

One complete sequence of civil years, January 1 through December 31,
strictly increasing across row groups. Preserve source date labels and
day boundaries without timezone shifts. Derive the first year without
consuming a row. Derive the span from the file. Explicit begin year and
years must match. Empty, duplicate, unordered, gapped and partial axes
fail before RNG consumption. This profile requires complete coverage
and has no implicit 100-year cut or EOF generation. The PRN rules stay
unchanged.

- `gregorian_v1` explicitly declares every supplied day observed.
  Omit the mask binding. Emit `source_observed=true` on every row.
- `masked_gregorian_v1` requires a non-null Boolean `source_observed`
  binding in the same file. Copy it unchanged. A false row still requires
  complete supplied forcing and is excluded from observational counts.
  The producer marks padded days. No reader may infer a mask from a
  label, date, repeated value or row count. Reject an incomplete axis
  under either calendar. Never shift dates or fill missing values.

Preflight expected axis, observed and masked counts over [start, end)
with end the following January 1. A valid forcing row requires all mapped
values. Observational eligibility also requires the source mask. Only
months and years with every date eligible count as complete observations.
Generated weather diagnostics may use the full forcing axis with its mask.

## Daily humidity in cligen-rs

The v2 climate carries **one daily pair** for all hours of a day.
The binding `observed.humidity` selects the input conversion. The
output `humidity_method` tells WEPP Forest how to interpolate the pair.
Record both independently. A reader needs no product-specific branches.

| Input method | Required mapped roles | Output pair | Output method |
|---|---|---|---|
| `melodist_h4_v1` | `rhmin_pct`, `rhmax_pct` | Supplied RH extrema, % | `melodist_h4_v1` |
| `daily_tdew_v1` | `tdew_c` | Derived RH extrema, % | `melodist_h4_v1` |
| `daily_vp_v1` | `vp_pa` | Derived RH extrema, % | `melodist_h4_v1` |
| `linear_vpd_v1` | `vpdmin_pa`, `vpdmax_pa` | Supplied VPD extrema, Pa | `linear_vpd_v1` |

Use binary64 and the liquid-water saturation pressure relation used
for RH by [WEPP Forest phase.rs at 60885499](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/608854993029a02686af38d1c833045be8575bef/src/continuous/phase.rs).
For Celsius T and pressure e in Pa define

```text
E(T)  = 611 exp(17.3 T / (237.3 + T))
L(e)  = ln(e / 611)
TD(e) = 237.3 L(e) / (17.3 - L(e))
```

Use pinned libm. Require T > −237.3 °C for E, positive pressure for TD,
L < 17.3 and finite intermediates and results. Define a = Tmin,
b = Tmax and m = (a + b)/2. The scalar `tdew_c` in the v1 prefix remains
available for text projection and existing daily consumers.

With RH or VPD pairs, an **optional** `tdew_c` mapping supplies that
scalar independently. Preserve it exactly after unit conversion. It
never enters either hourly interpolation. If omitted, derive the scalar
as specified below. A mapped null is an error. With the single-variable
methods bind exactly one of TD or VP. Record scalar origin in provenance
as `mapped_td`, `daily_vp`, `rh_midpoint` or `vpd_endpoint_mean`.
Melt response is expected. Evapotranspiration changes and evaluation are deferred.

**Supplied RH pair.** Preserve
0 < RHmin ≤ RHmax ≤ 100 after unit conversion. Without a mapped
scalar use TD(E(m) × (RHmin + RHmax)/200).

**Daily TD or VP.** For a mapped daily dew point preserve `tdew_c` exactly
after declared unit conversion and set vp = E(tdew_c). With an explicit
VP mapping instead, use the positive supplied VP and set the scalar
to TD(vp). Do not compare the two sources or apply a Tmin floor.
Assume constant daily vapor pressure to estimate the two RH extrema.

```text
RHmax_raw = 100 × vp / E(a)
RHmin_raw = 100 × vp / E(b)
RHmax     = min(100, RHmax_raw)
RHmin     = min(100, RHmin_raw)
```

The saturation limit is a physical bound on **derived RH**
only. A daily mean vapor pressure can exceed saturation at the coldest
hour. Count rows where vp exceeds E(a) and E(b) separately in provenance.
Require positive results. For a = b the two results coincide. Constant
vp is an assumption for deriving endpoints. H4 between those endpoints
generally gives varying hourly vapor pressure.

**Supplied VPD pair.** Require both deficit roles at binding. Preserve
0 ≤ VPDmin ≤ VPDmax after conversion to Pa. Do not
convert the pair to RH. Prefer mapping the supplied daily mean
dew point for the scalar. When omitted, estimate a representative
scalar from endpoint pressures, TD(((E(a) − VPDmin) + (E(b) − VPDmax))/2).
Require positive endpoint pressures for this estimate. This convention
preserves constant vapor pressure at the endpoints. Interpolating
deficits at m can instead yield negative pressure on a dry day. Only
the hourly consumer knows which temperatures the phase solver uses.

## Generation and artifact contract

At the observed assignment seam (`reference/cligen532/cligen.f:3067–3109`)
supply converted precipitation in inches and temperatures in Fahrenheit
to the existing storm engine, rounding once to its f32 inputs, with
`nsim=msim=0`. Reject unrepresentable values and positive rainfall that
underflows to zero. Preserve generator call order, storm derivation,
RNG consumption and conditioning. Retain the original converted f64
weather separately. Assemble each final row once using this weather,
generated storm fields and generated solar or wind where unmapped.
No quantization through PRN or text. Only generated f32 fields must
round-trip to f32. This extension makes no uniform-f64 engine claim.

Write `org.openwepp.cligen.cli.parquet/2`. Keep the
[v1 field prefix](cli-parquet-v1.fields.json) in order with the mixed
precision and TD semantics above, then append in order

| Field | Arrow type | Units and meaning |
|---|---|---|
| `humidity_method` | UTF8 required | 1, hourly method ID |
| `rhmin_pct` | Float64 nullable | %, minimum daily relative humidity |
| `rhmax_pct` | Float64 nullable | %, maximum daily relative humidity |
| `vpdmin_pa` | Float64 nullable | Pa, minimum daily vapor pressure deficit |
| `vpdmax_pa` | Float64 nullable | Pa, maximum daily vapor pressure deficit |
| `source_observed` | Boolean required | 1, calendar mask |

The selected pair must be complete and ordered on every row. Both
columns of the inactive pair must be null. Reject mixed, missing or
contradictory representations. Method and profile are constant per file.
Keep v1 date, identity, Arrow metadata, row group and staging rules.
Declare version 2 in footer and Arrow schema. Reject unknown versions.

### Standalone climate header

Include `cligen.climate_header` in the v2 Parquet footer as a compact
JSON object. Serialize the [owned pre-format header](../../crates/cligen/src/output.rs)
once, using the following fields in declaration order. Preserve f32
values by exact widening, integer fields as JSON integers and strings
verbatim. Apply only the explicit geometry and span choices below.

| Fields | Authority |
|---|---|
| `version`, `isim`, `itemp`, `igcode`, `station_id` | CLIGEN version and parametric mode, station wind/ET flag and donor ID |
| `latitude_deg`, `longitude_deg`, `elevation_m` | Effective forcing location as f64, using the existing converted header values for `station` |
| `observed_years`, `begin_year`, `simulated_years` | Donor record length, first input year and resolved input year count |
| `burn`, `interpolation`, `command_echo` | Resolved run |
| `monthly_tmax_c`, `monthly_tmin_c`, `monthly_solar_langley_per_day`, `monthly_precip_mm` | Four January–December arrays of 12 values from the donor header |

Forest consumes `version` as `datver`. Translate mode flags **by
position**. CLIGEN `(isim, itemp, igcode) = (1, 0, igcode)` becomes
Forest `(itemp, ibrkpt, iwind) = (1, 0, igcode)`. Preserve the donor's
ET convention (0 Penman, 1 Priestley–Taylor) even when wind is mapped.
Check header location, station identity and span against provenance and
daily dates. Reject absent or inconsistent metadata. No text, station,
runspec or sidecar file is needed by the climate reader. Pass daily
fields in v1 units to the existing Forest parametric adapter once.
Keep its duration, peak and unit conversion rules.

### Text and quality

The text companion uses the frozen 13 columns, projecting the assembled
values through the existing f32 formatting boundary. Use scalar `tdew_c`.
Use the effective header with existing coordinate format and integer
elevation (nearest metre, ties away from zero). For the default echo
replace PRN's `-O` token with `--observed-parquet=<lexical path>`.
Always append `--generation-profile observed-parquet-v1` including on
custom echoes. For observed climate v2 and its hourly v3 companion, keep
the solar field at four ASCII columns. When the projected f32 radiation
rounds to a four-digit integer (nearest langley/day, ties to even),
emit the integer without the trailing decimal point. All other values
retain F4.0. Keep the original f64 value in Parquet. Preserve the
faithful and stochastic formats. Reject numeric field overflow before publication even
with quality disabled. Never substitute text or v1 for v2.

Extend [provenance](SPEC-PROVENANCE.md) to version 2 for this profile
only. Bind the exact input hash and schema, lexical path, source,
calendar, location choice, input conversion, scalar origin, output
method, normalized role/name/unit triples in the table order and
generated-field choices into effective runspec identity. Retain
station and generator lineage, RNG scheme and burn, QC, actual dates,
mask counts, mixed numeric origin and artifact versions. Keep text
hash and embedded Parquet provenance rules. Include typed and text
positive precipitation counts in the projection diagnostics. Retain
positive typed amounts and storm durations when text rounds to zero.

For enabled A3 quality reports use `quality_report_schema_version: 3`
with provenance 2, keeping [metrics version 3](SPEC-QUALITY-REPORT.md)
on the text projection. Preserve older envelopes and post-hoc behavior.
Stage and validate the complete requested set before publication.
On handled failure remove staging files and restore prior destinations.
Multiple renames do not guarantee crash atomicity.

## Publication and recovery

`cligen validate` resolves the entire file and span. A3 requires a donor with
valid coordinates, a nonnegative observed record length and flag 0 or 1.
The text header limits burn to 99,999 and rounded target elevation to i32.
`cligen run` checks aliases including the runspec, station, input, lock,
destinations, staging and backup names. Use regular files and existing
parent directories. Serialize writers sharing any output. The text lock
does not coordinate unrelated text paths targeting a common companion.

The writer stages each requested file beside its destination as
`.<name>.cligen-stage`, validates the projection and reads back the staged
v2 file. It moves replaced files to `.<name>.cligen-stage.backup` before
installing each staged member. Handled install failures unwind in reverse
order. The last successful install commits the set. Backup cleanup errors
after commit warn and leave the named backup for inspection.

Multiple renames cannot ensure crash atomicity. After interruption, stop
other writers and preserve all finals, stages, backups and the
`.<folded-text-name>.cligen-lock` file. Compare embedded and sidecar run
IDs, text digest, header digest and requested quality identity. Recover a
known prior set from its backups or regenerate in a clean directory from
the same immutable inputs. Remove only identified stale transaction files
after reconciling the set. Quality opt-out leaves older reports untouched.

## Hourly reconstruction in wepp-forest-rs

Evaluate only when the existing winter routine calls hourly
Harder–Pomeroy on positive incoming water. Use its final phase air
temperature T_h in °C after the small-range averaging and first-hours
smoothing in `src/continuous/winter.rs`. Promote that temperature to
f64 and use the daily typed a and b for interpolation. Define a common
position f = (T_h − a)/(b − a) bounded to [0,1]. If a = b use f = 0.5
as an explicit midpoint convention. If the hourly clock smooths T_h
outside the daily range, bound only f and use the actual T_h in E.

**RH pair.** Use [MELODIST H4, Förster et al. 2016, §3.3.2,
equation 9](https://gmd.copernicus.org/articles/9/2315/2016/gmd-9-2315-2016.pdf).
The cold endpoint receives maximum RH.

```text
RH_h = RHmax + f × (RHmin − RHmax)
e_h  = E(T_h) × RH_h / 100
```

**VPD pair.** The cold endpoint receives minimum deficit. Interpolate
deficit in Pa first, then subtract it from hourly saturation pressure.

```text
VPD_h = VPDmin + f × (VPDmax − VPDmin)
e_h   = E(T_h) − VPD_h
RH_h  = 100 × e_h / E(T_h)
```

This calculation pairs extrema with temperature, without observed
times of occurrence. Interpolating endpoint RH yields a different e_h.
Reject nonfinite or nonpositive e_h with date, hour and forcing values.
Never substitute a different humidity method or invented dry-air floor.

Pass TD(e_h) to the existing phase solver. Its liquid-water RH
ratio, saturation cap and use of ice saturation at T_h ≤ 0 °C stay
intact. Direct substitution of e_h into vapor density would change
cold-weather physics. A melt response is expected. ET work is deferred.
RST never evaluates hourly humidity. No calibration,
precipitation multiplier or snow setting belongs to this profile.
WEPP support requires its own explicit selection and paired verification.
