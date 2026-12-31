# H1 offline freeze

From the campaign root, use Python 3.11 with pyarrow 27.0.0, DuckDB 1.3.2,
NumPy 2.4.6, SciPy 1.17.1, PyYAML 6.0.5 and jsonschema 4.26.0. The newer
DuckDB 2.0.1 wheel faulted during import on this host. Use the pinned
reader for reproduction. Run without Python assertion optimization.

```sh
a=docs/work-packages/20261225-observed-hourly-contract/artifacts
tmp=$(mktemp -d)
OPENBLAS_NUM_THREADS=1 python "$a/freeze.py" "$tmp/inputs" > "$tmp/check"
diff "$a/preflight.txt" "$tmp/check"
diff -r "$a/inputs" "$tmp/inputs"
```

The two YAML examples select equal daily forcing and hourly donors via
different physical names and units. Use the repository station
`fixtures/mt-wilson-ca/ca046006.par` as station.par. The inputs are
synthetic. Midnight Gregorian labels cover [2019-01-01,2021-01-01) local
standard time. The leap day is masked, leaving 23 eligible months and
one eligible year. UTC starts cover [2019-01-01 08:00,2021-01-01 08:00).
See [preflight](preflight.txt) for counts, SHA-256 and list readback.
The .f64le files contain consecutive days of 24 little-endian doubles.
normalized holds Celsius donors, air holds the constrained solution and
isolated holds day four solved alone. The oracle solves free tridiagonal
equations between active bounds and checks projected stationarity. Days
one and two exercise reversed boundary extrema, three a flat target and
donor, four repeated extrema. A 32 °C fall separates the two years.

## A3 trace (static, with 11 passing observed_parquet integration tests)

For the site mapping profile.rs selects observed_parquet_v1 with original
burn (cligen.f 723–737). runspec.rs resolves names, units and location.
observed_parquet/reader.rs hashes the exact buffer it reads and verifies
dates and values across groups. humidity.rs derives one pair, keeping
the mapped scalar separate. modes.rs feeds storm inputs at the observed
assignment (cligen.f 3067–3109, then clgen and windg). Legacy sentinel
and EOF semantics remain PRN-only. runspec/climate.rs preserves source
doubles and generated singles through assembly, hashes effective selection
and projects text once. parquet_output/v2.rs checks identity, header,
dates, pairs and counts. runspec/publication.rs derives text metrics,
stages all members and verifies typed readback before installation.
The new profile must change only lineage, declaration and hourly payload.
