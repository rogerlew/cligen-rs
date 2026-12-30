# Reconstruct temperature, humidity, wind and radiation at 1,077 GHCN stations

On feat/ghcn from 230b7882. Retrospective research only. No reserved answers or comparison outputs. Keep the original release and previous grading windows intact. Use the [candidate intervals](../20261230-ghcn-eligibility/package.md) intersected with the station's first and last accepted air and rainfall reports, 1996–2025, UTC hour starts and fixed winter local offsets. No extrapolation of station bounds. Reuse the [national models](../20261229-station-national/package.md), retaining provenance for observations, internal gaps and supplementary estimates outside individual sensor histories. This run covers the four remaining measures. Precipitation remains a separate reconstruction.

The preflight confirmed 1,077 IDs, 213,529,709 hours, 211,743,741 measured temperatures, 204,050,562 RH, 186,993,634 dew points, 201,114,774 wind speeds and 148,480,074 directions. Check Gregorian leap dates and contiguous keys. Include partial boundary dates, using complete local days only for daily extrema and no assumption about month or year completeness. Check the original QC masks, simultaneous wind pairs and USCRN interval-end labels. Keep the original non-continental fallbacks. Use station batches and cache grid inputs as Parquet with sidecars. No production replacements.

## Result

All 1,077 stations have continuous series across their individual intervals. The [station inventory](artifacts/coverage.csv) covers 213,529,709 hours and 8,898,006 station-days, including 6,178 February 29 dates. We calculated summaries for 8,895,961 full days. The other 2,045 dates contain only the available portion of the day. All five scalar weather outputs are finite. Wind direction is null for exactly the 33,354,477 calm hours.

| Hourly measure | Observation retained | Within-record estimate | Supplement outside sensor record |
|---|---:|---:|---:|
| Air temperature | 211,740,415 | 1,789,294 | 0 |
| Relative humidity | 204,048,690 | 1,998,239 | 7,482,780 |
| Dew point | 186,981,285 | 1,947,948 | 24,600,476 |
| Wind vector | 161,220,270 | 27,063,316 | 25,246,123 |
| Solar energy | 21,776,156 | 121,323 | 191,632,230 |

Each row sums to the full station-hour count. [Review flags](artifacts/review.csv) identify 40,961 distinct hours with at least one replaced report. These hours are included in the estimate columns. Wind requires a verified pair, including reported calm. Direction used the ERA5 fallback in 99,485 hours. The [radiation breakdown](artifacts/radiation.csv) includes 103,995,145 F4 and 87,637,085 F0 hours. All but 38 F0 hours have zero grid energy. See the [cohort totals](artifacts/summary.csv) for the split by precipitation history.

The local file `raw/output/weather.duckdb` is 5,073,285,120 bytes in DuckDB v2.0.1. Its SHA-256 is `7cf07ff6d9eb4b5037a145e45d1672f544c292666cab5df71530ad2992b52418`. It contains 36,677 source digests. A second read independently verified the checksum and reproduced all summary files. The checksum identifies this build. Database storage layout may differ on replay.

The ERA5 download took 20 min 1 s. PRISM ran in parallel for 10 min 52 s. Grid packing, verification and temporary file removal took 61 s. With eight Rayon workers and one Polars thread, the model pass took 307.90 s including input checks. Solar took 3.83 s, wind 39.92 s and joint temperature and humidity 255.61 s. Assembly and verification across 54 batches took 162.79 s.

## Temple instrument review

After inspecting the initial archive we excluded **34 consecutive air and RH reports** at Temple, Texas (USW00093984), July 12, 2012 at 05 UTC through July 13 at 14 UTC inclusive. [The hour-by-hour ledger](artifacts/temple.csv) includes both adjacent hours. The instruments reported a jump from 27 to 54 °C, and a drop from 46 to 29 °C at the other end. All 34 temperatures exceeded the median of eight neighboring stations by at least 10 °C. At the reported peak of 56 °C, ERA5 gave 32.0 °C, the neighbor median was 32.5 °C and the PRISM day had a maximum of 34.0 °C. The 24 °C ERA5 departure fell just inside the standard 25 °C limit. Six hours elsewhere in the episode already tripped that limit.

Retain the original source columns. The dew point stayed within 2.75 °C of ERA5 throughout. The reported RH is consistent with the bad air measurements, so using RH and dew point together would reconstruct the error. [Exclude air and RH](../../../research/ghcn-rs/station-expanded/temple.rs) before fitting T14/H13, keep the measured dew points and derive RH again. All affected hours carry bits 1 and 2 in both fill and review masks. This adds 28 reviewed hours and restores six previously discarded dew points. The mean absolute difference from the eight-station median drops from 20.14 to 0.66 °C. Those stations contribute to the model, so this is a consistency check only.

