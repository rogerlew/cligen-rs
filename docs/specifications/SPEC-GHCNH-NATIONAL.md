# National hourly research processing

The standalone Rust executable in `research/ghcn-rs` consumes the pinned
1980–2025 GHCNh manifest, receipts and native Parquet cache. Pass the hourly
root then a fresh work directory. Select complete stations for a smoke test
by appending their IDs or use `--pilot` for the nine development sites.
Use `--publish` alone after the two paths to build national DuckDB files.
Keep smoke results separate from a national build.
Default parallelism is one station worker per available logical CPU.
The process must fail on bad input and publish station outputs atomically.

Use the same six fields, normalization, first/last accepted bounds, missing
values, eligibility and development masks as the original regional experiment.
Use integer UTC hours since 1980-01-01, inclusive, up to 2026-01-01, exclusive.
Round instantaneous observations to the nearest hour with ties to even,
then choose the nearest sample and prefer later times on equal distances.
For airport precipitation use the last report, requiring minute 45 or later.
Discard a failed last report. Top-of-hour 345 and 382 totals cover the prior
hour. Use null for missing values and leave assumed zeros excluded.

Keep the screen and mask directories in place. The panels and masked inputs are
DuckDB views over their absolute Parquet paths. The databases preserve the
research schemas for processed stations, quality, gaps, panels, joint targets,
masked inputs, blocks and separate development and reserved answers. Never
use answers during model fitting. Record the input digest, dimensions,
policies and verification in the owning work package. No generator changes.
