# A3 design evidence · 23 December 2026

[Work package](../package.md) · [Producer check](preflight.py) · [Receipt](preflight.txt) · [Review decisions](interfaces.md)

## Static inspection

For the wepppy examples the input authority is
wepppy `ef5fa09bcb5f9050331274dc59f9f7b14ed88259`.
Start with `wepppy/nodb/core/climate_mode_build_services.py:44–55,70,88`.
`Observed` and `ObservedPRISM` dispatch to Daymet. `PRISM` selects
stochastic climate. `Prism800m` selects historic PRISM. The earlier
review at cligen-rs `5107336` incorrectly attributed an inactive helper
to this last route. The metric source needs no inverse PRN conversion.

| Current producer | Source contract and implementation in wepppy |
|---|---|
| gridMET | `wepppy/climates/gridmet/gridmet_singlelocation_client.py:96–156` supplies point `pr(mm/day)`, `rmin(%)` and `rmax(%)`. The interpolated path in `wepppy/nodb/core/climate_gridmet_multiple_build_service.py:180–189` and `wepppy/climates/gridmet/client.py:475–497` uses `pr(mm)`. Supplied scalar TD can already have a Tmin floor. |
| Daymet | `wepppy/climates/daymet/daymet_singlelocation_client.py:105–212,275–296,495–501` supplies `tdew(degc)` and can pad December 31 in leap years. Keep that TD. `wepppy/nodb/core/climate_observed_build.py` and `climate_build_helpers.py:443–504,638–684` distinguish stored sources from later preparation, including solar adjustments. |
| Historic PRISM | `docs/schemas/prism-historic-climate-contract.md` and ADR-0082 govern the product. `wepppy/climates/prism/_bulk_protocol.py:15–17,124–162` requests and parses `ppt`, `tmin`, `tmax`, `tdmean` and `soltotal`. The bulk request omits both VPD fields. |
| PRISM storage and wind | `wepppy/nodb/core/climate_prism_build.py:35–89` writes metric `<cell>-source.parquet`, `prism800m-source-ws.parquet` and centroid `gridmet-wind.parquet`. Match the ordered calendar labels. `wepppy/climates/prism/wepp_adapter.py:39–76` converts a copy to PRN, converts solar to langleys and floors TD in the legacy CLI. The raw fields stay intact. |

At cligen-rs `5107336`, `crates/cligen/src/runspec.rs` accepts PRN
for observed input. `typed_output.rs` and `parquet_output.rs` implement
v1 output. At wepp-forest-rs `608854993029a02686af38d1c833045be8575bef`,
the text reader consumes a scalar TD. See `src/continuous/phase.rs` and
`winter.rs` for phase and melt.

## Ran

From cligen-rs with the checkout above, pandas 2.2.2, PyArrow 16.1.0
and PyYAML 6.0.2, reproduce the receipt as follows.

```sh
a=docs/work-packages/20261223-a3-observed-parquet/artifacts
scratch=$(mktemp -d)
PYTHONPATH=/workdir/wepppy /workdir/wepppy/.venv/bin/python -B \
  "$a/preflight.py" "$scratch/inputs" > "$scratch/receipt"
diff -u "$a/preflight.txt" "$scratch/receipt"
```

The script substitutes synthetic gridMET and Daymet network responses,
stubs Redis health probes at import and feeds a synthetic bulk response
to the PRISM parser. It uses pandas to write one Parquet per example
and PyArrow to resolve mapped roles. The interpolated gridMET route
was inspected statically. No archives, weather downloads, full project
builds or Rust A3 reader are involved.

All six independent files used Snappy. Mapped weather was finite.

| Example | Result |
|---|---|
| Point gridMET and [generic site](site.yaml) | 366 dates in 2020. Reversing field order and changing physical names and the source label preserved every mapped role. |
| Masked site | 366 complete forcing rows. A Boolean column marks December 31 false, giving 365 observed rows without changing weather. |
| Daymet | 365 dates in 2021 with supplied TD. Unmapped VP remains unused. |
| Prepared PRISM | The script simulates future producer assembly. It joins 365 ordered dates with centroid wind and rejects short, shifted and duplicate wind axes. Readback preserves both wind fields. Precipitation is 25.4 mm, TD is −3 °C and 8.368 MJ/m²/day converts to 200 langleys/day. |
| Extended PRISM | Current fields lack both deficits. The script adds synthetic 1.5 and 4.0 hPa columns to the prepared frame for the proposed VPD example. |

The last two assemblies are design fixtures. The current wepppy
writer still stores separate PRISM and wind sources. Integration is deferred.

Independent Decimal calculations exercise the daily pairs and hourly
paths. At 5 °C between 0 and 10 °C, deficits of 150 and 400 Pa give
275 Pa deficit and 598.1369525813 Pa actual pressure. Interpolating
endpoint RH would give 623.9696072008 Pa. The vectors include equal
temperatures, saturation, zero pressure and the freezing boundary.

Baseline `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` passed (226 passed, 10 ignored, zero failed).
These checks establish no scientific performance result.