At 20 UTC the reconstructed air temperature is 33.35 °C and RH is 51.46%. July 12 local extrema are 23.00 and 33.73 °C. July 13 now peaks at 36.00 °C. The full Temple refit shifts estimates outside the episode by at most 0.27 °C for air, 0.20 °C for dew and 0.91 percentage points for RH. No other retained observations changed. No other station used Temple as a thermal donor. [The incremental rebuild](../../../research/ghcn-rs/station-expanded/temple.sh) verifies the original file hash, reconstructs only Temple, and checks sensor, wind, solar, date and source integrity before replacing the file. The normal full replay includes this correction. Recomputing Temple's thermal record took 1.22 s. The incremental rebuild with compilation and archive verification took 27.88 s.

## Limits for normals

The [extreme-hour diagnostic](extremes.sql) lists air above 50 °C or dew point outside −80 to 40 °C. Run `duckdb -readonly output/weather.duckdb < ../extremes.sql` from `raw`. These cutoffs isolate examples for review. The [231 hours at seven sites](artifacts/extremes.csv) include 216 hot hours at Stovepipe Wells. ERA5 and point measurements can differ substantially. Across the extracted sample, 10 hours at four sites differ from ERA5 by over 15 °C in air temperature or over 30 °C in dew point. Prioritize these for examination before deriving normals.

