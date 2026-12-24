# Observed weather from wepppy to WEPP Forest

**Proposed handoff · 23 December 2026** · [A3 implementation package](work-packages/20261223-a3-observed-parquet/package.md) · [Normative specification](specifications/SPEC-OBSERVED-PARQUET.md)

Today `cligen run` reads observed `.prn` and can write `.cli.parquet` v1.
That output carries one daily dew point. A3 proposes a mapped daily
Parquet reader and humidity-aware v2 climate. The examples below are
design fixtures. Current binaries must reject the new profile.

| Owner | Receives | Delivers |
|---|---|---|
| wepppy, future integration | Product, pixel or interpolation weights, dates, station selection and any explicit upstream adjustments | One location per daily Parquet file plus `inp.yaml` binding actual columns to their meanings. Supply physically meaningful values and declare their units. Record source revision, location, day convention, transforms and file digest with the run. |
| cligen-rs, A3 | The mapped file and a separate CLIGEN station parameter set for storm generation | Validated daily series with storm timing and derived humidity in `.cli.parquet` v2, a legacy-shaped text projection and provenance. No intermediate `.prn`, text editing or second weather pass. |
| wepp-forest-rs, future integration | Explicitly selected v2 climate and its profile, dates and location context | Hourly humidity at the model's air temperature and storm clock, then the selected phase rule. WEPP owns phase parameters, winter activation, melt and water balance. |

Use `site.prn.parquet` for a new daily input. Existing `*.parquet` names
are valid too. The input is a data table, so no renaming, column order,
CLIGEN footer or new wepppy writer is required. Set `observed.parquet`
and `observed.columns` in the YAML. The left side gives the physical
quantity and target unit. The right side names the actual column.

```yaml
# Inside observed, in place of the legacy prn key
parquet: ward.prn.parquet
source: gridmet
location: {latitude_deg: 39.13545, longitude_deg: -120.21865, elevation_m: 2057.4}
calendar: gregorian_v1
humidity: melodist_h4_v1
columns:
  date: "__index_level_0__"
  precip_mm: "pr(mm)"
  tmin_c: "tmmn(degc)"
  tmax_c: "tmmx(degc)"
  rhmin_pct: "rmin(%)"
  rhmax_pct: "rmax(%)"
```

This example chooses Ward Creek as the forcing site and lets CLIGEN
supply solar and wind. Use `location: station` only when donor geometry
is intended. One v2 file carries the effective header and daily weather.
WEPP can read it without locating the donor or parsing text. Select by
schema. The wepppy report `climate/wepp_cli.parquet` is a separate
export reconstructed from rounded text.

| Input and complete example | Humidity authority | Interpretation |
|---|---|---|
| [gridMET](work-packages/20261223-a3-observed-parquet/artifacts/gridmet.yaml) | RHmin and RHmax, % | Preferred MELODIST H4 candidate. One gridMET archive uses `pr(mm/day)`, another uses `pr(mm)`. Change only the mapping for that field. |
| [Daymet](work-packages/20261223-a3-observed-parquet/artifacts/daymet.yaml) | Supplied daily dew point in °C | Preserve daily TD. Derive RH extrema from constant daily vapor pressure for H4. A VP mapping is also available. |
| [PRISM metric input](work-packages/20261223-a3-observed-parquet/artifacts/prism.yaml) | VPDmin and VPDmax, hPa mapped to Pa | WEPP interpolates VPD with hourly air temperature and subtracts it from saturation vapor pressure. This is separate from station localization using PRISM normals. |

**Separate phase from other water-balance inputs.** In RH and VPD
runs, map the daily scalar separately with `tdew_c` to preserve the
producer's melt and ET inputs. The phase solver uses only the pair.
Omit the scalar binding to request the documented estimate. Use the
same scalar and weather for both arms of a phase comparison.

**Daymet is producer-authoritative.** Map `tdew_c: "tdew(degc)"` even
when VP is present. The Blackwood layout needs only this humidity field.
The inspected archive also has seven reversed Tmin/Tmax rows that
require producer attention before use. Omit both wind bindings for
that file to generate wind. To use daily vapor pressure instead,
select `humidity: daily_vp_v1`
and **replace** the dew-point binding with `vp_pa: "vp(Pa)"`. Neither
method clips to Tmin or attempts to undo upstream processing. The
proposed contract caps derived RH at 100% and records saturation counts.

**Acquisition and prepared weather can differ.** Direct Daymet input
preserves the mapped solar column. Historical wepppy preparation may
also limit radiation to the daily potential or join shared gridMET wind.
For a replay requiring those steps, have the producer supply one prepared
table and record those transforms. Preserve acquisition files unchanged.

**PRISM units depend on when the file was saved.** Use the
[wepppy archive example](work-packages/20261223-a3-observed-parquet/artifacts/prism-wepppy.yaml)
for verified post-`df_to_prn` files with gridMET wind. The inspected
builder keeps metric column names after converting three values.
The metric example above is synthetic. Select bindings from producer
lineage. Omit both wind columns if wind was absent.

```yaml
precip_mm: {column: "ppt(mm)", unit: hundredth_inch}
tmin_c: {column: "tmin(degc)", unit: degF}
tmax_c: {column: "tmax(degc)", unit: degF}
```

**What WEPP reads.** Each daily row carries one complete pair.
For `melodist_h4_v1`, interpolate from `rhmax_pct` at Tmin to
`rhmin_pct` at Tmax. For `linear_vpd_v1`, interpolate from
`vpdmin_pa` at Tmin to `vpdmax_pa` at Tmax. WEPP uses its own hourly
temperature for both. The scalar dew point remains available for melt
and the text projection. Text alone cannot reproduce either method.
See the [hourly equations](specifications/SPEC-OBSERVED-PARQUET.md#hourly-reconstruction-in-wepp-forest-rs).

A3 ends at the cligen-rs file boundary and an independent reader test.
Both application integrations, site fitting and any change to production
snow or precipitation settings are separate decisions.
