# Rebuild GHCN precipitation from the national hourly reports

EXECUTED-COMPLETE. On feat/ghcn from fdafbc5c. Keep the [previous archive](../20261230-ghcn-climate/package.md) read-only. Revisit precipitation only, using original reports and unmasked data. No holdout keys. Use the [storm audit](../20261230-ghcn-storm-audit/package.md) as a regression fixture. Check additional storms, dry dates, alignment and contradictory totals. Refit and rebuild the station profiles and I7 inputs. Do not change station eligibility, public grades or the generator.

Preflight the pinned weather and precipitation inputs on the original 1,077 station windows, 213,529,709 UTC starts, 186,446,404 original precipitation values, 8,898,006 local Gregorian dates including 6,178 leap dates and 8,895,961 complete dates. Preserve fixed offsets and all endpoints within 1996–2025. Compute daily summaries on complete days only, monthly peaks on complete months, calendar-year support from all days. Check before/after observations and explicit masks, including all screened reports, before accepting publication. Keep the corrected file separate.

## National corrections

The [Rust reader](../../../research/ghcn-rs/station-rain-rebuild/extract.rs) verified 24,952 source file digests and extracted precipitation candidates and aviation remarks from local NOAA GHCNh Parquet. All comparisons use the actual UTC observation time. A report at midnight can describe the preceding day, including across a year boundary. The original meteorological record, 1996–2025 station bounds, first-pass gauge values, 1,531 retrospective exclusions and eligibility metadata remain intact.

| Action | Hours |
|---|---:|
| Recover end-stamped observation | 3,747,150 |
| Recover missing hourly aviation amount | 9,783 |
| Replace smaller amount with supported full report | 289 |
| Reject zero at explicit gauge outage | 227,451 |
| Reject zero at corroborated instrument outage | 23,847 |
| Reject zero from truncated weather message | 94,667 |
| Preserve earlier rejection | 1,531 |

