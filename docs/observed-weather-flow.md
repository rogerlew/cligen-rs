# Observed weather from wepppy to WEPP Forest

**Implemented cligen-rs handoff, downstream work deferred · 23 December 2026** · [A3 implementation package](work-packages/20261223-a3-observed-parquet/package.md) · [Normative specification](specifications/SPEC-OBSERVED-PARQUET.md)

**One daily Parquet file per observed series.** Any producer can use
this interface. The runspec names the file and maps its columns to
weather variables. The `source` label records provenance only.

## Responsibilities

1. **wepppy** selects the dataset, location, spatial mode, dates, station
   and preparation steps. It owns data suitability, units and adjustments.
   It aligns all contributing datasets by date, including shared wind,
   and supplies one prepared file plus the mapping in `inp.yaml`. An
   existing file with all selected variables can pass through unchanged.
2. **cligen-rs** reads the mapped columns, generates storm timing and
   writes daily humidity extrema to `.cli.parquet` v2. The effective
   location, flags and monthly normals travel with the daily weather.
3. **wepp-forest-rs** would use its hourly air temperature to reconstruct
   humidity. Changes in snow accumulation and melt are expected.
   Evapotranspiration work is deferred.

The [CLI example](cli-guide.md#run-a-mapped-observed-series) exercises
the opt-in `observed_parquet_v1` profile. The legacy `.prn` route still
emits text and optional Parquet v1. Adopting v2 in wepppy or WEPP Forest
requires separate work.

## Binding a daily file

Use `site.prn.parquet` for a new input or an existing `.parquet` path.
In this [complete example](work-packages/20261223-a3-observed-parquet/artifacts/site.yaml),
the names on the right can change with the input. The roles on the
left define their meaning. All fields come from the same file.

```yaml
observed:
  location: station
  parquet: site.prn.parquet
  source: site-42
  calendar: gregorian_v1
  humidity: melodist_h4_v1
  columns:
    date: day
    precip_mm: rain_and_snow
    tmin_c: low
    tmax_c: high
    tdew_c: dew
    rhmin_pct: humidity_low
    rhmax_pct: humidity_high
    solar_langley_day: radiation
    wind_velocity_m_s: speed
    wind_direction_deg: bearing
```

Declare other units explicitly, for example
`solar_langley_day: {column: radiation, unit: MJ/m2/day}`.
Select the method by supplied quantities. The same product can use
different bindings when its delivered fields change.

| Available humidity | Input method | Daily output for WEPP |
|---|---|---|
| RH extrema | `melodist_h4_v1` | Preserve RH extrema for H4 |
| Daily dew point | `daily_tdew_v1` | Estimate RH extrema assuming constant daily vapor pressure |
| Daily vapor pressure | `daily_vp_v1` | Estimate RH extrema under the same assumption |
| VPD extrema | `linear_vpd_v1` | Preserve deficits in Pa for hourly interpolation |

Use `gregorian_v1` for complete observed years. When the producer
supplies padded days, select `masked_gregorian_v1` and bind a Boolean
column such as `source_observed: measured`. False marks a supplied
forcing day excluded from observation counts. Both modes require all
dates and all mapped weather values.

## What the active producers supply

| wepppy route | Delivered values | Example binding |
|---|---|---|
| GridMetPRISM, point or interpolated | RH extrema in %, temperatures in °C, precipitation in mm, solar and wind | [gridMET point](work-packages/20261223-a3-observed-parquet/artifacts/gridmet.yaml) uses `pr(mm/day)`. Interpolated output uses `pr(mm)`. Both use H4. |
| Observed and ObservedPRISM | Daymet daily dew point in °C, precipitation, temperatures and solar | [Daymet](work-packages/20261223-a3-observed-parquet/artifacts/daymet.yaml) trusts supplied TD. Derive RH extrema at constant daily vapor pressure. |
| Prism800m, observed PRISM | `ppt` in mm, `tmin`, `tmax`, `tdmean` in °C and `soltotal` in MJ/m²/day, plus separate watershed gridMET wind | [Current PRISM fields](work-packages/20261223-a3-observed-parquet/artifacts/prism.yaml) explicitly selects the daily TD approximation for H4. |

**PRISM VPD is a proposed extension.** The active 800 m bulk client
does not request VPDmin or VPDmax. The [VPD example](work-packages/20261223-a3-observed-parquet/artifacts/prism-vpd.yaml)
requires both additional fields with declared units. The proposed WEPP reader interpolates
the deficit and subtracts it from hourly saturation pressure. Never infer
a deficit pair from daily mean TD or switch methods on missing columns.
Adding the two variables to wepppy acquisition and its cache contract
is deferred. The current `ObservedPRISM` label routes to Daymet, and
`PRISM` alone selects stochastic climate.

The [producer checks](work-packages/20261223-a3-observed-parquet/artifacts/review.md)
trace these examples to current wepppy code. The PRISM source and wind
files are internal to wepppy. Future wepppy integration must verify the
same ordered calendar labels and include both wind columns in each
prepared series. For padded Daymet years the producer must mark the supplied
leap-year December 31 false. Preserve supplied dew point even when VP is present.
No A3 conversion floors dew point at Tmin.

**Source versus prepared weather.** The current PRISM adapter converts
a working copy to PRN and floors TD in the legacy text. The
mapped input uses the metric values and raw TD.
Daymet preparation can also bound solar radiation and supply shared wind
after source serialization. Specify prepared values upstream when those
transforms are intended. Source mapping alone makes no claim of identity
to the prepared legacy climate.

**Physical storage.** Snappy is lossless compression used by the current
pandas Parquet writer. Rust reads it directly. It requires no
scientific option, filename change or user conversion. The wepppy
reporting export `climate/wepp_cli.parquet` is a separate product built
from text. Select v2 by schema for [hourly forcing](specifications/SPEC-OBSERVED-PARQUET.md#hourly-reconstruction-in-wepp-forest-rs).
