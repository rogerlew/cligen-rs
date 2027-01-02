# SNOTEL relative humidity and dew point reconstruction

**Use R5 for interior humidity gaps and R6 when the target lacks a humidity record.** Also use R6 on missing humidity hours where S8 flags the air temperature for review. This is a development recommendation. Test it on unscored stations and later dates before integrating with observed forcing.

## Evidence

On `feat/ghcn` from `daf2ccc`, commit `db351c1` pinned the [protocol](protocol.md), masked panel and R0–R6 forecasts before scoring. The [screened snapshot](../20261229-snotel-screen/package.md) has 115 stations with accepted RH over the full archive. The narrower [S8 development panel](../20261229-snotel-s8/package.md) has 47 with RH inside their temperature spans, including nine in Alaska. Only Porter Canyon, Nevada, supplies direct DPTP. The panel runs through 2021 and preserves the original S8 temperature series.

We hid both humidity and dew point, their source tags and grades together in [3,790 gaps](artifacts/support.csv), totaling 202,931 hours. Neither local calibration nor neighboring station residuals could use those values. The primary metric averages station MAEs equally on positive, verified hourly RH. Errors are percentage points. The [score table](artifacts/humidity.csv) separates zeros, verified, and agency-estimated hours. Only 36 hidden hours were agency estimates. There were no corrected targets.

| Method | Positive verified, station mean | Positive verified, pooled | All verified, pooled |
| --- | ---: | ---: | ---: |
| R0, grid RH | 12.38 | 11.96 | 12.51 |
| R1, grid dew point with S8 air | 11.08 | 10.87 | 11.50 |
| R2, daily adjustment and blend | 10.16 | 9.95 | 10.50 |
| R3, station calibration | 8.79 | 8.46 | 9.07 |
| R4, nearby hours | 8.17 | 7.98 | 8.58 |
| R5, nearby hours and stations | 7.65 | 7.37 | 7.97 |
| R6, grid and stations without target humidity | 9.61 | 9.35 | 9.91 |
| R5 with flagged-air fallback | 7.65 | 7.37 | 7.97 |

R5 beat R0 at [all 47 sites](artifacts/wins.csv) and R4 at 41, with three ties. R6 beat R0 at 43. Ties use station means rounded to eight decimal places for stable parallel replay. On 200,862 positive verified targets, the guarded policy reduced errors over 25 points from 22,305 to 5,673 versus R0. Pooled error was [6.19 points for gaps up to a day and 7.62 for multiday outages](artifacts/duration.csv). See also [regional and gap-width results](artifacts/width.csv).

Direct [dew-point MAE](artifacts/dewpoint.csv) fell from 3.31 °C for R0 to 1.96 °C for guarded R5 on 3,660 hours. The test uses just one station. It cannot establish transfer to the other 533 sites. R6's measured performance is a simulation without target RH at sensor-equipped stations. None of the 487 stations lacking RH can verify the estimate directly. Only [651 positive verified targets](artifacts/inputs.csv) coincided with reconstructed S8 air. The experiment does not establish accuracy in a simultaneous station outage. PRISM and ERA5 may reuse station reports.

## Method

The [Rust implementation](../../../research/ghcn-rs/snotel/examples/humidity.rs) uses the existing GHCN liquid-water vapor-pressure equations at all temperatures. R0 derives RH from instantaneous Copernicus ERA5 air and dew point via Open-Meteo. R1 substitutes S8 air. R2 shifts ERA5 dew point by Oregon State University PRISM AN91d tdmean minus the matching ERA5 24-hour mean, bounded at ±8 °C. Intervals close at noon UTC. Skip the shift at incomplete grid boundaries and in Alaska. Blend that result at 65% with the dew point implied by S8 air and R0 at 35%, then convert to RH. Modeled RH stays in 0.5–100%.

R3 adds month-hour mean RH residuals clipped to ±40 points before averaging, shrunk toward the site mean with 16 pseudo-observations. The site mean shrinks toward zero with 168 pseudo-observations. R4 adds inverse-distance endpoint residuals clipped to ±45 points and tapered to zero after 12 hours. R5 first adds contemporary residuals from up to eight same-clock sites 1–300 km away, then bridges endpoints. Peer weights decrease with squared distance and elevation difference at 100 km and 800 m scales. Clip each donor departure from its own R3 to ±35 points. Multiply the weighted sum by 0.65 and divide by total weight plus 0.5. R6 adds the same peer correction directly to R2. It needs no local humidity observations.

