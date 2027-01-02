# SNOTEL climate database

See [SNOTEL climate v2](../20261230-snotel-i7/package.md) for the same series with I7 factors at the 139 stations outside the Fullhart table.

Build a single research DuckDB on feat/ghcn from 8d541808. Use the 652 screened sites in the [panel](../20261229-snotel-precip/package.md), including the nine strict-only sites. Keep 1980–2025 observed support and restrict summaries to 1996–2025. The earliest eligible hour falls in 1996. Never lengthen station records. Keep this unmasked archive outside validation.

## Preflight

Use only station metadata from the fixture. The [calendar checks](../../../research/ghcn-rs/snotel/climate/pre.sql) pinned [panel digests](artifacts/panel.sha256) and [accepted counts](artifacts/counts.csv) from the independent screen before filling. Expect 111,898,267 hours, 4,662,394 complete dates, 54 partial first and 22 partial last dates before air clipping. Verify leap day, the exclusive stop and interval shifts. See [contract](../../specifications/SPEC-SNOTEL.md#station-climate-archive) and [execution plan](../../exec-plans/20261230-snotel.md).

## Open the archive

Use DuckDB 2.0.1 from the repository root. This station database needs no external files or extensions.

```sh
duckdb -readonly docs/work-packages/20261230-snotel-climate/raw/snotel-climate.duckdb
```

```sql
SELECT station, name, first_local, last_local, whole_years_in_span,
       climate_class, fullhart_factor
FROM stations ORDER BY station;

SELECT month, tmin_c, tmax_c, rhmin_pct, rhmax_pct, dew_c,
       daily_precip_mm, mx1_mm_h, mx30_mm_h, solar_mj_m2, wind_ms
FROM monthly WHERE station = '1000:OR:SNTL' ORDER BY month;

SELECT utc_start, precip_mm, obs_gauge_mm, rain_method, rain_flags,
       temp_c, dew_c, rh_pct, solar_j_m2, wind_ms, wind_deg,
       fill_mask, outside_mask, review_mask
FROM hourly WHERE station = '1000:OR:SNTL' AND local_date = '2024-02-29'
ORDER BY utc_start;
```

## Ran

The [inventory](artifacts/coverage.csv) spans 12 states and 10–30 complete years per station. We read AWDB source Parquet and applied the original quality screen. We kept 643 hourly-era sites and nine additional strict sites. These are the sites qualified for the joint weather analysis. Other instrument-only stations in the catalog have no qualifying joint window. The optional acquisition holes in [the screen](../20261229-snotel-screen/package.md) do not remove a required primary input here. Station 515:WA:SNTL is outside this cohort. At 667:MT:SNTL we use the primary precipitation channel.

At 1005:CO:SNTL the first air observation follows the start of the screened window by one hour. The [archive](artifacts/summary.csv) has **111,898,266 station-hours**, 4,662,393 complete local dates, 77 partial dates, 153,123 complete months, 12,697 whole station-years, 7,824 monthly climate rows and 133,008 wind sector rows. The [source and method counts](artifacts/origins.csv) separate the earlier records from the 645 stations with hours in 2022–25.

We used all observations in the screened records, including previously reserved sites and years. We refit the station adjustments and made all eligible donors available. The research database cannot serve as a masked benchmark. We did not read any answer keys.

### Reconstruction decisions and limits

- [S8](../20261229-snotel-s8-validation/package.md) filled 1,037,087 internal temperature gaps. The screened estimated extrema correction changed 10,806 S7 values. Air drives the humidity resolver. Keep reported zero RH and inconsistent observations flagged. [R5 and R6](../20261229-snotel-humidity-validation/package.md) supply humidity with R6 outside local support and on missing hours with flagged air. There are 155,243 reported zero RH hours in runs of at least 24 hours. Use caution with vapor pressure on those dates.
- [N2/N4](../20261229-snotel-wind-policy/package.md) retain measured speed and bearing independently. N7 applied once at 727:MT:SNTL on 2024-10-02 at 13 UTC with six prior vectors. Wind still underestimates strong events. We checked reported calm runs, high speeds and co-stamped maximum speeds where available. Ten stations provide bearings without speed.
- [L3/L5](../20261229-snotel-solar-v2/package.md) use interval starts. The archive has 4,368,099 reported hours at 98 stations, 1,291,243 L3 hours and 106,238,924 L5 hours. SWINV contributed 361,851 readings in 2022–25. On 12,260 complete unflagged SWINV days, ERA5 averaged 17.990 MJ/m² versus 11.266 reported. The corresponding SRADV difference in 2022–25 was 3.007 MJ/m². This [paired grid comparison](artifacts/light.csv) uses the raw ERA5 background for the same dates. It does not estimate error in L3 or L5. Extreme source dates remain visible, including one at 129.45 MJ/m². Review the flags before interpreting high intensities.

### Precipitation

We used [P8 with P7 fallback](../20261229-snotel-validation/package.md) to distribute daily totals or supply missing amounts. Alaska and the two calendar edges without a full PRISM alignment use P7. For natural outages we split missing days at midnight anchors and the October reset. A nonnegative bracket may constrain the total through the outage. On wet days with consistent nondecreasing gauge states, the station provides timing and the background allocates precipitation across missing intervals. Estimated gauge states can include midnight corrections, so only V and C states constrain the reconstruction. A gauge change is never a direct hourly observation. The [Rust adapter](../../../research/ghcn-rs/snotel/climate/rain.rs) and [control screen](../../../research/ghcn-rs/snotel/climate/constraints.sql) document this application to natural gaps. Earlier validation evaluated masked outages. It did not test this entire reconciliation policy.

The [daily comparison](artifacts/controls.csv) found 998 disagreements among 4,657,481 complete days with a reported total.

- At Porter Canyon (2170:NV:SNTL), all 85,269 accepted hourly reports take precedence. Where possible, distribute the remaining daily amount over gaps. The series differs from 997 daily controls. On dates with controls, its sum is 3,135.63 mm versus 4,168.14 mm reported daily. The direct conflict flag also covers one date with a modeled total. This is the only station with direct hourly PRCP. Treat its statistics separately and use caution with hourly timing throughout the network.
- At 719:OR:SNTL on 2022-04-02, a 254 mm estimated total at the screen ceiling matched an estimated gauge jump at midnight that completely reversed an hour later between equal verified readings. The initial allocation concentrated 212.51 mm into one hour. We preserved both inputs, excluded the isolated pulse, and allocated the verified two-day increase of 7.62 mm as 6.246 and 1.374 mm. This is the only rejected daily control.
- The [Fullhart table](../../../research/ghcn-rs/intensity/factors.csv) has no factor for Dsb. All 139 Dsb stations retain hourly peak summaries. Their 1,668 half-hour fields are null. The other 6,156 estimates use the published class factor on the average of complete monthly hourly maxima. These are parameter estimates. SNOTEL precipitation includes frozen precipitation, so these rates should not be interpreted as measured liquid storm intensities.

## Rebuild

From the repository root, use the [builder](../../../research/ghcn-rs/snotel/climate/build.sh).

```sh
bash research/ghcn-rs/snotel/climate/build.sh
```

Use the frozen [AWDB](../20261229-snotel/package.md) Parquet snapshot, screen, roster fixture, the temperature and precipitation validation grids and PRISM packs, the development and validation solar, humidity and wind grid caches, and the Beck grid staged for [hourly peaks](../20261229-hourly-peaks/package.md). The first run fills the remaining Copernicus ERA5 via Open-Meteo and Oregon State University PRISM AN91d cache gaps using the existing transports. Preserve the ignored caches for exact reproduction. A live upstream revision can change the pinned receipts. Tools include Rust, Bash, DuckDB, shasum, patch, Node, npm, curl and jq. The workflow stages a separate crate, leaving validation kernels and earlier releases intact. Files under raw stay out of Git.

The [checks](artifacts/checks.txt) verify physical bounds, timestamps, station order, retained values and grades, daily aggregates, rainfall budgets, complete monthly peak estimates and wind frequencies. The first assembly caught a parallel filter reordering rain rows. Sorting the clipped input by station and hour before the positional join fixed it. Keep the alignment gate enabled. The [per-station signatures](artifacts/hourly.csv) cover all five hourly outputs, dew point and masks. They check logical equivalence independently of DuckDB storage layout.

## Verification and disposition

**EXECUTED-COMPLETE** on 2026-12-30 UTC. The read-only file contains 8,003,530,752 bytes. A clean cached replay with ten Rayon workers and one Polars thread took 171.95 seconds including compilation, staged tests, assembly and checks. DuckDB assembly took 83.25 seconds. This excludes initial predictor downloads. The replay matched the five original reports and all 652 hourly signatures. We added the solar and metadata audit to both publication and existing-file verification and ran it against the final file. We removed intermediate copies and retained the new predictor caches. Reserve approximately 20 GiB of temporary space for a cached rebuild.

Formatting, Clippy on all targets with warnings denied, and tests passed at the repository root and in both research crates. Across those suites and the isolated staged crate's all-target tests, 484 passed and ten were ignored. The public reader smoke check returned 24 hours on leap day 2024 at Annie Springs and 12 monthly profiles.

Independent reviewer `snotel_archive_review` reviewed 8d541808 through 0b631501, the join correction and evidence through a68e1d8c, and the final checks through 8feb96de. The reviewer reconciled the two periods and independently matched 209,747 readings across eight channels at Porter Canyon, all 652 hourly signatures, all 7,824 monthly summaries and all six solar comparison groups. The reviewer confirmed the sorted rain join and recommended verifying the same reports on existing destinations. The [audit](../../../research/ghcn-rs/snotel/climate/audit.sh) now applies to both. The reviewer verified that change. No blockers remain. The remaining scientific limitations above apply to downstream use.
