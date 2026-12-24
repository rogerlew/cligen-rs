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

This minimal example lets CLIGEN supply solar and wind. For a full
wepppy file map those columns as in the examples below. Unmapped columns,
including an unused gridMET `tdew(degc)`, have no influence on weather.

| Input and complete example | Humidity authority | Interpretation |
|---|---|---|
| [gridMET](work-packages/20261223-a3-observed-parquet/artifacts/gridmet.yaml) | RHmin and RHmax, % | Preferred MELODIST H4 candidate. One gridMET archive uses `pr(mm/day)`, another uses `pr(mm)`. Change only the mapping for that field. |
| [Daymet](work-packages/20261223-a3-observed-parquet/artifacts/daymet.yaml) | Supplied daily dew point in °C | Pass through unchanged to daily TD, TDmin and TDmax. A file with vapor pressure can explicitly select conversion from Pa. |
| [PRISM observed](work-packages/20261223-a3-observed-parquet/artifacts/prism.yaml) | VPDmin and VPDmax, hPa mapped to Pa | A declared pairing assumption estimates humidity at the two temperature extremes. This is separate from station localization using PRISM normals. |

**Daymet is producer-authoritative.** Map `tdew_c: "tdew(degc)"` even
when VP is present. The Blackwood interpolated file needs only this
humidity field. Omit both wind bindings for that file so CLIGEN generates
wind. To use daily vapor pressure instead, select `humidity: daily_vp_v1`
and **replace** the dew-point binding with `vp_pa: "vp(Pa)"`. Neither
method clips to Tmin or attempts to undo upstream processing.

**Units are a producer declaration.** For example, if an archive holds
already converted PRN units under older headings, the producer can use
these bindings in place of the three metric ones in the PRISM example.
cligen-rs never guesses units from a name or value range.

```yaml
precip_mm: {column: "ppt(mm)", unit: hundredth_inch}
tmin_c: {column: "tmin(degc)", unit: degF}
tmax_c: {column: "tmax(degc)", unit: degF}
```

**Why retain more than two temperatures?** H4 varies RH with air
temperature. A warm afternoon can have a lower dew point than a cold
morning, and peak dew point can occur between them. The v2 climate
retains the humidity drivers as well as TDmin and TDmax. Interpolating
the sorted temperatures would lose that information. Text-only consumers
receive a single daily estimate and cannot claim an H4 run.

A3 ends at the cligen-rs file boundary and an independent reader test.
Both application integrations, site fitting and any change to production
snow or precipitation settings are separate decisions.