- The coldest reported dew point, −92 °C at Grayson Co AP, Texas, differs from ERA5 by about 91 °C.
- Seven dew points above 40 °C survived through rederivation after the solver rejected the original dew report. Six were at Belleville Scott AFB, Illinois, and one at Hillsboro Muni AP, Texas. The largest was 49.38 °C from retained air of 52.9 °C and RH of 84%. This is a limitation of checking each measurement separately.
- The [previous solar review](../20261229-station-national/package.md#radiation-review) applies. Five Panther Junction 2 N days exceed 40 MJ/m². The maximum is 42.04 MJ/m² on August 3, 2012.

The extreme-hour diagnostic changes no weather value, eligibility decision or release grade. The only additional exclusion is the documented Temple episode. Completion measures coverage. It does not establish skill at the new stations.

## Coverage and record limits

The [precipitation study](../20261230-ghcn-rain-o7/results.md) tested masked windows. This run uses the original observations. Its 421 hourly and 656 daily candidates refer to the precipitation cohorts. Both have hourly weather here. The roster spans all 50 states. The station window starts at the latest of local January 1, 1996, the start of the candidate segment and the first accepted hours for air and hourly precipitation. It ends at the earliest of the segment end, the last accepted hours for those two variables and the end of the available 2025 UTC axis. We do not extend the last local date to midnight.

The intersection shortens 628 windows by 19,475,081 hours in total. Three records are now shorter than ten years. All three remain available with their actual endpoints.

| Station | First local date | Last local date | Hours |
|---|---|---|---:|
| Panama City Bay Co AP (USW00003882) | 2002-06-14 | 2010-05-10 | 69,281 |
| Roanoke Rapids Halifax Co AP (USW00093781) | 2002-08-28 | 2009-06-23 | 59,769 |
| Utica Oneida Co AP (USW00094794) | 2002-06-14 | 2007-01-17 | 40,275 |

Use the [schema](../../specifications/SPEC-GHCN-WEATHER-SUPPLEMENT.md) for units, masks and date semantics. Daily summaries require a full 24 hours at the station's fixed offset. Gregorian leap days are included. For a complete calendar month or year, require every expected local date and 24 hours per date. To assess observational support, count the relevant mask bits, including supplementary hours. The archive assigns no monthly grades. The precipitation evaluation still uses its original windows.

## Reconstruction

- Read 29,991 GHCNh station-years. Check every station's counts against the independent gap inventory for each of six channels before running the models. The [inventory](artifacts/inventory.csv) counts a station with an original record even if its sensor never overlaps the selected window. For example, 1,061 stations have a speed record and 1,060 have speed measurements inside the window. Retain the original accepted reports when the consistency screen replaces a value.
- Use the frozen [station reconstruction](../20261229-station-reconstruction/package.md) and [national](../20261229-station-national/package.md) kernels. Up to eight eligible development stations between 1 and 300 km supply departures. Air temperature has neighbors at 1,072 targets and dew point at 1,069. Sample the 2024 USGS 3DEP terrain at 1,749 points.
- Sample Copernicus ERA5 via Open-Meteo at 1,008 target cells and 562 additional donor cells. Temperature and dew point are instantaneous. Move precipitation and shortwave accumulations to the start of their hour. Retain both wind components. ERA5 precipitation is a humidity predictor here.
- T14 uses Oregon State University PRISM Climate Group daily extrema at 1,012 stations. The 800 m PRISM cache contains 11,089,496 station-days and one extra set of extrema ending at noon UTC on January 1, 2026 to cover the last grid day. The 55 Alaska and 10 Hawaii stations use T13. H13 uses mean dew point with PRISM, and tapers between H9 and H6 elsewhere. Where both humidity measurements lack bracketing observations, the solver can use ERA5 dew point limited to air temperature. It derives missing companion values from available observations.
- Require wind components from the same source report. The 161,220,270 accepted vectors include 30,277,965 calm observations. Direction is undefined at zero speed. W5G operates at 933 sites with at least 720 pairs. Two sites have fewer pairs and 142 have none. The sparse and spatial branches can retain measured speed even when direction is estimated. For each geographic tile, select the full neighbor set before loading data, keeping donors on both sides of tile boundaries.
- Read 2,872 NOAA USCRN Hourly02 files for 141 stations. Move interval ends back an hour. There are 21,803,255 valid reports at 125 stations before the national radiation checks. S2 fills internal gaps using station history. F4 transfers calibration from the existing independent pool, excluding the target, its grid cell and donors within 25 km. F0 uses ERA5 directly.

## Replay

Use the same national archive, station screening, donor panels, DEM, Node OM reader and native DuckDB installation as the [national build](../20261229-station-national/package.md#reproduce). Keep the [grading roster](../20261230-ghcn-rain-grading/package.md) at `raw/grading/base.csv` via the link created by `init.sh`. The scripts use macOS Bash, BSD sed, jq, Rust and the national data acquisition tools. Node handles OM transport. Rust with Polars and DuckDB handle reconstruction and database assembly.

From the repository root, run the following.

```sh
export POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=8
src=research/ghcn-rs/station-expanded
PRUNE_OUTPUTS=1 bash "$src/replay.sh"
bash "$src/parity.sh"
```

The [runner](../../../research/ghcn-rs/station-expanded/replay.sh) checks the pinned roster and measurement counts. It reuses compatible grid cells and verifies their digests. Each 20-station transaction checks all input keys, physical ranges, observation retention and station-hour uniqueness. With `PRUNE_OUTPUTS=1` it removes only that batch's temporary model outputs after checking hourly and daily counts in the committed file. If assembly stops, resume with `PRUNE_OUTPUTS=1 bash "$src/publish.sh"` on the same inputs. Replaying with an existing `raw/output/weather.duckdb` checks its contents and SHA-256. For a fresh build, start in a new empty package raw directory with the same upstream data. All large data products are ignored by Git.

## Verification and review

The repository passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (256 passed, 10 ignored). No production functions changed. The separate release-mode research crate passed its ten tests and Clippy with warnings denied. The Rust tests exercise the 2000 leap day, the 1996 and 2025 endpoints, and the ERA5 chunk boundary. Rebinding the revised runner to the original 202 stations reproduced all 404 thermal and wind Parquet files byte for byte.

Independent reviewer `expanded_review` assessed `230b7882..73b19b62` and verified fixes through `1face032`. The initial SQL counted the interval between the first and last available reports inside each window as sensor support. That incorrectly treated 446 hours for each of RH and dew point as supplementary at 60 stations. The corrected SQL clips the full sensor record to the station window. A disjoint speed period at USW00093784 now has null clipped endpoints and retains its historical endpoints. Daily averages and totals use a single thread over ordered hours to avoid rounding differences between parallel sums. The reviewer independently verified all station IDs, cohort assignments, bounds and 6,462 sensor records, then reproduced the original 39,857,321 hourly masks (excluding the precipitation bit) and 1,660,896 daily weather summaries exactly.

The reviewer verified the initial database against the staged source observations, solar files and vector pairs. They reproduced all daily summaries and masks. After the Temple correction at `f5d31a1e`, an independent comparison confirmed exact agreement for all 213,405,107 hourly and 8,892,813 daily rows at the other 1,076 stations. At Temple, source observations, wind, solar and sensor bounds were unchanged. Besides the 34 reviewed hours, the refit changed previously estimated values at 2,979 hours. The comparison found no changes to flags or retained measurements outside the reviewed interval. The reviewer found no unresolved issues.

## Read the file

From `docs/work-packages/20261230-ghcn-multivariate/raw/output`, open `weather.duckdb` read-only in DuckDB. For example, get the complete local days at the shortest station, keeping supplementary weather distinguishable from internal gap fills.

```sql
SELECT local_date, tmin_c, tmax_c, dew_c, rhmin_pct, rhmax_pct,
       solar_mj_m2, wind_ms, fill_mask, outside_mask, review_mask
FROM daily
WHERE station = 'USW00094794' AND hours_in_span = 24
ORDER BY local_date;
```
