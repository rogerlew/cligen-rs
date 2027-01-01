# QP4 · Reproducible delivery and simulation inputs

**EXECUTED-COMPLETE** · 31 December 2026 (Pacific) · `feat/ghcn`
· [Protocol](protocol.md) · [Contract](../../specifications/SPEC-QUANTIZED-PARQUET.md)
· [Plan](../../exec-plans/20261231-quantized-parquet.md)
· [Rust and SQL examples](../../../research/hourly-forcing/README.md)

A fresh checkout rebuilt the private v1 release byte for byte from
local B5 and E2 inputs. A standalone Rust application consumed the
relocated catalog and station files. DuckDB independently verified daily
values across both networks and hourly inputs at four sites.
This closes QP0–QP4. Distribution remains private. The experiment tests
weather inputs. It makes no estimate of the effect of quantization on
runoff, erosion or snow and makes no changes to WEPP-Forest.

## What reproduced

The [preflight](../../../research/cligen-build/hourly/preflight.sh) checked
the B5 fingerprints, roster, time axes, boundary cases and original report
counts before export. The exporter started with an empty store and rebuilt
all 1,729 station files with ten workers, with zero files reused. Export
took 53.89 s at the base revision `f7b06fdc` and 55.90 s at `aba09d72` on
this machine, excluding preflight, compilation and consumer validation.

The [delivery check](delivery.cjs) compared the relocated catalog and
every station file directly with the [QP3 originals](../20261231-quantized-parquet-qp3/package.md).
It also checked directory contents, file lengths and SHA-256 digests.
The [receipt](artifacts/delivery.json) identifies **2,526,860,003 bytes**
including the catalog. A recipient needs only this directory and a
separately trusted catalog digest. The build store, station databases and
E2 partitions stay with the producer.

## Daily projection

| Network | Stations | Local dates | Partial dates | Leap dates | Hours |
| --- | ---: | ---: | ---: | ---: | ---: |
| GHCN | 1,077 | 8,898,006 | 2,045 | 6,178 | 213,529,709 |
| SNOTEL | 652 | 4,662,470 | 77 | 3,268 | 111,898,266 |
| Total | 1,729 | 13,560,476 | 2,122 | 9,446 | 325,427,975 |

The [daily SQL](daily.sql) reads ordinary numeric columns and extracts
six complete station dates around leap day 2020. The [checks](check-days.sql)
matched Rust station counts and partial-day counts exactly. Per-station
sums of precipitation and solar energy agreed within 1e-7 mm and 1e-7 MJ/m².
On 13,558,354 complete dates, precipitation and solar totals matched
B5 exactly. Temperature and RH extrema and mean wind matched B5 at
float32 precision. For partial dates, the B5 comparison checks hours in
span only. See the [network totals](artifacts/daily-summary.csv).

## UTC alignment and conversion

The four stations were Bowie (`USW00000209`, UTC−6), Cape Hatteras
(`USW00093729`, UTC−5), Porter Canyon (`2170:NV:SNTL`, UTC−8) and
Rex River (`911:WA:SNTL`, UTC−8). Rust advanced over the common UTC
interval [394472, 489447) in hours since the Unix epoch. An independent
[SQL join](utc.sql) of four separate scans matched every field on all
379,900 rows. Of 94,975 shared hours, **11,871 crossed local dates**
between sites. Joining on local date and hour would misalign the weather.

The 30-hour leap-day request matched the corresponding 120 rows of the
long run. The [typed callback](../../../research/hourly-forcing/tests/callback.rs)
also integrated hourly precipitation depth over one hectare in a different
station order. The resulting volumes were 377.15 m³ at Rex River, 3.66 m³
at Porter Canyon and zero at both GHCN sites. See [alignment](artifacts/alignment.csv).

[Hourly tests](check-hours.sql) covered 660,327 station-hours including
partial dates. All [maximum errors](artifacts/hourly-maxima.csv) remained
within QP1 bounds after conversion back to source units, allowing 1e-9
for arithmetic. Wet hours, positive solar and wind, air temperature sign
and dew point above air temperature all retained their original classifications.
The 876 existing dew point conflicts remained visible. All 38,207 absent
wind bearings yielded absent components. No hours were extrapolated.

Summing the converted values over 27,515 local dates, including two
partial dates, gave [maximum residuals](artifacts/closure.csv) of
5.68 × 10⁻¹⁴ mm for precipitation and 1.07 × 10⁻¹⁴ MJ/m² for solar.
These residuals measure conservation of daily totals. Individual hours
still carry quantization error.

## Replay and review

From the root, use Rust 1.95.0, the cached dependencies for both locked
builds, DuckDB CLI 2.0.1, Node.js (tested on 26.0.0), jq, shasum and the
local [B5](../20261230-cligen-build-b5/package.md),
[E2](../20261231-station-explorer-e2/package.md) and QP3 outputs.
Allow 18 GiB of free space. The QP3 files serve only as the reference
for byte comparison. No weather download is needed.

```sh
bash docs/work-packages/20261231-quantized-parquet-qp4/replay.sh
```

[Replay](replay.sh) clones the committed revision locally, compiles offline
with a fresh target, [rebuilds](fresh.sh), runs the application tests,
[extracts](extract.sh) the samples and runs the SQL comparisons. It checks
all five receipts byte for byte and requires a clean checkout before printing
`QP4 receipts match`. Each run uses its own ignored `raw/replay.*` workspace.
An empty overlap, duplicate or unknown station, wrong catalog digest and a
same-length damaged station file were rejected before output.

Root formatting, Clippy with warnings denied and locked tests passed
(262 passed, 10 ignored). The separate application passed formatting,
release Clippy and two unit tests plus the real-data callback test.

Independent reviewer `qp4_review` reviewed the changes against `f7b06fdc`
and the follow-up included in `aba09d72`. No blockers remained. The reviewer
checked clocks, overlap, daily conservation and wind components. In response
to the review, the example exposes typed Rust fields and a callback, with
the original hourly provenance, exact override mask and three named daily
controls documented in the example. Full source reports remain in the
authoritative archives.
