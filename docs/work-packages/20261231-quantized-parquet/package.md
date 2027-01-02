# QP0 · Measured Parquet packing for assembled station weather

**EXECUTED-COMPLETE** · 31 December 2026 · `feat/ghcn` from `a855a0c9`
· [Schema and decoder draft](../../specifications/SPEC-QUANTIZED-PARQUET.md)
· [Plan](../../exec-plans/20261231-quantized-parquet.md)

**Choose a 24-byte fixed binary array per channel per day.** It was
the smallest layout at all 1,729 stations. It also had the lowest read
time on both timing panels. Keep the precision profile provisional.
The common Q8 quantizer has identifiable weaknesses near saturation,
at freezing and on days with a strong burst and many trace amounts.

## Population and protocol

Use every GHCN v4 and SNOTEL v3 record in the B5 pair through the
[lossless E2 partitions](../20261231-station-explorer-e2/package.md).
The [protocol](protocol.md) and [pinned counts](artifacts/protocol.sha256)
preceded the benchmark. The [native calendar](../20261231-station-explorer-refresh/artifacts/axis.csv)
and [boundary fixtures](../20261231-station-explorer-refresh/artifacts/boundaries.csv)
matched the release. Each UTC interval start shifted by the fixed station
offset gives one local standard hour. No daylight saving adjustment.
Each day includes only hours within the span. No station, month or year
was excluded for gaps in original observations. A complete local
period requires every expected hour, including 29 February.

| Network | Stations | Station-years | Dates | In-span hours |
|---|---:|---:|---:|---:|
| GHCN | 1,077 | 24,961 | 8,898,006 | 213,529,709 |
| SNOTEL | 652 | 12,876 | 4,662,470 | 111,898,266 |
| Both | 1,729 | 37,837 | 13,560,476 | 325,427,975 |

There are 9,446 leap dates and 2,122 partial dates. All six assembled
quantities are available within the span. Direction is present in
290,644,831 hours. [Source counts](artifacts/counts.csv) distinguish
reported inputs from assemblies, including replacement and supplementation.

## Measured file sizes

One station per file, one row group per local year, Zstd level 3 and
dictionary encoding enabled. All four layouts carry the same daily
controls, validity and positive-hour masks, original report availability,
agency grades, hourly fill, outside and review flags, precipitation codes,
source identity and calendar. Only the seven weather arrays change.
The exact control stores all in-span binary64 assembled hours. The
separate raw numeric reports and research diagnostics stay in E2 or B5.

| Layout | GHCN GB | SNOTEL GB | Total GB | Bytes/day | Exact ÷ packed |
|---|---:|---:|---:|---:|---:|
| LIST of DOUBLE | 2.897 | 4.830 | 7.727 | 569.8 | 1.00× |
| LIST of UINT8 | 1.600 | 1.027 | 2.627 | 193.7 | 2.94× |
| FIXED_LEN_BYTE_ARRAY(24) | 1.517 | 0.990 | 2.507 | 184.9 | 3.08× |
| BYTE_ARRAY | 1.631 | 1.037 | 2.667 | 196.7 | 2.90× |

Decimal GB, sums over files including metadata. See [column bytes](artifacts/sizes.csv)
and [wins by station](artifacts/wins.csv). The two variable-length layouts
stored only positive weights for rain and solar. Fixed retained all 24
clock positions. Fixed won each of the seven column totals on each
network, including rain, where the advantage over variable binary was
only 101,714 bytes across both networks. Compression of the zeros offset
the benefit of removing dry positions. Fixed also needs no rank lookup.

The fixed layout saved 67.6% overall, 1.91× on GHCN and 4.88× on SNOTEL.
It saved 120 MB against lists and 160 MB against variable binary.
Of the 2.507 GB, 0.928 GB was outside the weather payloads. The earlier
[synthetic rain screen](../20261231-daily-codec-synthetic/package.md)
compared rain against dense uncompressed integer amounts. These results
do not establish 20× compression for full climate files.

## Throughput

Apple M4, ten logical cores, Rust 1.95.0, Arrow and Parquet 59.1.0,
DuckDB 2.0.1. The first ten-worker release run took 67.28 s from source
reading through verification of all four encodings. A second run with
extra diagnostics took 75.74 s while other build work was active. These
exclude compilation, preflight, separate reader timings and SQL reports.
The [writer measurements](artifacts/write.csv) include array construction
and Parquet encoding in worker time. They exclude shared source loading,
quantization, file writes and verification.

Median milliseconds to read all columns and materialize all seven
hourly quantities in binary64 from compressed memory, one worker.
Select 16 equally spaced station indices per network in catalog order
including the endpoints. Use one warm-up followed by three passes
rotating layout order. GHCN had 133,440 dates and SNOTEL had 122,682.

