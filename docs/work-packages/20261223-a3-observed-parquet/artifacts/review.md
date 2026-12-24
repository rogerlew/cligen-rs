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
for mapping syntax and units only. Synthetic Decimal vectors use direct
maximization independent of the proposed derivative algorithm. For the
first H4 row the endpoint dew points are −5.6723 and −6.7230 °C while
the maximum is −3.9024 °C. This is why the v2 contract retains RH as
well as extrema.

Baseline `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` passed (226 passed, 10 ignored, zero failed). There
are no production functions in this change. No Rust A3 execution or
scientific evaluation is claimed.

After the test build, `target/debug/cligen run "$a/<name>.yaml"`
returned exit 1 with unknown profile `observed_parquet_v1` for each
of gridmet, daymet and prism. This is the expected pre-implementation
boundary. The Python preflight only exercises the proposed bindings
and independent arithmetic.
