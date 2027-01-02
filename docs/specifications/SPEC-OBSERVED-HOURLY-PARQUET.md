# Observed daily and hourly Parquet, revision 1

Status: active opt-in development profile. Downstream support is separate.
See the [standalone example and receipts](../work-packages/20261225-observed-hourly-delivery/package.md).

## Selection and authority

Use [runspec 1](SPEC-RUNSPEC.md), explicitly `mode: observed` and
`generation_profile: observed_hourly_parquet_v1`. Start from
[inp.yaml](../work-packages/20261225-observed-hourly-contract/artifacts/inp.yaml)
or the [renamed frame](../work-packages/20261225-observed-hourly-contract/artifacts/frame.yaml).
Require exactly [A3](SPEC-OBSERVED-PARQUET.md) daily mapping and station,
simulation, output and publication rules, plus one required
[hourly object](observed-hourly-v1.schema.json) inside `observed`.
Reject it on every other profile. Reject duplicate keys, unknown or null
fields, positional bindings, mixed authorities and input or destination
aliases. Resolve literal paths relative to YAML. Both weather files accept
.parquet including .prn.parquet. A producer prepares one complete local
series and resolves spatial selection, product day conventions, missing
data, joins and unit truth. Archive both files verbatim with station and
YAML. No discovery, downloads, pandas conventions or inferred defaults.

The hourly path and free-form source follow the daily rules. Map
`timestamp_utc` and `air_temperature.column` to distinct nonempty exact
case-sensitive top-level physical names. Require explicit air unit degC,
K or degF. Apply A3 numeric, conversion and codec rules. Ignore unmapped
columns. Reject climate inputs. Validate both files in physical row order,
across batches and row groups, before any generator draws or publication.

## Clock and eligibility

The transform `timestamp_utc` takes Arrow Timestamp in seconds, milliseconds,
microseconds or nanoseconds with timezone UTC or +00:00. Require exact
interval starts at native precision. Local standard time = UTC + integer
`utc_offset_minutes` in [−840,840]. Compare every instant to local January 1
00:00 minus the offset plus its zero-based row count in hours. No naive
timestamps, DST, implicit shift, sorting, resampling, interpolation or fill.
Each proleptic Gregorian daily label owns slots h = 0…23, intervals
[h:00,(h+1):00). Midnight belongs to the new day. At −480,
2020-12-31 starts at 2020-12-31 08:00Z, slot 23 covers 2021-01-01
07:00Z to 08:00Z exclusive. That endpoint starts the next year.

Exactly 24 finite values per date, no prefix or suffix. No hourly mask
or assertion of measured hourly support. Donors can be modeled. The
unchanged daily source_observed mask governs daily observational
eligibility and all 24 associated slots for comparisons requiring that
day. Require every constituent day eligible for a complete month or year.
False days still supply all forcing and participate in smoothing.

## bounded_smooth_v1

In binary64 normalize each day's converted x to (x−min)/(max−min), then
form b = L + (U−L) times that fraction for A3 Tmin L and Tmax U. Fix
the **first** minimum to L and first maximum to U (including slots 0/23).
Later ties are free. For L=U fix every sample to L. Otherwise reject a
constant donor. Minimize Σ(y−b)² + Σ(y[i+1]−y[i])² with each y in its
own day's closed interval and fixed samples as above. Include all adjacent
hours, even across midnight, dry days, year changes and masked dates.
No wraparound or external neighbors. The positive identity term gives a
unique solution.

Start with clipped b and exact fixed samples. Sweep forward, replacing
each free value by (b + left + right)/(1 + neighbor count), clipped to
bounds. Add in that order, omitting absent terms, using updated left and
previous right. Finish at the first sweep with maximum change ≤ 1e−12 °C.
Projection is nonexpansive and each update propagates at most 2/3 of
the prior maximum error. Reject nonfinite arithmetic or failure within
128 sweeps. Independent solution tolerance 5e−12 °C, exact anchors and
bounds. This extension has no measured phase or performance advantage claim.

## Output and replay

Require both text and climate Parquet. Retain A3 daily weather, source
mask, scalar dew point, humidity conversions, saturation counts, storm
engine, f32 projection and QC. Append `--generation-profile observed-hourly-parquet-v1`
to the A3 echo before any QC suffix. Daily text cannot replay typed daily
precision, humidity pairs, mask or hourly air. Use the A3 generator's
fixed seed set (cligen.f block data K1…K10), scheme cligen_randn_5_32_3,
burn 0…99999 on K1…K9, zero by default. No K10 burn option.

Use [climate](SPEC-CLI-PARQUET.md) org.openwepp.cligen.cli.parquet/3,
v2 physical policy, ordered footer and [standalone header](climate-header-v2.schema.json)
with output schema 3 in Arrow and footer and provenance 6. The
[field manifest](cli-parquet-v3.fields.json) preserves the 23-field prefix
and adds required hourly_air_c, FixedSizeList of 24 required Float64
elements in °C in receiving order. Parquet LIST alone loses fixed width.
Require Arrow schema and validate length and nullability, finite samples,
daily bounds and both extrema. Reject version, profile, digest or span
mismatches. Never select a reader by suffix alone. Older readers reject v3.

[Provenance 6](provenance-v6.schema.json) retains A3 station, geometry,
daily identity and interpretation. Append effective_runspec.hourly in
schema required order (air_temperature ordered column, unit), including
the hourly SHA-256 and fixed seed identifier. Hash compact typed effective
JSON per [SPEC-PROVENANCE](SPEC-PROVENANCE.md) for run_id. Both byte
hashes, normalized bindings, method, clock, labels and controls participate.
Append diagnostics.hourly_air_sha256 over row-major little-endian IEEE
binary64 samples. Retain A3 text digest and embedded null content digest.
[Quality 7/3](quality-report-s7-m3.schema.json) when enabled measures the
full text projection with observed passthrough and process counters.
No hourly skill score. Require [development probe 4](capabilities-v4.schema.json).
Existing profile contracts and released probes stay frozen.

Forest integration is separate. Read v3 alone, apply A3 positional flags
and parametric adapter once. Use slot h as selected air for receiving
hour h+1, including incoming storm tails, without a second diurnal
reconstruction or smoothing. Apply the [daily pair rule](SPEC-OBSERVED-PARQUET.md#hourly-reconstruction-in-wepp-forest-rs)
with this air on invoked phase hours. Neither duration nor time to peak
defines storm start. No hourly precipitation, humidity, radiation, wind,
ET or phase change is supplied here.
