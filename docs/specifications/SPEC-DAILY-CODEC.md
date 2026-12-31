# CLIGEN daily codec for historical replay

**Proposed research interface.** [Study plan](../exec-plans/20261231-daily-codec.md) · [Input inventory](../work-packages/20261231-daily-codec-design/artifacts/inventory.json)

## Purpose and authority

How few bytes per station-year can reproduce the timing, water balance
and erosive effects of a measured or reconstructed climate record? An
encoder sees the actual chronology. A decoder must replay a requested
range deterministically using the encoded file alone. The first consumer
is wepp-forest-rs. Optimize for hydrologic fidelity at **20× smaller
complete files**. Start with lossy hourly observations. Test whether
**one storm start per local day**, with carryover and overlap, can beat
that representation. Treat exact hourly storage as a benchmark.

This is a separate, versioned historical product. Preserve the CLIGEN
generator, its random streams, the station databases and the existing
[observed Parquet v2](SPEC-OBSERVED-PARQUET.md) contract. That profile
can generate storm fields from daily precipitation. Its output is a
useful comparator but cannot stand in for measured arrival times.
Spatial interpolation from a station constellation, stochastic starts
and future climate scenarios are later producers. None is needed to
evaluate historical replay.

## Scientific inputs

Read the private [B5 pair](../work-packages/20261230-cligen-build-b5/package.md)
through `current.json`. Pin both release IDs, database identities,
station offsets, source revisions and schema versions. Use `hourly` for
chronology. Independently reconcile `daily` and `stations` support.
The current pair covers portions of 1996–2025. The longer 1980–2025
acquisition window needs its own materialization and eligibility check.

A sample stamped `utc_start` integrates the half-open hour starting there.
Apply each station's fixed offset once. Use local standard dates without
daylight saving and a continuous UTC index for comparisons between sites.
Report offset, interval convention, coverage and missingness separately.
Respect station and variable support, including partially observed first
and last days. Never extend a record or manufacture a dry hour at a gap.
Mark clipped events and identify depths as in-record only.

Preserve source masks at their native resolution in a compact, lossless
quality stream. Distinguish measured, assembled, reviewed, outside sensor
support and unavailable values per variable. An assembled estimate may
exist outside sensor support. Keep the mask bits independent. Freeze the
two mappings before measuring compression. Include source control and
method indicators required to identify constrained or estimated timing.
Track decoder approximation separately from imputation. No daily Boolean
can confer observed status on a reconstructed hour.

## Logical records under test

The encoder is an offline Rust research tool. Prefer a single indexed file
for distribution. The following are logical requirements. DC7 selects the
byte layout after measuring real compressed files.

Allow an hourly block to encode a daily mass, a wet-hour bitmap and
quantized relative weights instead of fitting a continuous storm.
For a dry day omit the weights. For a positive total require at least
one wet slot. Decode each wet amount in proportion to its weight.
For integer output allocate the remaining ticks deterministically
with at least one tick per positive slot or use the exact escape.
The [synthetic screen](../work-packages/20261231-daily-codec-synthetic/package.md)
used real-valued shares for the model input. Production tick closure,
source continuity and arbitrary access still require verification.
Use the same decoded daily controls, masks and range semantics on all
paths. Never manufacture separately identifiable storms from a bitmap.
If a consumer needs source boundaries, carry and charge those explicitly.

| Record | Content |
|---|---|
| Header | Codec and clock versions, units, depth quantum, method IDs, source release IDs, station table, embedded templates and integrity checks |
| Station | Network and station key, coordinates, elevation, offset, supported interval, date index and independently readable block locations |
| Day | Local date, valid hour mask, **received** precipitation in mm, weather controls, source masks, offsets for new starts and active continuations |
| Storm | Unique source ID, first in-record start in seconds, elapsed duration, in-record depth in mm, boundary flags, shape ID and payload |
| Continuation | Reference to the original storm and its progress at the block boundary, with any cumulative mass anchors needed for independent reads |

Store a storm once on its initiating date. Test a fixed slot for zero or
one start against an unrestricted list on the same records. A day with no
new start can still be wet. Count overflow, merged events, extra bytes
and distortion separately. A list hidden inside the single slot counts
as a multi-start representation. Compare a tagged sparse exception for
difficult days against charging every day for more capacity.