| Network | Exact | List | Fixed | Variable binary |
|---|---:|---:|---:|---:|
| GHCN | 207.70 | 205.73 | **120.41** | 139.20 |
| SNOTEL | 236.25 | 191.54 | **105.49** | 123.21 |

[Panel timings](artifacts/panel.csv) and [medians](artifacts/read.csv)
describe this Rust reader on this hardware. Cached decoding excludes
storage latency. Daily projections and production cursor performance
remain unmeasured.

## Numerical fidelity

The three Q8 layouts decode to the same weather. We used all valid
hours except for direction, which uses only supplied bearings and circular
error. [Absolute errors](artifacts/errors.csv) are relative to the
full-precision assembled series. They quantify storage loss independently
of reconstruction accuracy.

| Channel | Mean absolute error | Largest absolute error |
|---|---:|---:|
| Air temperature, °C | 0.00932 | 0.183 |
| Relative humidity, percentage points | 0.0959 | 0.196 |
| Dew point, °C | 0.00541 | 0.167 |
| Rain per hour, mm | 0.000276 | 3.986 |
| Solar energy, J/m² per hour | 1,122 | 129,960 |
| Wind speed, m/s | 0.00410 | 0.223 |
| Wind bearing, degrees | 0.347 | 0.703 |

All 32,154,752 wet hours retained their position. Solar and wind speed
also retained positive support. The largest absolute errors in daily
rain and energy totals were 2.56e-13 mm and 7.45e-14 MJ/m² respectively.
Rain MAE over wet hours alone was 0.00280 mm.

**Additional diagnostics.** Following the first pass we added descriptive
tail counts without changing the codec or selection rule. The [effects](artifacts/effects.csv)
show 28,030 hours with rain errors above 0.1 mm. Of these, 169 hours
on 165 station-dates at 117 GHCN stations exceeded 1 mm. No SNOTEL
hour exceeded 1 mm. At USW00093729 on 28 September 1997 the 06:00
peak dropped from 69.479 to 65.493 mm while the day retained 71.4 mm.
Nineteen of the 21 wet hours received a minimum weight of one. The
same issue affects positive low-energy solar slots.

Among wet hours 137,795 switched sides of the test `temperature < 0°C`.
Of these 137,694 began at exactly zero. This is a threshold diagnostic,
not an estimate of snowfall change. Independent rounding created
4,113,875 hours of dew point above air temperature where the original
pair was ordered. Only 151 new excesses exceeded 0.1°C. The maximum
was 0.229°C. [QP1](../../exec-plans/20261231-quantized-parquet.md#plan-of-work)
will test preservation of these constraints and exceptions for large
allocation errors before freezing a decoder profile.

## Reproduction and verification

With B5 and E2 present, run from the repository root.

```sh
bash docs/work-packages/20261231-quantized-parquet/replay.sh
```

The [script](replay.sh) pins the releases, compares calendar fixtures,
[checks counts](preflight.sql), builds the [Rust experiment](../../../research/quantized-parquet/src/main.rs),
checks file and manifest digests, verifies each row group and runs
[scoring](score.sql) and [independent SQL decoding](interop.sql).
Comparisons treat signed zero as equal in the native preflight.
Parallel DuckDB reductions can print the minimum bearing as either sign
of zero. A replay exposed this CSV difference and led to comparing
typed values in both directions. No source value or expected count changed.

Two exports produced byte-identical files in all 6,916 cases. DuckDB
checked the [physical types](artifacts/types.csv) and matched all three
Q8 layouts over [8,161 dates](artifacts/interop.csv). Its rain and
solar codes also matched independently calculated weights from the
exact control. Repository formatting, Clippy with warnings denied and
tests passed (256 passed, 10 ignored). The standalone research crate
passed release formatting, Clippy and its unit fixture. No production
generator or hydrology code changed.

**Independent review.** Reviewer qp_review compared the working tree to
a855a0c9. All file lengths, station winners, aggregate errors and timing
medians matched. Independent source reconstruction over ten station-years
matched every assembled value, code, mask, grade and precipitation
indicator over 79,072 hours. All 40 additional tail metrics checked on
five stations and 42,248 dates matched. The review clarified missing
bearing padding, quantizer versus decoder precision, bit order and named
footer keys in the draft. No outstanding blockers to the packing decision.

A fresh end-to-end replay after the signed-zero fix matched every
deterministic receipt. Its ten-worker export took 67.05 seconds.
Only the two interop stations in each experimental layout were kept
locally under `raw/samples/` along with small diagnostics. Full scratch
exports were removed after verification. No station data entered Git.
