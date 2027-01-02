# Hourly SNOTEL solar radiation

**L3 won for missing hours in a measured record. L5 won with no local radiation history.** The [development archive](artifacts/archive.csv) contains 72,046,842 hourly estimates and readings at 534 S8 sites. The AWDB clock remains provisional. Test the alternative timing on independent data before using these values for hourly forcing.

## Results

We masked [2,969 outages](artifacts/support.csv) at 36 sites. Of 162,064 hours in those blocks, 141,953 had readings, including 132 edits. The [primary comparison](artifacts/primary.csv) covers 89,862 verified hours with a positive 15-day ERA5 maximum at that hour of day. Calculate each metric within a station before averaging across stations. Errors and signed prediction bias are in W/m².

| Model | Predictors | MAE | RMSE | Bias |
|---|---|---:|---:|---:|
| L0 | ERA5 | 133.07 | 183.30 | +93.67 |
| L1 | ERA5 and same-hour history | 63.40 | 102.18 | +7.99 |
| L2 | L1 and adjacent observations | 63.12 | 101.70 | +8.02 |
| **L3** | L2 and contemporary peers | **61.74** | **100.49** | −3.23 |
| L4 | ERA5 and contemporary peers | 114.39 | 160.57 | +69.57 |
| **L5** | L4 and regional calibration | **98.19** | **141.46** | +24.17 |

Against L0, L3 lowered MAE by 53.6% and RMSE by 45.2%. L5 lowered them by 26.2% and 22.8%. Both metrics improved at [36 of 36 and 32 of 36 sites](artifacts/wins.csv), respectively. Most of the L3 gain came from same-hour station history. This can reflect recurring site conditions. We did not model terrain shading or attribute the gain to shading.

- [Complete hidden days](artifacts/daily.csv) provided 3,747 verified totals at 24 sites. Daily energy MAE fell from 4.34 MJ/m² with ERA5 to 2.04 with L3 and 3.08 with L5. Require all 24 answers. Several western stations rarely supplied complete days. Keeping partial days for hourly tests preserves their representation.
- [Pooled daylight errors](artifacts/pooled.csv) remained lower after excluding flagged days. On 88,938 unflagged hours MAE was 123.59 for L0, 57.41 for L3 and 90.81 for L5. L3 and L5 also beat L0 separately in Alaska and the contiguous states. Alaska supplied 19 of 36 sites. [Station detail](artifacts/site.csv) shows the uneven support.
- Strong radiation remains a weakness. On 2,571 verified readings ≥800 W/m², pooled MAE **rose** from 144.24 for L0 to 160.77 for L3 and 204.93 for L5. Bias was −159.02 and −182.50 respectively. These observations include flagged days.
- [Spatial support](artifacts/spatial.csv) varies substantially. At 100 of the 498 modeled sites, no candidate station lies in the eligible distance range. Those 13,918,791 hours reduce to ERA5 under method 5. At other sites a regional adjustment can persist without a live peer. Potential peer counts do not certify reporting availability.

## Clock finding

Our [source request](../../../research/ghcn-rs/snotel/transfer.sh) uses `periodRef=END`. The screen converts `period − 87649` to the local standard hour starting at `t`, relative to 1980. The corresponding ERA5 interval ends at `t + west + 1` UTC. The database follows that contract. Neither the AWDB [START](https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1/data?stationTriplets=1001:AK:SNTL&duration=HOURLY&beginDate=2016-06-15&endDate=2016-06-15%2023:00&periodRef=START&returnFlags=true&returnSuspectData=true&elements=SRADV::1) nor [END](https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1/data?stationTriplets=1001:AK:SNTL&duration=HOURLY&beginDate=2016-06-15&endDate=2016-06-15%2023:00&periodRef=END&returnFlags=true&returnSuspectData=true&elements=SRADV::1) query changed the timestamps or values at Long Lake on 15 June 2016. This one-day probe cannot establish the instrument clock.

[Diurnal centers of energy](artifacts/centroid.csv) on verified unflagged hours were a median 1.009 hours earlier in the sensor series than in ERA5. Using longitude and fixed clock offset gives a nominal noon within a median signed difference of −0.028 h for the grid. [Correlation](artifacts/lag.csv) peaked one hour later in ERA5 at 31 sites, two hours later at four and at the original hour at one. Subtracting station, month and hour means still favored +1 over the nominal alignment for [33 of 36 stations](artifacts/cloud.csv).

