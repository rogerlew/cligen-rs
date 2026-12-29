# Can ordinary hourly measurements identify a burst across the hour?

Development work on `feat/ghcn` from `f0667da`. Follow the
[heavy storm diagnostic](../20261229-heavy-storm-diagnostics/results.md).
No regional correction. No radar, lightning, special report, gust, visibility,
subhourly predictor, reanalysis or additional download. Keep all I6
panels and GHCNh confirmation records out. No production change.

## Preflight and target

Use [I3](../20261229-hourly-peaks-i3/package.md) development only.
The axis starts at 2019-01-01 00:00 UTC, ends before hour 35,016, includes
2020 leap day and respects the I2 dry margins, gaps and liquid proxy.
Of 31,818 gauge events, 3,057 have a fixed-hour maximum H strictly above
10 mm. Select the earliest H and its wetter immediate neighbor, favoring
the preceding hour on ties. Evaluate all 2,761 wet pairs. Keep the 296
events with two dry neighbors and every event at or below 10 mm on I3.
No month-level conclusions. This is historical reconstruction.

Freeze three operational outcomes from five-minute development references.
Use the identical rule on each frozen I3 trajectory. Count the dry bins
between the last positive bin in the left hour and the first positive
bin in the right. Three or more dry bins mean **separated**. Otherwise
call it a **burst** if the best 30-minute window strictly spanning
that particular boundary contains more than H. All remaining pairs are
**connected**. These proxies describe a gauge trace. They do not establish
the number or identity of storm cells. A continuous burst can fail this
strict depth test. Report the binary burst Brier score alongside the
three-class Brier score (sum of squared probability errors).

## Hourly predictors

- C0 uses the log hourly maximum, adjacent depth ratio, its square,
  orientation, normalized outer two hours, two-hour share of storm depth,
  log wet and elapsed hours, log total depth and ratio × log intensity.
- C1 adds temperature, dew point and vapor pressure deficit changes into
  and out of the peak hour from [I4R](../20261229-hourly-peaks-i4r/package.md).
  These use complete local hourly temperature and humidity means.
- C2 adds the two station pressure changes from the I4R regional proxy
  and hourly wind transitions from the nearest complete development
  series within 2–100 km. Use a single site for all speed changes and
  another single site for unsigned bearing changes if needed. Do not infer direction
  when the reported wind is calm or direction is ambiguous.
- C3 adds timing and coherence of neighboring hourly rain over the pair
  and one surrounding hour on each side. Use complete visible windows
  within 2–100 km. Include the share reporting rain, relative intensity,
  before, after and within-pair shares and between-site timing spread
  where supported. Do not infer a translation vector from one or two sites.
- C4 adds C1 and C2 jointly to C0. C5 adds all three groups jointly.

Use only the national masked development inputs, excluding I2 station
IDs, for wind and neighboring rainfall. Missing channels contribute
zero to the logit change. With no usable added channel return C0 exactly.
Pressure comes from the pinned I4R local and regional cache.
Retain the conventions and limitations of the national hour-start and
nearest-clock screen, including approximate airport accumulation windows.

## Evaluation frozen before scoring

Leave a state out and remove training stations within 150 km of any I3
gauge in that state. Group test events into 180-day UTC blocks by first
wet hour. Exclude any training storm whose padded span overlaps the
envelope of test storms in that fold extended by seven days on both
sides. The I3 comparator retains its original individual seven-day
exclusion. No storm system IDs are available.

Fit ridge multinomial logistic regression on C0. For C1–C5 use C0 logits
as the offset and estimate only the added terms on the training rows.
Use training observed means and population deviations, clamp to ±4
standard deviations and shrink slopes with penalty 0.02 times half
squared norm on mean negative log likelihood. No tuning or geographic
terms. Evaluate against I3 class frequencies and C0 on identical keys.

As a downstream utility check, distribute class probability equally
among existing I3 members in that class. Redistribute unsupported mass
uniformly over all members. Do not create, move or scale pulses. Score
weighted peak CRPS and median errors on the entire event, including
peaks outside the selected pair. Report unsupported mass, observed
coverage, sign and extreme misses. Require ≥5% equal-site three-class
Brier gain with a positive 95% lower limit, no pooled or burst reversal
and no worse peak CRPS for a promising classifier. Report paired
site and shared seven-day UTC block resampling (2,000 draws, seed
20261229) and support-specific effects. C5 against C0 is the primary
weather contrast. Conditioning I3 also requires the original 5% CRPS
gain and tail and coverage checks before further use. Treat all results
as development evidence only.

## Replay and provenance

From the repository root on `feat/ghcn` run

```sh
bash research/ghcn-rs/intensity/continuity/replay.sh
```

This research binary uses the locked Rust crate, Polars and Rayon.
DuckDB prepares the masked inputs and checks the results. Use the
[NOAA national cache](../../../research/ghcn-rs/README.md), the
[I3 replay](../20261229-hourly-peaks-i3/package.md) and
[I4R replay](../20261229-hourly-peaks-i4r/package.md). The default
locations are the national `mask-1397b0e217b4e086/dev` and each
package's `raw/run`. Set `GHCNH_DEV`, `I3_RUN` and `I4R_RUN` to absolute
paths for alternate locations. The optional first argument names a
new output directory. The default creates a fresh run under ignored
`raw/`. The script verifies both upstream receipts and 236 development
partitions before extracting predictors. It checks the
[feature hashes](artifacts/cache.sha256) and [inventory](artifacts/inventory.csv)
before launching the Rust job.

National hour 341,880 from the 1980 UTC epoch maps to I2 hour zero.
Clip the slice to the intersection with each station's observed span
and stop before 2022-12-30 UTC. Keep missing values missing. Replay
checks leap day, end hours and window extent. Use the complete I2
event and dry-margin masks. Month and year eligibility do not enter
this event test. No imputed values. NOAA USCRN supplies the paired
gauge measurements and local hourly weather. NOAA GHCNh supplies
regional station pressure, wind and precipitation. This reuses the
project's own I3 implementation and introduces no external model code.

C0 has an unpenalized intercept. The added terms have none. At each
step the solver uses one half the training second moment matrix plus
the ridge penalty as a curvature bound for each class. Fail after 500
iterations without reaching a maximum absolute gradient below 1e−8.
Group folds by first wet hour. All seven-day and sensitivity fourteen-day
bootstrap draws use the same assignment rule with blocks anchored at
the development epoch. Omit gauge replicates with zero sampled events.

For a fast rerun after the initial replay, set `run` to the verified
output directory and execute

```sh
target/ghcn-rs/release/ghcn-storm-continuity "$run" "$run/recheck"
(cd "$run/recheck" && duckdb -csv -bail < "$OLDPWD/research/ghcn-rs/intensity/continuity/report.sql")
```

The binary replays all 256 members per pair and checks hourly mass,
peak depths, timing and wet minutes against I3. The full script runs
twice, compares predictions with the [receipt](artifacts/output.sha256),
checks every aggregate and requires byte-identical serial and parallel
results. Keep Parquet and JSON sidecars local.

[Findings and review](results.md)
