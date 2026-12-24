# SPEC-OBSERVED-PARQUET — Mapped daily weather and humidity

**Proposed revision 1 · A3 · 2026-12-23** · [Flow and examples](../observed-weather-flow.md) · [Work package](../work-packages/20261223-a3-observed-parquet/package.md)

This is the prospective extension contract. No new identifier is accepted
by the current runtime. [ADR-0001](../decisions/0001-source-code-authority-port.md)
governs the split from faithful 5.32.3. The existing
[observed input](SPEC-OBSERVED-INPUT.md), [runspec](SPEC-RUNSPEC.md),
[profiles](SPEC-GENERATION-PROFILES.md), [text](SPEC-CLI-TEXT.md),
[Parquet v1](SPEC-CLI-PARQUET.md) and [provenance](SPEC-PROVENANCE.md)
remain authoritative for shipped paths. A3 must publish coordinated
revisions and machine schemas before accepting the new profile.

## Selection

wepppy or another producer supplies one daily series and its interpretation.
cligen-rs validates and converts it once. WEPP Forest will consume the
resulting climate explicitly. No file discovery, product-specific rename
pass, implicit source priority or weather download belongs in the reader.

- Extend `cligen_runspec: 1` with the opt-in profile `observed_parquet_v1`
  in `mode: observed`. Require exactly one of the unchanged `observed.prn`
  or the new `observed.parquet`. Only the latter uses this profile and
  requires the four sibling keys `source`, `calendar`, `humidity` and
  `columns`. Reject combinations with other modes, legacy PRN, implicit
  profile selection, missing or duplicate keys and unknown fields.
- `observed.parquet` is a nonempty lexical path ending in `.parquet`.
  Prefer `.prn.parquet`. Ordinary wepppy names work without copying.
  Reject a CLIGEN climate artifact as observed input by its schema identity.
  Require distinct `output.cli` and `output.parquet` (`.cli.parquet`).
  Preserve runspec relative paths, station selection, interpolation,
  burn, conditioning, overwrite and quality semantics. Check all input,
  output, companion and staging aliases before writing.
- The input identity is `org.openwepp.cligen.observed.parquet/1`,
  comprising Parquet bytes **and** the resolved mapping. Do not require
  custom producer metadata, pandas or a particular physical column order.
  `source` is a nonempty product identifier for provenance, e.g.
  `gridmet`, `daymet`, `prism_observed`. The selected method and mappings
  determine computation, independently of that label.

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
| `precip_mm` | mm of water per day | `hundredth_inch` × 0.254 |
| `tmin_c`, `tmax_c`, `tdew_c` | degC | `K` − 273.15 or `degF` with (x − 32) × 5 / 9 |
| `rhmin_pct`, `rhmax_pct` | percent | `fraction` × 100 |
| `vp_pa`, `vpdmin_pa`, `vpdmax_pa` | Pa | `hPa` × 100 or `kPa` × 1000 |
| `solar_langley_day` | langley/day | `J/m2/day` divided by 41840 |
| `wind_velocity_m_s` | m/s | — |
| `wind_direction_deg` | degree clockwise from north | — |

Require date, precipitation, Tmin, Tmax and exactly the method-specific
roles below on **every** day, dry days included. Solar is optional. Wind
speed and direction are optional together. Omission explicitly retains
the generated variable across the series. A mapped null never requests
generation. Accept scalar Float32, Float64 and exactly f64-representable
integer values. Reject null, nonfinite, invalid cast or unit, negative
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