The [paired diagnostic](clock.md) translated both the visible observations and hidden blocks by one hour, dropping 19 visible context hours at the air-window boundary. All 141,821 verified answers were identical. Station-balanced **all-hour** MAE changed as follows.

| Method | Original | Timestamp as start | Sites improving both metrics |
|---|---:|---:|---:|
| ERA5 | 96.83 | 82.35 | 34/36 |
| L3 | 44.35 | 43.06 | 30/36 |
| L5 | 70.57 | 60.98 | 32/36 |

The [results](artifacts/clock.csv) also include RMSE, bias and the union of both daylight windows. This comparison reuses development observations. Retain both clock interpretations for independent validation. Do not apply a post hoc per-station shift. SWINV has no screened readings in this panel and needs its own test.

## Reconstruction and provenance

The [protocol](protocol.md) fixes the clock, masks and decision rule. Two hundred twelve hourly source receipts yielded 3,009,695 accepted SRADV readings in the S8 air windows for 1996–2021. The [station screen](../20261229-snotel-screen/package.md) and extracted counts agreed. The [grades](artifacts/grades.csv) include 3,006,811 valid readings and 2,884 AWDB edits. All were retained. The [archive](artifacts/database.csv) fills only the 555,564 missing hours inside those 36 channel records. The other 498 windows have 68,481,583 explicitly modeled hours within air support. This separation prevents a modeled series from extending a measured record. Absence in this panel does not imply a station never acquired a sensor.

The [Rust implementation](../../../research/ghcn-rs/snotel/examples/solar.rs) compares similar ERA5 fluxes within ±14 days of seven 365-day offsets centered on the target year. Leap crossings can move the anniversary by one day. It uses nearby residuals up to three hours away and at most eight other stations 25–500 km away on distinct target and donor grid cells. Peers are aligned in UTC. L5 learns a regional adjustment by light and clearness class. Its held-site predictions span each full air window and use no target radiation, record boundaries or grades. The holdout scores cover available answers inside the simulated outages. They cannot verify performance at the 498 sites with no overlapping observations.

[Warnings](artifacts/review.csv) mark a daily sum above 12 kWh/m², an hour above 1,350 W/m², a reading above 100 W/m² when grid light is zero, or a complete reported zero day with over 2.5 kWh/m² of grid envelope. Predictors exclude warnings determined solely from visible observations. Reporting uses the original data. [1,838 complete days](artifacts/energy.csv) carry flags. The maximum preserved total was 129.45 MJ/m². Review `910:WA:SNTL` in particular, with 322 excessive daily totals. Timing can also cause apparent dark-hour spikes.

## Reproduction

Run from the repository root with the same screened AWDB and S8 caches.

```sh
bash research/ghcn-rs/snotel/solar.sh
```

The script verifies the development digests, fetches missing Copernicus ERA5 shortwave cells through the Open-Meteo transport if the grid cache is absent and packs 404 cells as Parquet with JSON sidecars. Rust and Polars perform the fits. DuckDB 2.0.1 builds and verifies `raw/solar.duckdb`. Use [station_hours and station_days](../../specifications/SPEC-SNOTEL.md#snotel-solar-development). The read-only archive and data caches are ignored by Git.

A clean warm replay with four Rayon workers and one Polars thread took 20.95 seconds. Masked prediction took 0.42 s, full fill 1.67 s and database assembly 8.11 s. Maximum sampled process RSS was 954 MiB. All forecast, decision, review, timing and archive receipts matched.

## Review

The forecast freeze was `2da89f0c`, followed by the selection at `fde70370`. `continuity_review` independently reviewed `583f3398..2da89f0c` before scoring and `2da89f0c..93eec424` after assembly. No blockers. The reviewer reconciled the station scores, wins, support, original and shifted clocks, and warning counts. We distinguish 1,838 flagged complete days from 1,841 flagged dates including partial days and document the fallback when there are no eligible peers.

The SNOTEL and GHCN research crates and root workspace passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. Including explicit example tests, 435 passed and 10 were ignored. No production crate changed.
