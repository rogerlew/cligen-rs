# Quantized hourly climate in Parquet

Draft · 31 December 2026 · [Execution plan](../exec-plans/20261231-quantized-parquet.md) · [Packing measurements](../work-packages/20261231-quantized-parquet/package.md)

## Decision and scope

Use standard Parquet with **one fixed 24-byte column per hourly channel**.
A daily consumer can project ordinary numeric columns. An hourly consumer
can read only the weather, reference values and provenance it needs.
No Forest, generator, GIS, database server or external weather model is
needed to decode a file. This product records the chronology of assembled
historical weather. It makes no claim to recover subhourly storm structure.

The proposed schema ID is `cligen-observed-hourly-v1`. QP0 selected a
physical representation. Precision policy is provisional pending QP1.
Do not publish the v1 identifier until that decision and conformance tests
are complete. Keep [observed Parquet v2](SPEC-OBSERVED-PARQUET.md), the
[station research archives](SPEC-STATION-CLIMATE.md), [SNOTEL](SPEC-SNOTEL.md)
and [lossless explorer downloads](SPEC-STATION-EXPLORER.md#e2-record-partitions)
unchanged. The [storm codec](SPEC-DAILY-CODEC.md) remains deferred.

## File, calendar and discoverability

Each independently usable file contains one station, one strictly
increasing row per local standard date, one row group per present local
year, and Zstandard level 3 compression by default. Physical encoding
and compression level may vary without changing the decoded values.
The station key is the pair `(network, station)`. Keep the original string,
including leading zeros and colons. Never join by name or file path.

Required UTF-8 Parquet footer values are as follows. JSON values use
unique keys and finite numbers. A standalone file must be interpretable
without a companion manifest.

| Key | Required meaning |
|---|---|
| `cligen.schema` | Exact schema ID above |
| `cligen.profile` | Versioned precision profile. The candidate described here is `q8-fixed24-v1` |
| `cligen.station` | JSON with network, station, name, latitude and longitude in decimal degrees on WGS84, elevation_m, offset_hours east of UTC, first_utc_hour and end_utc_hour as integer hours since 1970-01-01T00:00Z, end exclusive |
| `cligen.clock` | `fixed-offset-start-v1` |
| `cligen.source` | JSON with strings `schema_id`, `release_id`, `database_sha256`, `encoder_revision` and object `methods` with string IDs under `air`, `moisture`, `rain`, `solar` and `wind` |
| `cligen.channels` | JSON keyed by payload name. Each value contains strings `unit`, `encoding` and `mask`, ordered string array `references` and zero-based integer `quality_bit` |

The distribution catalog lists station metadata, file locations, hashes,
date bounds, available profiles and row counts for discovery. Verify the
whole-file SHA-256 when ingesting a distribution. Do not put a file's
own digest in its footer. Subsetting or rewriting must preserve the
required footer or explicitly create a different product.

Hour `h` occupies byte offset `h`, with midnight at zero, and covers the
half-open interval starting at local midnight plus `h` hours. Subtract
`offset_hours` exactly once for UTC. Use the proleptic Gregorian calendar,
24 positions per date, including 29 February. No daylight saving changes.
Use UTC intervals for synchronized queries across sites. Expose partial
boundary dates, zero-pad excluded slots and return no weather outside
the span. All six core fields must exist within the span. A missing
direction is allowed. An interior missing core value fails this profile.
Never change a missing slot into dry weather.

## Daily columns

All fields are required and non-null unless identified as nullable. Physical
types use standard Parquet logical annotations. A scalar depth, energy or
extremum on a partial date describes only the valid hours. A daily or
monthly consumer requiring complete days filters `valid_hours = 16777215`.
A complete month or year contains every expected local date and all 24
slots per date. This time coverage says nothing about observation quality.

| Columns | Type | Definition |
|---|---|---|
| `network`, `station` | STRING | Values match the footer, repeated for ordinary SQL scans |
| `date` | DATE | Local date, signed days from 1970-01-01 |
| `valid_hours` | UINT32 | Bit h marks an in-span hour, exactly the intersection of this date and the station bounds |
| `wet_hours`, `lit_hours` | UINT32 | Strictly positive precipitation or solar energy respectively. Positive reported energy can occur at night |
| `direction_hours` | UINT32 | Hours with a supplied bearing. Differentiate calm, unavailable direction and north |
| `precip_total_mm` | DOUBLE | Sum of assembled hourly depths, mm |
| `solar_mj_m2` | DOUBLE | Sum of hourly J/m² divided by 1,000,000 |
| `tmin_c`, `tmax_c`, `dewmin_c`, `dewmax_c` | FLOAT | Air temperature and dew point extrema, °C |
| `rhmin_pct`, `rhmax_pct` | FLOAT | Relative humidity extrema, percent |
| `wind_mean_ms`, `wind_max_ms` | FLOAT | Arithmetic mean and maximum speed, m/s |

Bits 24–31 must be zero. Validity must be nonempty. Each of the other
three masks is a subset of validity. Compute sums in binary64, ordered
from hour 0 to 23. Compute extrema and mean on original values, then
round FLOAT references once to binary32, ties to even. These daily
fields are authoritative at their stored precision. Hourly rounding
may change a recomputed mean. Do not substitute a reported daily
control for a sum over the delivered hours.

## Hourly columns and reference decoder

All seven are required unannotated `FIXED_LEN_BYTE_ARRAY(24)`. Every byte
is unsigned. No lengths, terminators, native-endian words or reserved
missing code. Read as Arrow FixedSizeBinary(24) or as a 24-byte blob
where a reader exposes binary. Validate the physical schema and length.
An unsigned byte of 255 is legal. Apply masks before interpreting zeros.

| Field | Encoding ID | Decoded quantity | Mask and references |
|---|---|---|---|
| `temp_q8` | range8 | °C | valid, tmin_c, tmax_c |
| `rh_q8` | percent8 | % | valid, fixed 0–100 |
| `dew_q8` | range8 | °C | valid, dewmin_c, dewmax_c |
| `precip_q8` | mass8 | mm per interval | wet_hours, precip_total_mm |
| `speed_q8` | speed8 | m/s | valid, wind_max_ms |
| `solar_q8` | mass8 | J/m² per interval | lit_hours, solar_mj_m2 × 1,000,000 |
| `direction_q8` | bearing8 | meteorological direction from, degrees clockwise from north | direction_hours |

Use binary64 arithmetic without fast math. For nonnegative arguments
`round` means nearest integer with ties upward. Quantize using original
binary64 extrema. Decode with stored references promoted to binary64.
In the following rules `v` is an original value and `q` its unsigned code.

- **range8** uses `round((v − lo) × 255 / (hi − lo))`. Clamp roundoff
  to 0–255. A constant original range emits zeros. Decode with
  `lo + (hi − lo) × q / 255`. If stored endpoints coincide after
  binary32 conversion, return that value even if some codes differ.
- **percent8** uses the same formula with bounds 0 and 100 regardless
  of the daily extremes. Return `100 × q / 255`.
- **speed8** uses zero for calm. Positive speeds use
  `max(1, round(v × 255 / daily_max))`. Decode with
  `wind_max_ms × q / 255`. Reject a positive code with zero reference.
- **bearing8** uses `round(v × 256 / 360) mod 256`. Decode with
  `360 × q / 256`. Both 0° and 360° denote north. A clear direction
  bit requires zero padding even inside the record and returns null
  regardless of speed. Measure angular errors on the circle.
- **mass8** uses zero for a valid zero and the speed8 weight formula
  for each positive slot, using the original peak of that channel.
  Let `S` be the integer sum of all 24 codes, at most 6,120. A zero
  total requires S = 0 and an empty positive mask. Return zero in each
  valid slot in this case. Otherwise require a positive total, positive S,
  a maximum code of 255 and an exact match between positive bits and
  nonzero codes. Decode `total × q / S` in the stated order. Decode
  from the entire day even for a one-hour request. Never renormalize a
  clipped selection. Integrated totals agree to floating-point roundoff.

Use `valid_hours` as the channel mask except for `direction_hours`,
`wet_hours` and `lit_hours`. The two mass masks indicate positive slots
within validity. Their absence on a valid slot means zero. List only
physical column names in `references`, in formula order, excluding
masks and fixed conversion constants. Use the exact unit tokens
`degC`, `%`, `degC`, `mm`, `m/s`, `J/m2` and `degree` in table order.

For example, depths of 1, 2 and 4 mm at 09, 10 and 13 local produce
`wet_hours = 0x002600` and codes 64, 128 and 255 at those three indices.
All other bytes are zero. Divide 7 mm among those hours in proportions
64/447, 128/447 and 255/447. A trace beside a large peak can be rounded
up to weight one and take water from that peak. Wet timing survives,
while a peak can shift or become a tie. The decoder must not infer
storm identity, ignition timing or precipitation phase from these codes.

## Quality and control fields

These are lossless within the delivered subset. All hourly fields here
are also fixed 24-byte arrays. Unsupported network-specific streams
contain zeros. Interpret an applicable zero using the source dictionary.
Reserved bits and invalid-hour bytes must be zero.

| Array | Byte h |
|---|---|
| `raw_mask` | Original report available, bits 0–6 in payload order above. Presence is independent of acceptance. No original numeric values are included |
| `fill_mask` | Internal estimate, including adjusted hours |
| `outside_mask` | Supplement beyond sensor support within the station span |
| `review_mask` | Independent review warning. GHCN replaces a flagged report. SNOTEL can retain it |
| `grades_lo` | SNOTEL air, RH, dew point and rain grades at shifts 0, 2, 4 and 6 |
| `grades_hi` | SNOTEL speed, solar and direction grades at shifts 0, 2 and 4 |
| `rain_ingest` | GHCN 0 unchanged, 1 nominal-hour recovery, 2 aviation recovery, 3 revised, 4 unavailable gauge, 5 outage, 6 truncated report, 7 retrospective rejection |
| `rain_control` | GHCN 0 none, 1 aligned daily constraint, 2 shifted constraint |
| `rain_method` | SNOTEL 0 direct, 7 P7, 8 P8, 9 reduced, 10 supplemented, 11 exhausted daily budget |

For fill, outside and review use bits 0–5 for air, RH, dew, precipitation,
wind **vector** and solar. Wind direction shares the vector bit. The
original report mask has a separate bearing bit. Fill and outside are
disjoint. Review may overlap either. Decode two-bit grades with
`(byte >> shift) & 3`, where 0 is unavailable, 1 agency-estimated,
2 corrected and 3 verified. Quantization alone never sets a fill bit.

Carry nullable SNOTEL `reported_tmin_c`, `reported_tmax_c` and
`reported_precip_mm` as DOUBLE with nullable INT32 `tmin_grade`,
`tmax_grade`, `precip_grade` and nullable BOOLEAN `pulse_rejected`.
A missing grade may also be encoded as 0. Keep `porter_action` as a
nullable string from [Porter Canyon](SPEC-SNOTEL.md#porter-canyon-reconciliation).
Keep GHCN `timing_review` as nullable BOOLEAN. Null means unlisted,
false means listed without weak timing and true means weak timing.
No daily control confers observed status on its reconstructed hours.
A user requiring original values, full model diagnostics or reanalysis
must retain the authoritative archives.

## Standalone Rust decoder

Propose `cligen-hourly-parquet` as a separate Rust crate. A small core
decodes checked day views into caller-owned buffers. The default
`parquet` feature adds Arrow/Parquet and Zstd, footer parsing, projection
and row-group selection. Offer Arrow batches behind an adapter and
ordinary typed Rust iterators without exposing Arrow in domain structs.
No dependency on the generator, Forest, DuckDB, network services or GIS.

```rust
let reader = StationReader::open(file, Limits::default())?;
let daily = reader.days(local_dates, DailyFields::PRECIP_TOTAL)?;
let fields = Channels::PRECIP | Channels::AIR | Channels::WIND;
for block in reader.hours(utc_range, fields, Quality::Include)? {
    let hours = block?;
    // Hour starts are UTC. Unavailable bearings and clipped slots stay distinct.
}
```

This is proposed API syntax. `open` accepts an owned random-access
source such as a file or byte buffer. `metadata()` returns validated
station identity, span, clock, source, profile and approximation
semantics. `days` and `hours` take half-open ranges. Empty intersections
produce an empty iterator. A day view exposes its 24-bit validity even
when clipped. Hourly iteration emits only requested in-span intervals,
with UTC and local coordinates and typed quantities. Direction is
optional. Requested quality includes raw availability, all masks,
applicable grades, methods and controls. Report approximation through
the profile independently of reconstruction status.

Read only intersecting year groups. Project required references, masks
and codes for selected channels. Daily-only scans skip hourly data.
Read wind speed and direction together on a vector request. Bound memory
by one year per cursor and configurable limits on footer, page and
decompressed sizes. Check integer bounds before allocation. Support
independent concurrent cursors and deterministic sequential, chunked,
leap-day and random reads. A full verification mode scans all fields.

Reject unsupported schema or profile, absent metadata, wrong types or
widths, duplicate or skipped dates, invalid masks, inconsistent totals,
illegal grade or method values, reversed extrema, nonfinite values,
negative depth, energy or speed, and RH outside 0–100. Return typed
errors with station, date and field when known. Never silently reorder,
clip physical outliers, invent a missing value or enforce dew ≤ air by
altering the historical record. Report any new inconsistency in the
precision audit. A row projection validates its dependencies only.
Unknown optional extension columns may be skipped. Changes to units,
clock semantics, flags, null semantics or quantization require a new
profile or major schema as applicable.

## Conformance and release

QP0 files use experimental footer keys `qp0.layout` and `qp0.input`.
Their seven channel names match source field names for a controlled
comparison. They are private benchmark fixtures. Only the proposed
distribution uses the explicit `_q8` suffix and full footer above.
Do not advertise QP0 as a v1 release.

Require golden files from both networks, an independent SQL or Arrow
reader, corrupt-file fixtures, complete count reconciliation, lossless
quality round trips and identical range results. Include a dry day, a
trace beside a peak, constant temperature, RH near saturation, a
freezing crossing, north, calm, missing direction, offset year crossover,
a partial day and leap day. Test a daily-only consumer and a separate
hourly Rust application. Rebenchmark complete files after any precision
changes. See [next packages](../exec-plans/20261231-quantized-parquet.md#plan-of-work).