This recovers 3,756,933 missing hours at 461 stations and withdraws 345,965 zeros at 902 stations. With 189,855,841 accepted gauge hours the reconstructed series needs 23,673,868 estimates, down from 27,084,836. Of these, 13,645,907 have a daily constraint and 10,027,961 use hourly reconstruction alone. See the [actions](artifacts/actions.csv), [inventory](artifacts/coverage.csv) and [model breakdown](artifacts/summary.csv). Counts in the original observation baseline are intentionally unchanged. For the updated gauge record use `hourly.precip_mm` where `rain_gap=0`. The [schema](../../specifications/SPEC-STATION-CLIMATE.md#national-precipitation-rebuild-station-climate-v4) documents recovery, rejection and estimate flags.

### Source selection

The [screen](../../../research/ghcn-rs/station-rain-rebuild/prepare.rs) recovers a source 335 FM15 or SYMT report stamped at :00 for the preceding nominal hour if the original slot is empty, the local 49-hour window has at least four qualified end stamps and the raw P group agrees within 0.1 mm when available. It rejects duplicate conflicts and avoids substituting zeros during a precipitation identifier failure. No running reports are added. Positive additions on aligned dates are rolled back as a set if they would exceed the daily budget by more than 0.5 mm, with no allowance on dry dates. If the remaining deficit exceeds the larger of 1 mm and 10%, ambiguous end-stamped zeros without explicit trace support stay missing. Three consecutive dry reports can veto rain from unaligned dates. An isolated unaligned daily report cannot determine hourly timing.

Quality P denotes a validator replacement. Its raw aviation amount must be positive, agree with a positive edited value or a corroborating accumulation, remain within 10 mm and four times the edited value, and fit a positive aligned daily budget. For a smaller existing observation, a confirming accumulation is required. Large recovered values of at least 75 mm also require an accumulation and supporting daily amount. The controls here use the original aligned source list. The subsequent model recomputes alignment using the revised gauges.

The outage rules distinguish PNO from SLPNO and PWINO. We screen zeros on explicit amount loss and on sparse, truncated airport messages. For a missing precipitation identifier, we also require loss of sea-level pressure or missing wind during maintenance, at least three such reports within 12 hours either side and a failed accumulation in that interval. An adjacent rain-start message during maintenance can extend a PNO outage by one hour. Previously screened dates can lose unreliable zeros but cannot supply new measurements. The [storm audit](../20261230-ghcn-storm-audit/package.md) documents the supporting evidence and instrument limitations.

### Validation before fitting

The [first pass](artifacts/initial-check.csv) allowed an aviation amount to be supported by an accumulation from the same failing instrument, even when NOAA had replaced that amount with zero. On 1,184 otherwise complete dry dates the resulting wet amount exceeded 1 mm. The [worst disagreements](artifacts/initial-disagreement.csv) include 276.4 mm at USW00013729 on 5 January 2018 against a daily total of 1.0 mm. We rejected that pass. Requiring a positive validator amount and applying the budget veto removed these cases. No new positive report was added on an aligned dry day.

The [final consistency check](artifacts/check-days.csv) excludes the 12 audited storm dates. It covers complete station-days with recovered or revised reports on previously aligned sources. Of 5,417 days with 25 mm or more and end-stamp recovery, 5,313 agree within the larger of 1 mm and 10%. Of 409 such days involving quality P recovery, 281 agree. On 277,211 dry dates with end-stamp recovery, 1,703 retain some pre-existing rain. The [remaining discrepancies](artifacts/disagreement.csv) include substantial differences. The controls also inform screening, so these comparisons measure consistency and do not provide out-of-sample skill estimates.

### Reconstruction

We refit C5 and F4 on the corrected measurements, including the overlapping donor panels for 187 stations. The 15 other donors are outside the target roster and retain the original screen. Panel hours outside a station's bounded interval keep their original inputs. The calibration day boundary, partial-day handling and underlying model kernels are unchanged. Of 2,654 station/source pairs, 2,165 pass the alignment test. The same 1,035 stations qualify for daily controls. None of the other 42 qualifies for a [shifted control](artifacts/clock-support.csv).

The [allocator](../../../research/ghcn-rs/station-rain-rebuild/precip.rs) preserves accepted hourly depths first. It uses explicit routine 6-groups on three-hourly UTC boundaries, reading six-hour accumulations at 00, 06, 12 and 18 UTC and three-hour amounts at intervening boundaries. It requires the whole block to lie inside one eligible local day. A shorter nested block is fixed before the longer one. Totals incompatible with known observations or the remaining daily mass are skipped. Independent rounding to 0.1 mm permits an excess of at most 0.05 mm per printed amount, including the total. The 7,018 adjusted blocks increased by at most 0.3 mm to avoid negative rain. All other accepted depths were preserved. See the [block totals](artifacts/blocks.csv) and [daily routes](artifacts/routes.csv).

There were 878,522 accepted daily constraints, including 13,523 resolved entirely from observations and subdaily controls. On 105,282 conflicting days the model kept the unconstrained estimates. I7 used the revised rain for 19 unsupported stations with 2,860 eligible months and 2,762 wet months. Seventeen factors changed by more than 1e-12. The largest absolute difference was 0.0201. The published factors for the other 1,058 stations are unchanged.

## How the audited storms changed

[Eleven of the 13 original hours](artifacts/storm-hours.csv) now fall below 100 mm. Seven use recovered reports. The Molokai three-hour trace constrains an eighth. At Pensacola the two morning estimates fell from 117.4 and 124.5 mm to recovered values of 35.6 and 2.5. The evening interval starting at 02 UTC on April 30 now carries a recovered 144.3 mm instead of zero. The Hattiesburg hour fell from 116.6 to 1.1 mm when the outage was recognized. Original and revised rates are nominal hourly depths. These retrospective cases informed the screen.

We preserved complete hourly evidence over conflicting daily reports. Austin's revised hourly observations on November 15, 2001 sum to 173.3 mm against a 191.8 mm daily report. Mobile sums to 173.0 against 172.7 mm. Neither day had an open hour for further adjustment. The remaining ten audited station-days balance their daily controls. The corrected Austin hour is 64.8 mm, Charleston trace, Mobile 1.8 mm and Del Rio 16.8 mm.

[Eight estimates still exceed 100 mm](artifacts/estimated-extremes.csv). Lumberton and West Palm Beach remain at their original hours. Del Rio, Milwaukee and Molokai have different high hours on the same dates. Naples, Quantico and Northwest Florida Beaches International Airport now also exceed 100 mm on other dates. In particular, the small Molokai accumulation rules out the original peak but provides little guidance for the subsequent hours. The model assigns 120.4 mm to the next hour outside that block. These are uncertain timing estimates. Do not treat them as recovered measurements or infer improved peak skill from the reduced count.

The [timing review](artifacts/timing.csv) identifies 281 station-days at 171 stations. Of these, 279 days allocate at least 50 mm to gaps, exceed ten times the pre-control modeled amount for those gaps and are not fully determined by the applied subdaily windows. Six of the eight high estimates meet this criterion. The other two are listed because of their magnitude. This screen is a sensitivity diagnostic. It preserves the original totals for review and leaves the D5 allocation unchanged. We did not cap rainfall, delete storm days, or grade stations on the revised output.

## Reproduce and check

Use `bash research/ghcn-rs/station-rain-rebuild/replay.sh` from the repository root with the upstream [v3 work package inputs](../20261230-ghcn-climate/package.md#reproduction-and-review), its baseline controls, exclusions and clock cache, and the original GHCNh Parquet. Use macOS Bash, the pinned Rust dependencies, local DuckDB v2.0.1 and the v3 directory layout. Run in a clean package `raw/` directory to rebuild. If the final file already exists, replay only verifies its SHA-256 and runs the read-only audit. For the [v3 comparison](compare.sql), run `duckdb -readonly -list output/climate.duckdb < ../compare.sql` inside this package's `raw/` with the v3 database also present. The local DuckDB files, extracted Parquet, intermediates and cache stay out of Git.

The [driver](../../../research/ghcn-rs/station-rain-rebuild/replay.sh) uses eight Rayon workers with one Polars thread and batched DuckDB assembly. The last pass spent 28.6 s extracting source evidence, 12.1 s on source selection, 36.1 s on the Rust rain model, 109.5 s on assembly and 22.3 s on final aggregation. These are individual stage times with cached upstream data. The output `raw/output/climate.duckdb` is 5,574,766,592 bytes. Its SHA-256 is `c5b1065ccb91c1e8ff228066a35cc1f505cc5f8ab64c450bc936f37785456483`. The physical digest identifies this file. The database contains 39,965 provenance entries.

## Comparison and review

The [station comparison](artifacts/changes.csv) found zero mismatches in hourly keys, fixed local dates, original weather observations, reconstructed non-rain values and non-rain masks across 213,529,709 rows. All 1,077 station intervals match. Assembled precipitation changed by more than 1e-7 mm in 2,298,791 hours. Summed rainfall across the station records rose 0.122%. This is a network sum without area weighting. Wet days across the 8,895,961 complete station-days decreased from 2,750,356 to 2,747,857.

Across [12,924 monthly profiles](artifacts/profiles.csv) the median absolute change in MX.5P was 0.0006 mm/h. The [largest changes](artifacts/largest-changes.csv) include a drop from 59.04 to 46.27 mm/h in Charleston in September and an increase from 60.06 to 70.88 mm/h in Naples in September. The Naples event is on the timing review list. Original station grades and public releases remain unchanged.

Independent numerical review by `expanded_review` of `d17e4fae` found the original validator issue, a dry-date conflict at a station with unaligned reports, a 0.1 mm rounding conflict in the Molokai block, and outage flags on previously reviewed dates. The final source checks confirmed those fixes and preserved the earlier exclusions. The reviewer sampled donor counts at 52,994 hours across all sites, verified the final ingestion keys and masks and independently checked the 983,804 daily decisions, 427,773 subdaily windows, 3,431,204 I7 inputs, 290,834 complete months, 8,894,884 adjacent date pairs and all timing diagnostics. No unresolved numerical discrepancies. The physical timing uncertainty above remains.

Workspace formatting, strict Clippy, 256 workspace tests (ten ignored), 13 release-mode research tests, research Clippy, shell syntax and Rust formatting passed. A second read verified the published file against its checksum and regenerated the audit tables byte for byte.
