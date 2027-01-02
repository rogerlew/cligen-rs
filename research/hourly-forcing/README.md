# Reading historical weather in a simulation

This standalone Rust example uses the [v1 reader](../../crates/cligen-hourly-parquet/README.md).
The input directory contains `catalog.json` and `stations/`. Keep that tree
intact when copying a release. Supply the expected catalog SHA-256 from
a trusted source separate from the delivery. The example checks the catalog
on open and verifies each selected file before decoding. It limits each
file and the catalog to 16 MiB.

## Try the private QP3 release

From the repository root with the [local distribution](../cligen-build/hourly/README.md)
available, run the following commands.

```sh
p=docs/work-packages/20261231-quantized-parquet-qp3
id=$(jq -er .release_id "$p/artifacts/release.json")
root="$p/raw/distribution/releases/$id"
export CARGO_TARGET_DIR="$PWD/target/qp4"
cargo build --manifest-path research/hourly-forcing/Cargo.toml --release --locked
bin="$CARGO_TARGET_DIR/release/hourly-forcing"
"$bin" "$root" "$id" daily
"$bin" "$root" "$id" hours 439710 439740 GHCN/USW00000209 SNOTEL/2170:NV:SNTL
```

`daily` emits a JSON array with one summary per station, including partial
dates. `hours` emits one JSON object per site per UTC hour in request order.
The example covers 06:00 UTC on 29 February through 12:00 UTC on 1 March
2020, excluding the final endpoint. Use the typed callback below to avoid
serializing the weather in a model loop.

## Daily SQL

In DuckDB, start in the verified release directory. Daily columns are
ordinary Parquet values. This query selects complete local standard days.
Each set bit in `valid_hours` denotes an in-span hour, including filled
hours. Remove the mask filter to include boundary dates and inspect
`bit_count(valid_hours)` before comparing their totals with full days.

```sql
SELECT network, station, date, precip_total_mm, solar_mj_m2, tmin_c, tmax_c
FROM read_parquet('stations/*.parquet')
WHERE valid_hours = 16777215 AND date = DATE '2020-02-29'
ORDER BY network, station;
```

## Hourly Rust

The [integration test](tests/callback.rs) accumulates water volume over
one hectare at each site independently. The same loop fits in an application
using `anyhow` and a path dependency on `hourly-forcing`.

```rust
use hourly_forcing::Release;
use std::path::Path;

fn volumes(root: &Path, digest: &str) -> anyhow::Result<[f64; 2]> {
    let release = Release::open(root, digest)?;
    let keys = ["GHCN/USW00000209", "SNOTEL/2170:NV:SNTL"].map(String::from);
    let mut volume_m3 = [0.0; 2];
    release.steps(&keys, 439710..439740, |_utc, sites| {
        for (volume, site) in volume_m3.iter_mut().zip(sites) {
            *volume += site.precip_m * 10_000.0;
        }
        Ok(())
    })?;
    Ok(volume_m3)
}
```

UTC hour numbers count interval starts since 1970-01-01 00:00 UTC.
`steps` intersects the half-open request with every selected station span.
It rejects duplicate or unknown sites and an empty intersection. Each callback
receives one complete set in key order. Check the returned result before
committing simulation output. An error can follow earlier valid steps.
Memory includes each selected file and its active decoding buffers.
The reader normalizes a full local day before clipping the UTC interval.

| Field | Interpretation |
| --- | --- |
| `local_day`, `local_hour` | Days since 1970-01-01 and hour 0–23 on the station's fixed standard clock |
| `air_k`, `dew_k`, `rh_fraction` | Air and dew point in kelvin, relative humidity divided by 100 |
| `precip_m` | Depth accumulated over the hour in metres |
| `solar_w_m2` | Hourly energy in J/m² divided by 3,600 seconds |
| `wind_ms`, `wind_from_deg` | Speed in m/s and optional direction from which wind blows, clockwise from north |
| `east_ms`, `north_ms` | Components in m/s, both absent when direction is missing, even at calm |

Each step retains release and site identity, coverage, the nine hourly
provenance bytes and three daily controls (`timing_review`, `pulse_rejected`,
`porter_action`). `exact_mask` identifies binary64 overrides. Use `raw_mask`
and `fill_mask` to distinguish original and reconstructed values. See the
[schema](../../docs/specifications/SPEC-QUANTIZED-PARQUET.md) for bit assignments
and the reader for other daily controls and footer metadata. The adapter
preserves source conflicts. It leaves precipitation phase, storm shape and
simulation policy to the caller.

See [QP4 validation](../../docs/work-packages/20261231-quantized-parquet-qp4/package.md)
for the independent checks against both networks.
