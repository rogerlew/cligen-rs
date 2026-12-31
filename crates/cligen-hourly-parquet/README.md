# CLIGEN hourly Parquet

Use this Rust crate to read a single assembled station history. The
default build accepts `cligen-observed-hourly-v1` with `q8-fixed24-v1`.
Use a path dependency on `crates/cligen-hourly-parquet` in this checkout.
The crate is independent of the CLIGEN generator and WEPP.

```rust
use cligen_hourly_parquet::{Channels, Limits, Quality, StationReader};

fn read(path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let reader = StationReader::open(std::fs::File::open(path)?, Limits::default())?;
    let site = &reader.metadata().station;
    // Read local daily totals. Exclude partial days from this example.
    for item in reader.days(i32::MIN..i32::MAX, Channels::PRECIP) {
        let day = item?;
        if day.valid_hours.count_ones() == 24 {
            println!("{} {:?}", day.date, day.precip_total_mm);
        }
    }
    // The first 48 UTC intervals within this station's record.
    let start = site.first_utc_hour;
    let fields = Channels::PRECIP | Channels::AIR | Channels::WIND;
    for item in reader.hours(start..start + 48, fields, Quality::Include) {
        let hour = item?;
        println!("{} {:?} {:?}", hour.utc_hour, hour.precip_mm, hour.temp_c);
    }
    Ok(())
}
```

Use half-open ranges. Daily dates are local standard days since 1970-01-01.
Hour keys are UTC hours since 1970-01-01T00Z. Use the latter to align
stations. An hour is one interval beginning at the key. Local day and
hour, the original day validity mask and requested fields accompany it.
No daylight saving adjustment is needed. Unrequested fields return
`None`, as does an unavailable bearing. Positive solar energy can occur
at night in the source. Wind is speed in m/s with optional meteorological
bearing from north. Hourly rain is mm, solar energy J/m², temperatures °C
and humidity percent. Daily solar energy is MJ/m².

`Quality::Include` adds per-hour flags and shared original daily controls.
Use `daily` to request those controls on a daily scan. The exact mask
uses `Field::bit()` for requested values stored in binary64. An exact
value can be imputed. Use the separate origin flags for that question.
`Field::Direction` has its own raw bit and shares the speed bit for
fill, supplement and review.

Read a file or a `std::io::Cursor` over immutable bytes. The reader
checks the footer at open and fetches projected columns by local year.
Share it by reference or `Arc` for independent range scans. Each scan
materializes at most one year at a time. Prefer contiguous ranges when
reading several hours from one year. Errors end the scan. Call `verify()`
to check the whole file, including unselected fields, and verify the
catalog digest separately. The `year_batches` Arrow adapter exposes
raw projected batches before row validation. Configurable `Limits`
bound the footer, page bodies and projected chunks. They do not cap
the entire process. The reader supports flat files and the Parquet
codecs enabled in Cargo, including Zstd and Snappy.

For existing Parquet or database applications, set `default-features = false`.
This leaves just the checked numerical core with no runtime dependencies.
Populate `EncodedDay` from the stored fields in the documented order,
call `decode_into(&mut samples)` and read `samples.get(Field::Precip, h)`.
The caller handles dates, station bounds, source flags and schema checks.
Always supply the full day, even for a single hour. Discard the output on error.

The experimental `open_qp1` entry point accepts only the bounded-linear
research files. Use `open` for distribution files. The [contract](../../docs/specifications/SPEC-QUANTIZED-PARQUET.md)
defines the exact byte order, reference equations and quality codes.
See the [separate consumer](../../docs/work-packages/20261231-quantized-parquet-qp2/consumer/)
for both build configurations.
