# A3 design evidence · 23 December 2026

[Work package](../package.md) · [Independent design check](preflight.py) · [Receipt](preflight.txt)

## Static inspection

- cligen-rs `f6654a8ac007ac8e3a9c605809d1bd4d9183d697` on main.
  `crates/cligen/src/runspec.rs` defines only `ObservedSpec.prn` and
  `read_observed_input` opens `PrnReader`. `modes.rs::day_gen` assigns
  f32 inch and Fahrenheit generator inputs. `typed_output.rs` and
  `parquet_output.rs` implement the v1 writer. No mapped reader exists.
- wepppy `ef5fa09bcb5f9050331274dc59f9f7b14ed88259`.
  `wepppy/nodb/core/climate_build_helpers.py` saves gridMET and Daymet
  before PRN conversion. The PRISM path calls the in-place
  `wepppy/climates/cligen/cligen.py::df_to_prn` before saving. The
  producer must declare actual units. `climates/prism/daily_client.py`
  names VPD in hPa. Its daily mapping is prospective, without a verified
  PRISM archive. `climates/daymet/daymet_singlelocation_client.py`
  can pad December 31 with the prior day's values. Only the producer
  can attest the actual transform for an archive.
- wepp-forest-rs `608854993029a02686af38d1c833045be8575bef`.
  The current text parser reads one TD. `src/continuous/phase.rs`
  bounds RH at saturation and `winter.rs` uses TD independently in
  melt. Keep those decisions outside the climate generator.

## Ran

From cligen-rs with PyArrow 16.1.0 and PyYAML 6.0.2, run the following
with the wepppy checkout above. The optional last argument adds the
archived Blackwood case. No producer code is imported.

```sh
a=docs/work-packages/20261223-a3-observed-parquet/artifacts
/workdir/wepppy/.venv/bin/python -B "$a/preflight.py" /workdir/wepppy \
  /wc1/runs/gr/graceful-ratification/climate/daymet_observed_1063_1980-2025.parquet
```

The script pins hashes and validates example bindings, dates and finite
mapped columns against two tracked wepppy files and optionally a third
local file. Calendar mask counts apply the stated padding assumption.
They do not establish the history of individual values. PRISM was checked
for mapping syntax and units only. The Blackwood file verifies column compatibility only.
Seven rows fail the required Tmin ≤ Tmax preflight, beginning on
1980-01-17 with −3.9300566321 °C and −4.1272721930 °C respectively.
The reader must reject the file and leave correction to its producer.
The receipt lists all seven rows. Among the other 16,795 rows,
722 supplied daily dew points exceed Tmin. This motivates the
proposed 100% bound on derived RH while preserving the supplied TD.
The tracked Daymet file has 12 such rows among 365.

**Revision 2 numerical check.** Synthetic Decimal vectors exercise the
daily pairs and the two hourly paths independently of generator code.
Daymet examples use Tmin 0 °C and Tmax 10 °C. At 5 °C between those
bounds a PRISM VPD pair of 150 and 400 Pa gives 275 Pa deficit and
598.1369525813 Pa actual pressure. Interpolating the two endpoint RH
values instead would yield 623.9696072008 Pa. The example also
rejects zero pressure and checks the equal-temperature convention.

Baseline `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` passed (226 passed, 10 ignored, zero failed). There
are no production functions in this change. No Rust A3 execution or
scientific evaluation is claimed.

After the test build, `target/debug/cligen run "$a/<name>.yaml"`
returned exit 1 with unknown profile `observed_parquet_v1` for each
of gridmet, daymet and prism. This is the expected pre-implementation
boundary. The Python preflight only exercises the proposed bindings
and independent arithmetic.