## Quality and limitations

Zero RH was accepted by the source screen. [52,129 of 66,668 zero reports](artifacts/zeros.csv) were in runs of at least 24 hours. The longest lasted 5,719 hours. We preserved zero reports and excluded them from RH calibration, donors and anchors. They cannot be inverted to a finite dew point. We supply a flagged estimate for missing dew in those cases. On the 2,033 verified zero targets the guarded model averaged 67.47 points of error.

The first reconstruction produced eight R5 gap fills with dew points over 40 °C. All eight had flagged S8 air. We added the R6 fallback **after** seeing those development results. It affected 479 natural gaps and removed all eight extremes. On [473 flagged holdout hours](artifacts/flagged.csv) at five sites the fallback reduced MAE from 53.17 to 51.44 points. That remains poor. Treat flags as warnings. [Extreme values](artifacts/extremes.csv) still occur, including 185 derived dew points above 40 °C when reported RH is retained. VPD can exceed 18 kPa when the input air temperature is suspect. The archive preserves those inputs and their review status.

Among 61,280 paired direct reports, [746 dew points exceeded S8 air](artifacts/disagreements.csv). The median absolute difference between reported and implied RH was 1.03 points. Flag disagreements over one point or dew above air without rewriting either measurement. Vapor pressure uses the retained or inferred finite dew point. VPD is bounded below at zero. Neither pressure is guaranteed to match a reported zero or conflicting RH. The sole DPTP station has the same clipped RH and DPTP endpoints. The builder checks this assumption. Asymmetric DPTP records require separate support handling before expanding this panel.

## Archive

The ignored `raw/humidity.duckdb` includes [71,843,960 hours](artifacts/archive.csv). The `reconstructed` view covers 4,678,971 hours within 47 RH records. It holds 4,302,057 measured RH values, 45 derived from available DPTP and 376,869 statistical fills. All 61,325 observed DPTP values were retained. Prefer instantaneous RHUM over end-stamped RHUMV shifted back an hour. Store the 2,182 overlapping mean values and grades separately in `alternate_rhumv`. The `sensorless` view contains 67,164,989 modeled hours at the remaining 487 sites, bounded by the S8 temperature record. There is no extrapolation before or after a measured RH record.

Use `station_hours` for both views together and `station_days` for [complete local days](artifacts/days.csv). The `routes` and `flag_bits` tables describe the source and quality indicators. `review` is the separate S8 air warning. `qr` and `qd` use 3 for verified, 2 for corrected, 1 for estimated and 0 for missing source observations. For station 2170 the direct dew reading always takes precedence.

Run `bash research/ghcn-rs/snotel/humidity.sh` from the repository root with the signed S8 development database and caches. The [replay](../../../research/ghcn-rs/snotel/humidity.sh) checks source receipts, native counts, zero retention, the mask, prediction and fill hashes, paired metrics, station spans, sensor priority and [logical signatures](artifacts/database.csv). It verifies any existing database read-only.

## Review and verification

EXECUTED-COMPLETE. Independent reviewer `continuity_review` checked `daf2ccc..a2ea572` for mask leakage, clocks, donor selection, measurement preservation, support and scores. On review we retained the secondary RHUMV channel in the archive, documented the matching DPTP endpoints and qualified the transfer claims. The reviewer checked the changes through `3232926` including the post-score guard, station ties and diagnostic aggregates. No outstanding blockers.

On reviewed zero-RH hours without DPTP the archive retains RH source 1 or 2 and uses R6 for finite dew point. The zero marker is bit mask 64. The disagreement percentiles use uncapped implied RH. Conflict mask 32 also catches every above-air DPTP observation. In the R6 fallback group, 48 of 479 hours still exceeded 10 kPa VPD. The fallback does not correct the input temperature.

The 2.67 GiB DuckDB replay took 44.59 seconds with cached inputs. The four-worker Rust run took 0.84 seconds for masked predictions and 7.52 seconds for all reconstructed series. Peak sampled resident memory was 714 MiB for the Rust reconstruction and 2,552 MiB for DuckDB. The 4 GiB watchdog remained active. Formatting, Clippy with warnings denied and tests passed in both research crates and the workspace, including the humidity example. There were 424 passes and ten ignored tests.