For each storm, let `F` be the nondecreasing fraction of its depth delivered
by an absolute time. It is zero before onset and one after the end. The
amount on `[a,b)` equals the sum of `depth × (F(b) − F(a))` over active
storms. Equal cumulative values encode a dry gap. Rates add during
overlap. An event may outlast an entire block, year or leap day. The
decoder must find all carry-in sources on a random seek, without a
fixed one-day lookback or replay from the station's first year.

Preserve source-day and event mass simultaneously. Test an explicit
cumulative anchor at each crossed midnight, charge its cost, and
measure the shape error it introduces. A profile unable to meet both
constraints must signal failure or use a counted fallback. Never
silently move water to the originating date, scale a whole receiving
day, or throw away a tail. Track water already delivered and pending
at a query boundary. Compare decoded totals with independent daily
controls. Define canonical integer depth ticks and rounding in DC0.
Require exact tick conservation through overlapping and split reads.
Report original floating-point to tick error separately, including
positive traces rounded to zero. Keep an exact escape for those traces.

**Required example.** A uniform 50 mm storm starts Monday at 20:00 and
lasts 10 h. A second 32 mm storm starts Tuesday at 04:00 and lasts 4 h.
Initiated totals are 50 and 32 mm. Received totals are 20 and 62 mm.
From 04:00 to 06:00 the combined rate is 13 mm/h. A Tuesday-only read
must return the same 62 mm and the same source IDs as the continuous read.

## Other weather variables

Start with Tmin and Tmax in °C, dew point in °C, RH extrema in percent,
solar energy in MJ/m²/day and mean wind speed in m/s. Resolve direction
from hourly components in the encoder with explicit calm and missing
states. Preserve the actual source convention. Keep an exact hourly
weather control for the precipitation experiments.

Compare daily controls alone against extrema times, a small number of
hourly residuals, and exact hourly fallback. Prioritize temperature and
humidity during precipitation near freezing. Check RH bounds, dew point
consistency, night radiation, integrated solar energy and wind vector
error. Report inconsistent input values separately from new violations.
Test humidity endpoints against the [Forest interpolation contract](SPEC-OBSERVED-PARQUET.md#hourly-reconstruction-in-wepp-forest-rs).
Only score fields the consumer actually uses as hydrologically tested.
Record conversions at the adapter, especially MJ/m² to legacy solar units.

## Decoder and Forest boundary

Propose `crates/cligen-daily-codec`, a separately usable Rust library.
Start its experimental implementation with reference fixtures. Keep
candidate fitting, DuckDB, Arrow, Parquet, GIS, the CLIGEN generator
and Forest out of its core dependency graph. Support the Rust toolchain
shared with the consumer. Test a separate minimal downstream build.

- `Decoder::open` validates a borrowed byte source or a bounded range
  reader and its directory. A station and date lookup returns daily
  controls, source support and the span of available hours.
- A cursor streams source-aware piecewise precipitation, integrated
  hourly depths, cumulative breakpoints and requested weather fields.
  Use caller buffers or iterators. State is per request. Bound allocations
  by block and active sources. Prove cold seek, chunked and sequential
  reads agree, including residual rounding. Define an error bound for
  converting continuous shapes to piecewise rates and score the actual
  delivered curve.
- Reject unsupported versions, invalid ranges, corrupted blocks,
  duplicate sources, impossible curves, nonfinite numbers, overflows,
  absent continuations or inconsistent totals. No network, inference,
  implicit RNG, silent defaults or repairs in the decoder.

Target [distributed Forest at 45e406fc](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/45e406fc72e142d80d8072e95c5e7e92e6f748bb/docs/run-files/v1/hillslope.md#timed-rain).
In that configuration
untimed rain uses midnight for ordinary hourly placement. Winter has
a separate clock. Existing timed events have uniform rates. Dated
breakpoints and whole timed events have different source identities.
Test both as controls. Prefer a thin in-memory adapter to the
[timed precipitation path](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/45e406fc72e142d80d8072e95c5e7e92e6f748bb/src/continuous/precipitation.rs).
Forest owns routing, phase, infiltration and snow. Count precipitation
once. Never combine decoded arrivals with a second untimed input.

Preserve the original source depth and admission decision through all
pieces and tails. Forest's winter admission threshold is strictly above
0.1 mm per source. A 0.12 mm source split into two 0.06 mm pieces
must still enter once. Two independent 0.06 mm sources must remain
distinct. Verify gross, admitted, suppressed and pending depths, plus
receiving-hour temperature. If the existing interface loses identity,
document the limitation and test an explicit source-aware adapter.
Fail closed on unsupported simultaneous irrigation or ambiguous inputs.
Qualify this separately before enabling any production reader.
