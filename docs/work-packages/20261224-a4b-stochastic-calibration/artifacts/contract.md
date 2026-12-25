# A4b-STOCH companion v1 freeze

Development only. Before any fit or validation access, the operator
authorized a separately recorded exclusion experiment **A4b-X1**.
Preserve **A4b-S0** partition holds for reversed extrema. For X1 only,
reject the entire day on a reversed temperature, RH or VPD pair in
otherwise valid native data. Preserve the raw fields and day label in
quarantine, record the failure and mark the source day ineligible.
No repair, swapping, clipping, imputation or joining across this day.
Both adjacent lags and all affected complete-period statistics are lost.
All other invalid input still fails closed. Apply this rule unchanged in
both roles and phases. S0 and X1 coincide on clean partitions.

The [sample](sample.json) resolves a bulk AN91d header by retaining it
and recording the field-specific native releases. On 1984-02-29 all
seven official grid pixels agree with Explorer at printed precision.
Solar is an91/r2112 D2 even in 1984. The other six are an81 D2.
Do not assert one vintage for the entire archive. Inventory every
variable and day. Use the bulk values at their delivered precision.
A second native check at New Meadows 2007-12-29 gives minimum 0.635
and maximum 0.508 hPa, also reversed in Explorer. ZIP SHA-256 digests
are 30fc735641b9dc143217fbf02a86e48741819fd7c809bfb9040cc15daf0aaf41
and f5a7529bbeab1da8a2af68a7798ae82a2bf7023cae57e97eadddb250fc676168.
The [single-day gridMET check](recheck.py) independently requests
2010-01-19 at Mt Wilson and reproduces Tmin 276.6 K and Tmax 276.2 K.

[Arrow schema and rejection checks](contract.py) and [golden vectors](vectors.json)
fix the field order, nullable rank and nullable previous zero-based row
index. Store the exact ordered fit rows in station.weather.parquet.
Compute solar maxima with the extracted daily routine, donor header
latitude as f32, one-based Gregorian ordinal within the year, then
widen before multiplication by 0.04184. Store full binary64 values.
Use sequential binary64 addition in date order for centers.

Hash ordered row arrays in schema order with ISO dates, one per LF
terminated line. Use UTF-8, CPython 3.12 JSON compact separators, sorted
object keys, no ASCII escaping, finite numbers only. Hash objects such
as the eligibility receipt with the same single-line encoding and final
LF. All hashes use SHA-256. Normalized rows are date, source flag,
seven availability booleans as a list and the seven normalized fields
as a list in pilot order. Keep rejected values only in private raw data
and quarantine, with null normalized vector for rejected days.

station.weather.json is one canonical object with schema_version 1,
experiment, station identity and hash, source/product and cell, input
window and role, conversion lineage and hashes, receipt hash, method,
component names and units, 24 support records (month then dry before
wet), centers and logical row digest. Each support record includes day,
year and lag counts, singleton and constant components. Report counts
at ≥1 mm, ≥10 mm and upper-tail wet rank ≥0.95. Unsupported states have
no centers. No operational reader, generator profile or new weather law.

## Development fit seal before temporal validation

The two clean builds agree byte for byte. [Seal](dev-seal.json)
binds the [reviewed input](dev-fit.json), companion, support and errors.
The fit implementation and the X1 screen are frozen at this commit.
Compare monthly and state-specific means, 5th/50th/95th percentiles
(linear), Pearson correlations between wet depth and weather, lag-one
correlations on eligible pairs by current month, and paired moisture
endpoint quantiles, covariance or correlation and joint tail counts.
Use null for undefined statistics. Include the New Meadows endpoint
diagnostics in the specification on both partitions. No tuning.
Preserve all eligible days for distributional summaries even in
incomplete periods. No monthly or annual totals on incomplete periods.
