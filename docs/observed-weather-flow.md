# Observed weather from wepppy to WEPP Forest

**Proposed handoff · 23 December 2026** · [A3 implementation package](work-packages/20261223-a3-observed-parquet/package.md) · [Normative specification](specifications/SPEC-OBSERVED-PARQUET.md)

Use the active wepppy producer code and its declared units as the input
authority. The [producer checks](work-packages/20261223-a3-observed-parquet/artifacts/review.md)
pin the inspected revision and exercise its clients on synthetic days.
No historical run directory is required.

## Responsibilities

1. **wepppy** selects the dataset, location, spatial mode, dates, station
   and preparation steps. It owns data suitability, units and adjustments.
   Future integration supplies the daily file and an `inp.yaml` mapping.
2. **cligen-rs** reads the mapped columns, generates storm timing and
   writes daily humidity extrema to `.cli.parquet` v2. The effective
   location, flags and monthly normals travel with the daily weather.
3. **wepp-forest-rs** uses its hourly air temperature to reconstruct
   humidity. Changes in snow accumulation and melt are expected.
   Evapotranspiration work is deferred.

Today `cligen run` reads observed `.prn` and writes a single daily dew
point in text and optional Parquet v1. A3 is a specification and work
package. The following examples require future implementation.

## What the active producers supply

| wepppy route | Delivered values | Proposed mapping |
|---|---|---|
| GridMetPRISM, point or interpolated | RH extrema in %, temperatures in °C, precipitation in mm, solar and wind | [gridMET point](work-packages/20261223-a3-observed-parquet/artifacts/gridmet.yaml) uses `pr(mm/day)`. Interpolated output uses `pr(mm)`. Both use H4. |
| Observed and ObservedPRISM | Daymet daily dew point in °C, precipitation, temperatures and solar | [Daymet](work-packages/20261223-a3-observed-parquet/artifacts/daymet.yaml) trusts supplied TD. Derive RH extrema at constant daily vapor pressure. |
| Prism800m, observed PRISM | `ppt` in mm, `tmin`, `tmax`, `tdmean` in °C and `soltotal` in MJ/m²/day, plus separate watershed gridMET wind | [Current PRISM fields](work-packages/20261223-a3-observed-parquet/artifacts/prism.yaml) explicitly selects the daily TD approximation for H4. |

**PRISM VPD is a proposed extension.** The active 800 m bulk client
does not request VPDmin or VPDmax. The [VPD example](work-packages/20261223-a3-observed-parquet/artifacts/prism-vpd.yaml)
requires both additional fields with declared units. WEPP interpolates
the deficit and subtracts it from hourly saturation pressure. Never infer
a deficit pair from daily mean TD or switch methods on missing columns.
Adding the two variables to wepppy acquisition and its cache contract
is deferred. The current `ObservedPRISM` label routes to Daymet, and
`PRISM` alone selects stochastic climate.

## Binding a daily file

Use `site.prn.parquet` for a new input or the producer's existing
`.parquet` path. Bind canonical roles to exact physical column names.
This example uses the interpolated gridMET layout at an illustrative
forcing location. The station still supplies generator parameters.

```yaml
observed:
  parquet: site.prn.parquet
  location: {latitude_deg: 39.13545, longitude_deg: -120.21865, elevation_m: 2057.4}
  source: gridmet
  calendar: gregorian_v1
  humidity: melodist_h4_v1
  columns:
    date: "__index_level_0__"
    precip_mm: "pr(mm)"
    tmin_c: "tmmn(degc)"
    tmax_c: "tmmx(degc)"
    rhmin_pct: "rmin(%)"
    rhmax_pct: "rmax(%)"
    solar_langley_day: "srad(l/day)"
    wind_velocity_m_s: "vs(m/s)"
    wind_direction_deg: "th(DegreesClockwisefromnorth)"
```

Use `location: station` when donor geometry is intended. Map `tdew_c`
if the producer supplies the desired scalar. For Daymet the supplied
dew point is authoritative, including when VP is present. To explicitly
choose VP instead, replace `tdew_c` with `vp_pa: "vp(Pa)"` and select
`daily_vp_v1`. No A3 conversion floors dew point at Tmin.

**Source versus prepared weather.** The current PRISM adapter converts
a working copy to PRN and floors TD in the legacy text. The stored
source remains metric and retains raw TD. A3 reads the source directly.
Daymet preparation can also bound solar radiation and supply shared wind
after source serialization. Specify prepared values upstream when those
transforms are intended. Source mapping alone makes no claim of identity
to the prepared legacy climate.

**Physical storage.** Snappy is lossless compression used by the current
pandas Parquet writer. Rust should read it directly. It requires no
scientific option, filename change or user conversion. The wepppy
reporting export `climate/wepp_cli.parquet` is a separate product built
from text. Select v2 by schema for [hourly forcing](specifications/SPEC-OBSERVED-PARQUET.md#hourly-reconstruction-in-wepp-forest-rs).