- `gregorian_v1` declares complete source dates.
- `wepppy_daymet_padded_v1` declares a complete producer-supplied
  Gregorian axis with leap-year December 31 supplied by the producer.
  Preserve that row as delivered and mark it `source_observed=false`.
  February 29 is observed. In ordinary years every date is observed.
  [Daymet](https://daymet.ornl.gov/single-pixel-tool-guide) and the
  [A10 calendar](SPEC-A10-CORPUS.md#daymet-calendar-contract) distinguish
  raw `daymet_official_365_v1` from this padded product. Reject raw
  incomplete years here. Never shift dates, fill values or infer the
  transform from row count. A3 leaves further imputation policy deferred.

Preflight expected axis, observed and masked counts over [start, end)
with end the following January 1. A valid forcing row requires all mapped
values. Observational eligibility also requires the source mask. Only
months and years with every date eligible count as complete observations.
Generated weather diagnostics may use the full forcing axis with its mask.

## Humidity methods

Use binary64 and the liquid-water relation used for RH by
[WEPP Forest phase.rs at 60885499](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/608854993029a02686af38d1c833045be8575bef/src/continuous/phase.rs).
For Celsius T and Pa e define

```text
E(T)  = 611 exp(17.3 T / (237.3 + T))
L(e)  = ln(e / 611)
TD(e) = 237.3 L(e) / (17.3 - L(e))
```

Use pinned libm. Require T > −237.3 °C for this relation, positive e,
L < 17.3 and finite intermediates and results. The daily TD has no
Tmin floor. Let a = Tmin, b = Tmax and m = (a + b)/2.

| `humidity` | Required roles | Derivation |
|---|---|---|
| `daily_tdew_v1` | `tdew_c` | Preferred for wepppy Daymet. Copy the supplied value exactly after declared unit conversion to TD, TDmin and TDmax. No VP round trip, clipping, comparison or repair. |
| `daily_vp_v1` | `vp_pa` | Explicit alternative for Daymet VP. Set all three values to TD(VP). |
| `melodist_h4_v1` | `rhmin_pct`, `rhmax_pct` | Preferred for [gridMET](https://www.climatologylab.org/gridmet.html). Require 0 < RHmin ≤ RHmax ≤ 100. Set cold and warm RH fractions c = RHmax / 100 and w = RHmin / 100. |
| `paired_vpd_v1` | `vpdmin_pa`, `vpdmax_pa` | For [PRISM daily observations](https://prism.nacse.org/documents/PRISM_datasets.pdf), require 0 ≤ VPDmin ≤ VPDmax. Set c = 1 − VPDmin/E(a), w = 1 − VPDmax/E(b). Require both in (0,1]. Pairing deficit extrema with temperature extrema is an explicit approximation. Keep the orientation even when c < w. |

For the last two methods, use the [MELODIST H4 relationship,
Förster et al. 2016, §3.3.2, equation 9](https://gmd.copernicus.org/articles/9/2315/2016/gmd-9-2315-2016.pdf).
The PRISM endpoint construction, midpoint summary and degenerate
case below are contract choices. They are not additional observations.

```text
r(T) = c + (w - c) (T - a) / (b - a)
e(T) = r(T) E(T)
D(T) = TD(e(T))
```

For b = a use constant r = (c + w)/2. Otherwise evaluate over [a,b].
Set daily `tdew_c` to D(m), a representative value for scalar consumers.
TDmin and TDmax are the **modeled bounds** of D over that interval.
Test both endpoints. When w < c also test the unique interior maximum
if the derivative of log e changes from positive to negative.

```text
d ln e / dT = (w - c) / ((b - a) r(T)) + 17.3 × 237.3 / (237.3 + T)²
```

For b > a this derivative is strictly decreasing. A bracketed root can
be bisected until no representable midpoint remains. No interior minimum
exists. Bounds describe the continuous model, independent of the particular
24 hourly temperatures. Never substitute sorted bounds for c and w.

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
| `tdew_min_c` | Float64 required | degree_Celsius, TDmin |
| `tdew_max_c` | Float64 required | degree_Celsius, TDmax |
| `humidity_method` | UTF8 required | 1, selected method ID |
| `rh_at_tmin_fraction` | Float64 nullable | 1, c |
| `rh_at_tmax_fraction` | Float64 nullable | 1, w |
| `source_observed` | Boolean required | 1, calendar mask |

RH fields are both present for H4 and paired VPD, both null for constant
TD. Method and profile are constant per file. Require TDmin ≤ TD ≤ TDmax
within declared numerical roundoff. Keep v1 date, identity, Arrow metadata,
row group and staging rules. Declare version 2 in footer and Arrow schema.
Readers must reject unknown versions and contradictory fields.

The text companion uses the frozen 13 columns, projecting the assembled
values through the existing f32 formatting boundary. Use scalar `tdew_c`.
Append `--generation-profile observed-parquet-v1` to the command echo.
Never silently substitute text or v1 for humidity-aware output.

Extend [provenance](SPEC-PROVENANCE.md) to version 2 for this profile
only. Bind the exact input hash and schema, lexical path, source,
calendar, humidity method, normalized role/name/unit triples in the table
order and generated-field choices into effective runspec identity. Retain
station and generator lineage, RNG scheme and burn, QC, actual dates,
mask counts, mixed numeric origin and artifact versions. Keep text
hash and embedded Parquet provenance rules. Propagate the same identity
into enabled quality reports and identify text rounding in diagnostics.
Stage and validate before publication. On handled failure remove staging
files and preserve prior destinations.

## Downstream acceptance boundary

For a future WEPP reader, compute hourly RH at the existing model air
temperature by bounding the fractional position in [a,b] to [0,1] and
evaluating r. Use the actual hourly temperature in E for conversion to
hourly TD. For constant methods pass through daily TD. Preserve the
phase solver's saturation cap independently of any daily input convention.
The first phase experiment uses hourly humidity only for Harder–Pomeroy.
Keep the scalar TD for melt and the existing RST threshold logic.
No calibration, precipitation multiplier or snow setting belongs to this
profile. Later WEPP support requires its own explicit input selection,
version checks and paired verification.
