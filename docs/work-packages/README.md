# Work Packages

The execution record. One directory per unit of work:
`YYYYMMDD-<slug>/` containing `package.md` (scope, plan, gates, exit
criteria) and `artifacts/` (evidence produced during execution). The
convention is inherited from openWEPP, deliberately slimmed (ADR-0001):
one independent review pass when required or requested under the
[review and disposition policy](../../AGENTS.md#independent-agent-review-and-disposition),
no line-count governance.

Rules that are not slimmed:

- **Honest terminal states.** A package ends `EXECUTED-COMPLETE` or
  `EXECUTED-HOLD-<reason>` with the exact blocker and the first follow-on
  action named. No silent abandonment.
- **Evidence discipline.** Claims labeled Ran vs Static; commands that
  produced evidence are recorded; reference-binary evidence carries build
  provenance (ADR-0001 §4).
- **Completed work leaves the roadmap** and lives here.

Start from [templates/package.md](templates/package.md).

## Catalog

| Package | Status |
|---|---|
| [20261231-observed-solar](20261231-observed-solar/package.md) | EXECUTED-COMPLETE — Preserve observed four-digit solar radiation in daily and hourly profiles. |
| [20261231-quantized-parquet-qp4](20261231-quantized-parquet-qp4/package.md) | EXECUTED-COMPLETE — QP4 reproduced all 1,729 private files offline and verified daily SQL and a Rust simulation input adapter across three UTC offsets. |
| [20261231-quantized-parquet-qp3](20261231-quantized-parquet-qp3/package.md) | EXECUTED-COMPLETE — QP3 produced 1,729 v1 station files and a private catalog. Independent builds with ten and seven workers were byte-identical. |
| [20261231-quantized-parquet-qp2](20261231-quantized-parquet-qp2/package.md) | EXECUTED-COMPLETE — Standalone Rust decoder, checked projections and UTC ranges. Verified all 1,729 QP1 stations and five synthetic v1 files. |
| [20261231-quantized-parquet-qp1](20261231-quantized-parquet-qp1/package.md) | EXECUTED-COMPLETE — QP1 froze hourly precision and exact overrides across 325,427,975 hours. Includes positive and negative decoder fixtures. |
| [20261231-quantized-parquet](20261231-quantized-parquet/package.md) | EXECUTED-COMPLETE — QP0 compared three hourly encodings plus an exact control on all 1,729 stations. Fixed 24-byte arrays were smallest on every station. |
| [20261231-matched-native-timings](20261231-matched-native-timings/package.md) | EXECUTED-COMPLETE — Seven matched cligen-rs batches on 38,851 GHCN and SNOTEL station-days. Verified all daily outputs and added the medians to the local explorer. |
| [20261231-snotel-daily-benchmarks](20261231-snotel-daily-benchmarks/package.md) | EXECUTED-COMPLETE — Matched MICE and PHIGI on 21,324 SNOTEL temperature days and 11,410 wind days. MICE solar matched a zero reference. PHIGI solar failed visible agreement. |
| [20261231-station-explorer-benchmarks](20261231-station-explorer-benchmarks/package.md) | EXECUTED-COMPLETE — Matched GHCN comparisons, SNOTEL holdouts and batch times in the explorer. |
| [20261231-station-explorer-e2](20261231-station-explorer-e2/package.md) | EXECUTED-COMPLETE — Calendar, hourly traces, provenance and downloads across 37,837 station-years. |
| [20261231-station-explorer-q3](20261231-station-explorer-q3/package.md) | EXECUTED-COMPLETE — Independent review supports descriptive evidence for all 21 parameters. |
| [20261231-station-explorer-refresh](20261231-station-explorer-refresh/package.md) | EXECUTED-COMPLETE — Rebuilt the combined explorer for 1,077 GHCN and 652 SNOTEL stations. |
| [20261231-daily-codec-synthetic](20261231-daily-codec-synthetic/package.md) | EXECUTED-COMPLETE — 240 distributed Forest runs. Eight-bit rainfall weights retained modeled hourly responses. The 20.95× size reduction applies to dense synthetic rainfall only. |
| [20261231-daily-codec-design](20261231-daily-codec-design/package.md) | EXECUTED-COMPLETE — Daily climate codec study design, B5 coverage inventory, proposed Rust decoder and [DC0–DC8 plan](../exec-plans/20261231-daily-codec.md). |
| [20261230-cligen-build-b6](20261230-cligen-build-b6/package.md) | EXECUTED-COMPLETE — Fixture changes and interrupted builds matched fresh runs. A disposable national store retired 22 intermediates, reused both releases and restored GHCN intake exactly. |
| [20261230-cligen-build-b5](20261230-cligen-build-b5/package.md) | EXECUTED-COMPLETE — Both independent builds and the private pair matched all 1,729 hourly signatures. Repeat reused all 24 stages. Strict B0 distribution gate remains closed. |
| [20261230-cligen-build-b4](20261230-cligen-build-b4/package.md) | EXECUTED-COMPLETE — Offline SNOTEL v3 candidate matched all 652 hourly signatures and Porter actions. Six summaries matched the serial replay. Strict historical differences remain. |
| [20261230-cligen-build-b3](20261230-cligen-build-b3/package.md) | EXECUTED-COMPLETE — Offline GHCN v4 candidate matched all 1,077 station signatures and reused all 15 stages. Reconstructed lineage verified separately. |
| [20261230-cligen-build-b2](20261230-cligen-build-b2/package.md) | EXECUTED-COMPLETE — 215,316 portable payloads verified offline across both networks. Daily controls matched and relocation preserved observed masks. |
| [20261230-cligen-build-b1](20261230-cligen-build-b1/package.md) | EXECUTED-COMPLETE — Rust planner, stage receipts and atomic publication verified on two synthetic networks. Zero partitions executed on repeat. |
| [20261230-cligen-build-b0](20261230-cligen-build-b0/package.md) | EXECUTED-COMPLETE — Frozen GHCN and SNOTEL inputs, 54 relation signatures, station masks, I7 panel and measured disk budget. |
| [20261230-cligen-build-design](20261230-cligen-build-design/package.md) | EXECUTED-COMPLETE — [Build system design](../specifications/SPEC-CLIGEN-BUILD.md) and [B0–B6 plan](../exec-plans/20261230-cligen-build.md) for reproducible GHCN and SNOTEL databases. |
| [20261230-station-alpha-a8](20261230-station-alpha-a8/package.md) | EXECUTED-COMPLETE — [Realized storm profiles, peak rates and energy](20261230-station-alpha-a8/report.html) on 35,442 measured station-days and paired 30- and 100-year weather runs at 142 gauges. The station-alpha study closed at A8. |
| [20261230-station-alpha-a7](20261230-station-alpha-a7/package.md) | EXECUTED-COMPLETE — [Hourly transfer validation and interactive report](20261230-station-alpha-a7/report.html) on 30,927 national and 4,938 external Alabama station-days. |
| [20261230-station-alpha-a6](20261230-station-alpha-a6/package.md) | EXECUTED-COMPLETE — [Hourly and cumulative-gauge transfer development](20261230-station-alpha-a6/results.md) on 34,056 days. Froze the A7 protocol. |
| [20261230-station-alpha-a5](20261230-station-alpha-a5/package.md) | EXECUTED-COMPLETE — [Forward validation and interactive report](20261230-station-alpha-a5/report.html) comparing depth-conditioned peak rates with MX.5P on 30,504 days at 138 gauges. |
| [20261230-station-alpha-a4](20261230-station-alpha-a4/package.md) | EXECUTED-COMPLETE — Cross-fitted dispersion around the A3 median with simultaneous year exclusions at 118 gauges. |
| [20261230-station-alpha-a3](20261230-station-alpha-a3/package.md) | EXECUTED-COMPLETE — Compared four functional relationships for daily half-hour rainfall fractions and tested heavy-rain extrapolation. |
| [20261230-station-alpha-a2](20261230-station-alpha-a2/package.md) | EXECUTED-COMPLETE — Tested continuous depth curves, geographic pooling, dispersion and the probability of all rain falling in 30 minutes. |
| [20261230-station-alpha-a1](20261230-station-alpha-a1/package.md) | EXECUTED-COMPLETE — Compared local depth-conditioned half-hour fractions with MX.5P on 32,143 daily targets across 118 USCRN sites. |
| [20261230-station-alpha](20261230-station-alpha/package.md) | EXECUTED-COMPLETE — Proposed a direct half-hour fraction input and measured depth dependence in 31,818 USCRN storms. |
| [20261230-ghcn-rain-rebuild](20261230-ghcn-rain-rebuild/package.md) | EXECUTED-COMPLETE — Recovered 3,756,933 hourly reports, applied nested rain constraints and rebuilt all 1,077 station records. |
| [20261230-ghcn-storm-audit](20261230-ghcn-storm-audit/package.md) | EXECUTED-COMPLETE — Compared 13 peak estimates with NOAA reports. Eight have strong counterevidence and five remain unresolved. |
| [20261230-ghcn-climate](20261230-ghcn-climate/package.md) | EXECUTED-COMPLETE — Assembled unmasked rainfall and the full DuckDB climate archive for 1,077 GHCN stations with 12,924 monthly profiles. |
| [20261230-ghcn-multivariate](20261230-ghcn-multivariate/package.md) | EXECUTED-COMPLETE — Reconstructed temperature, RH, dew point, wind and solar for 1,077 GHCN stations over 213,529,709 hours. |
| [20261230-ghcn-rain-o7](20261230-ghcn-rain-o7/package.md) | EXECUTED-COMPLETE — Confirmed O7 on new IDs and reconstructed all 1,077 national precipitation test windows. |
| [20261230-ghcn-rain-obstime](20261230-ghcn-rain-obstime/package.md) | EXECUTED-COMPLETE — Tested NOAA observation times and proportional daily adjustments on 268 additional stations. |
| [20261230-ghcn-rain-combined](20261230-ghcn-rain-combined/package.md) | EXECUTED-COMPLETE — Tested daily controls and C5 in less complete windows, with a matched WEPPCLIFF panel. |
| [20261230-ghcn-rain-clock](20261230-ghcn-rain-clock/package.md) | EXECUTED-COMPLETE — Tested two local start-hour adjustments at 349 stations. Retain C5 for unconstrained partial days. |
| [20261230-ghcn-rain-local](20261230-ghcn-rain-local/package.md) | EXECUTED-COMPLETE — Local C3 calibration reduced mean station water imbalance by 13.9%. Check the nighttime deficit before deployment. |
| [20261230-ghcn-rain-partial](20261230-ghcn-rain-partial/package.md) | EXECUTED-COMPLETE — Adjacent reports reduced typical gap error. Withhold the analogue model because of depth loss and false wet gaps. |
| [20261230-ghcn-rain-confirm](20261230-ghcn-rain-confirm/package.md) | EXECUTED-COMPLETE — Confirmed whole-month and partial-day precipitation estimates at 698 new stations. |
| [20261230-ghcn-rain-fallback](20261230-ghcn-rain-fallback/package.md) | EXECUTED-COMPLETE — Evaluated seven precipitation fallbacks on disjoint dates. Retain F4 and F6 for confirmation. |
| [20261230-ghcn-rain-grading](20261230-ghcn-rain-grading/package.md) | EXECUTED-COMPLETE — Compared reconstructed precipitation with 30,436 masked monthly records. Retain distinct development grades for depth, wet days and peak rate. |
| [20261230-ghcn-eligibility](20261230-ghcn-eligibility/package.md) | EXECUTED-COMPLETE — 421 hourly and 656 additional daily-control candidates for precipitation evaluation. |
| [20261230-station-explorer-reader](20261230-station-explorer-reader/package.md) | EXECUTED-COMPLETE — Added Guide, Methods and About and verified the terminology and examples with a fresh reader. |
| [20261230-station-explorer-consistency](20261230-station-explorer-consistency/package.md) | EXECUTED-COMPLETE — Restored the US 2027 station summary and six-link directory. Verified 44,408 climate statistics. |
| [20261230-station-explorer-e1](20261230-station-explorer-e1/package.md) | EXECUTED-COMPLETE — E1 offline climate charts, wind sectors and monthly evidence for 854 GHCN and SNOTEL stations. |
| [20261230-station-explorer-q2](20261230-station-explorer-q2/package.md) | EXECUTED-COMPLETE — Q2 links 215,208 monthly cells to applicable reconstruction evidence from 24 independent cohort results. |
| [20261230-station-explorer-q1](20261230-station-explorer-q1/package.md) | EXECUTED-COMPLETE — Q1 parameter-specific observational and statistical support for 215,208 station-month quantities. |
| [20261230-station-explorer-e0](20261230-station-explorer-e0/package.md) | EXECUTED-COMPLETE — E0 offline linked map and searchable directory for 652 SNOTEL and 202 GHCN stations. |
| [20261230-station-explorer-q0](20261230-station-explorer-q0/package.md) | EXECUTED-COMPLETE — Q0 unified 854-station catalog, 10,248 monthly profiles, calendar checks and reproducible archive adapters. |
| [20261230-station-explorer-design](20261230-station-explorer-design/package.md) | EXECUTED-COMPLETE — Combined GHCN and SNOTEL explorer design, archive inventory and proposed Q0–Q3 and E0–E4 packages. |
| [20261230-snotel-porter](20261230-snotel-porter/package.md) | EXECUTED-COMPLETE — SNOTEL climate v3 reconciles all 997 Porter Canyon precipitation conflicts and retains both sources. |
| [20261230-snotel-i7](20261230-snotel-i7/package.md) | EXECUTED-COMPLETE — SNOTEL climate v2 with I7 peak factors for 139 Dsb stations and published Fullhart factors at the other 513. |
| [20261230-snotel-climate](20261230-snotel-climate/package.md) | EXECUTED-COMPLETE — Standalone DuckDB for 652 screened SNOTEL stations, 111,898,266 hourly rows and 7,824 monthly profiles. |
| [20261229-snotel-solar-v2](20261229-snotel-solar-v2/package.md) | EXECUTED-COMPLETE — Current S8 solar archive. Interval-start L3 and L5 reconstruction for 534 stations and 72,046,839 hours. |
| [20261229-snotel-solar-validation](20261229-snotel-solar-validation/package.md) | EXECUTED-COMPLETE — L3 and L5 beat ERA5 in five independent tests on both clocks. The interval-start interpretation won for both radiation channels. |
| [20261229-snotel-solar](20261229-snotel-solar/package.md) | EXECUTED-COMPLETE — L3 for interior solar gaps, L5 without radiation history. 534 sites and 72,046,842 hours. The clock remains provisional. |
| [20261229-snotel-wind-policy](20261229-snotel-wind-policy/package.md) | EXECUTED-COMPLETE — Route joint wind gaps with two anchors and exactly zero or six prior vectors to N7. All 70,017,322 existing hours retain their original estimates and grades. |
| [20261229-snotel-wind-hybrid](20261229-snotel-wind-hybrid/package.md) | EXECUTED-COMPLETE — N7 improved both metrics at zero and six simulated prior hours on a separate group of 25 stations. Keep the existing archive. |
| [20261229-snotel-wind-validation](20261229-snotel-wind-validation/package.md) | EXECUTED-COMPLETE — N2 and N4 beat ERA5 on speed and vector error in four independent tests. Strong winds remain underestimated. |
| [20261229-snotel-wind](20261229-snotel-wind/package.md) | EXECUTED-COMPLETE — N2 for interior wind gaps and N4 for modeled wind. Replayed the 534-site archive with separate wind quality flags. |
| [20261229-snotel-humidity-validation](20261229-snotel-humidity-validation/package.md) | EXECUTED-COMPLETE — R5 and R6 passed all four RH tests with measured and reconstructed air. Sensorless transfer remains simulated. |
| [20261229-snotel-humidity](20261229-snotel-humidity/package.md) | EXECUTED-COMPLETE — Joint RH and dew point development on 47 observed sites with separately labeled estimates for 487 sites without RH. |
| [20261229-snotel-s8-validation](20261229-snotel-s8-validation/package.md) | EXECUTED-COMPLETE — S8 passed five temperature comparisons against S4 on 1,783,794 new targets, including transfer to 41 additional sites. |
| [20261229-snotel-s8](20261229-snotel-s8/package.md) | EXECUTED-COMPLETE — Guarded estimated temperature extrema improved both development tests against S7. Followed by the v2 validation above. |
| [20261229-snotel-temperature-validation](20261229-snotel-temperature-validation/package.md) | EXECUTED-COMPLETE — S7 passed the hourly tolerance but missed the daily extrema criterion in both later-year folds. Hold promotion. |
| [20261229-snotel-temperature](20261229-snotel-temperature/package.md) | EXECUTED-COMPLETE — S0–S7 development holdouts and hourly reconstruction at 534 sites. Separate daily controls and complete outage estimates. |
| [20261229-snotel-validation](20261229-snotel-validation/package.md) | EXECUTED-COMPLETE — P8 with P7 fallback reduced daily MAE in all three reserved folds. Direct hourly evidence remains limited to one station. |
| [20261229-snotel-prism](20261229-snotel-prism/package.md) | EXECUTED-COMPLETE — P8–P10 daily PRISM reconstruction, 508 continental sites and 26 Alaska fallback checks. |
| [20261229-snotel-p7](20261229-snotel-p7/package.md) | EXECUTED-COMPLETE — Isolated the wet-day taper on the 534-station development panel. |
| [20261229-snotel-p6](20261229-snotel-p6/package.md) | EXECUTED-COMPLETE — Paired P6 comparison with P2 and P5 across 534 development sites. |
| [20261229-snotel-p345](20261229-snotel-p345/package.md) | EXECUTED-COMPLETE — P3–P5 paired with P2, full ERA5 development coverage. |
| [20261229-snotel-baselines](20261229-snotel-baselines/package.md) | EXECUTED-COMPLETE — P0–P2 precipitation development results across 534 stations. |
| [20261229-snotel-precip](20261229-snotel-precip/package.md) | EXECUTED-COMPLETE — 652 stations, 173,167 precipitation holdouts and separate development and reserved keys. |
| [20261229-snotel-screen](20261229-snotel-screen/package.md) | EXECUTED-COMPLETE — 934 stations, channel eligibility and gap characterization, 643 hourly-era candidates. |
| [20261229-snotel](20261229-snotel/package.md) | EXECUTED-HOLD-SOURCE — Weather snapshot retained with seven unresolved NRCS requests. Retry individually if upstream availability changes. |
| [20261229-station-national](20261229-station-national/package.md) | EXECUTED-COMPLETE — Native DuckDB v2 with 39,857,321 hours, 202 stations, humidity extrema and element support. |
| [20261229-station-reconstruction](20261229-station-reconstruction/package.md) | EXECUTED-COMPLETE — Native DuckDB with 11,512,696 reconstructed hours, observed inputs, monthly climate statistics and masks for 50 stations. |
| [20261229-station-archive](20261229-station-archive/package.md) | EXECUTED-COMPLETE — Built the observed 50-station DuckDB archive with daily RH extrema, 600 monthly summaries and explicit support masks. |
| [20261229-station-pilot](20261229-station-pilot/package.md) | ROSTER COMPLETE — Selected 50 development stations across 28 states. Wind direction requires review at 36. File construction remains open. |
| [20261229-station-records](20261229-station-records/package.md) | EXECUTED-COMPLETE — Documented actual dates and year counts for 202 temperature and rain targets. The target window permits shorter records. |
| [20261229-rate-validation](20261229-rate-validation/results.md) | EXECUTED-COMPLETE — Independent 2018 peak MAE improved 9.77%. Distribution gain remains uncertain. Hold promotion. |
| [20261229-burst-rate](20261229-burst-rate/results.md) | EXECUTED-COMPLETE — Direct event rate model R2 reduced severe underestimates from 41 to 22 on 2,761 heavy pairs. Independent validation remains open. |
| [20261229-burst-intensity](20261229-burst-intensity/results.md) | EXECUTED-COMPLETE — Checked 2,761 storms at 12 clock offsets. In 29 of 40 severe burst misses at least one I3 burst reached the observed peak. |
| [20261229-storm-continuity](20261229-storm-continuity/results.md) | EXECUTED-COMPLETE — Tested six hourly classifiers on 2,761 heavy wet pairs. Combined fields improved peak CRPS by 4.31%. Keep I3. |
| [20261229-heavy-storm-diagnostics](20261229-heavy-storm-diagnostics/results.md) | EXECUTED-COMPLETE — Of 63 U.S. peak underestimates exceeding 20 mm/h, 62 required an hour-boundary crossing. No model changes. |
| [20261229-hourly-peaks-i7](20261229-hourly-peaks-i7/results.md) | EXECUTED-COMPLETE — Short-record station reconstruction reduced peak MAE but failed the primary bias rule. Retained Fullhart and advanced TimePk to longer-record testing. |
| [20261229-hourly-peaks-i6](20261229-hourly-peaks-i6/results.md) | EXECUTED-COMPLETE — Independent event transfer passed all five comparisons. I3 reduced peak CRPS by 80.28% in held states. Timing and German interval coverage remain limitations. |
| [20261229-hourly-peaks-i5](20261229-hourly-peaks-i5/results.md) | EXECUTED-COMPLETE — Joint ERA5 weighting worsened peak CRPS by 1.73% on development storms. No atmospheric or terrain model cleared the threshold. Retained I3. |
| [20261229-hourly-peaks-i4r](20261229-hourly-peaks-i4r/results.md) | EXECUTED-COMPLETE — Retrospective local weather improved peak CRPS by 1.81% on development storms without improving peak timing. Retained I3. |
| [20261229-hourly-peaks-i4](20261229-hourly-peaks-i4/results.md) | EXECUTED-COMPLETE — Prestorm weather improved development CRPS by about 1%. Retained the I3 rainfall control. |
| [20261229-hourly-peaks-i3](20261229-hourly-peaks-i3/results.md) | EXECUTED-COMPLETE — Rainfall-only reconstruction reduced equal-site peak CRPS by 78.09% over uniform forcing on development folds. Timing remains uncertain. |
| [20261229-hourly-peaks-i2](20261229-hourly-peaks-i2/results.md) | EXECUTED-COMPLETE — 88,269 paired rainfall events at 142 USCRN and 24 DWD gauges. Verified hourly volume and reserved temporal, spatial and external tests. |
| [20261229-hourly-peaks-i1](20261229-hourly-peaks-i1/results.md) | EXECUTED-COMPLETE — 6,600 synthetic shifts and four controls. Exact hourly records bound peak rates but leave timing and concentration ambiguous. |
| [20261229-event-reconstruction](20261229-event-reconstruction/package.md) | EXECUTED-COMPLETE — Proposed one hourly rainfall reconstruction component for WEPP-Forest event replay and CLIGEN station statistics. [Validation plan](20261229-event-reconstruction/artifacts/experiments.md). |
| [20261229-hourly-peaks](20261229-hourly-peaks/results.md) | EXECUTED-COMPLETE — Assigned Fullhart factors to 5,326 US station IDs. Held-out class and tile results depend on weighting. Retain I0 outside generation. |
| [20261228-wind-comparison](20261228-wind-comparison/results.md) | EXECUTED-PARTIAL — Blind daily MICE scores for 51 stations. W5G led on matched speed and bearing. No valid full-panel comparison. |
| [20261228-wind-hybrid](20261228-wind-hybrid/results.md) | EXECUTED-COMPLETE — Two station outage schedules. W4 improved short gaps. W5G reduced speed MAE 7.8% against W4 with substantial remaining calm underdetection. |
| [20261228-wind](20261228-wind/results.md) | EXECUTED-HOLD-SPATIAL — W2 led W0–W3 over outages, sites and drainage regions at 169 stations. Regional vector RMSE improved 0.967%, below 1%. |
| [20261228-wind-architecture](20261228-wind-architecture/package.md) | EXECUTED-COMPLETE — Literature review and input inventory for hourly wind and hillslope forcing. Proposed tests cover gaps, entire stations and basins. |
| [20261228-solar-forcing](20261228-solar-forcing/results.md) | EXECUTED-COMPLETE — Whole-station solar holdouts at 124 sites. F4 transferred earlier calibration to 18 separate confirmation stations and produced 34 unmeasured-site examples. |
| [20261228-solar-comparison](20261228-solar-comparison/results.md) | EXECUTED-HOLD-FULL-COVERAGE — MICE scored on seven sites and 239 days. Full-panel visible agreement failed. PHIGI preflight failed. |
| [20261228-solar-validation](20261228-solar-validation/results.md) | EXECUTED-COMPLETE — Independent validation on 71 new USCRN stations. S2 reduced station mean daylight MAE 8.2% against ERA5. |
| [20261228-solar](20261228-solar/results.md) | EXECUTED-COMPLETE — Six solar estimates tested on 29 USCRN development stations. Same-hour corrections with nearby observations led daylight MAE. |
| [20261228-thermo-comparison](20261228-thermo-comparison/results.md) | EXECUTED-COMPLETE — Blind MICE and PHIGI comparisons on daily temperature extremes and mean dew point, 615 matched days at 18 development sites. |
| [20261228-air-taper](20261228-air-taper/results.md) | EXECUTED-COMPLETE — The guarded taper preserved daily extrema. Its switch gain was uncertain and adjoining error rose slightly. Neither taper met the adoption criteria. |
| [20261228-prism-outages](20261228-prism-outages/results.md) | EXECUTED-COMPLETE — Partial PRISM improved overall hourly and daily estimates. Switching air models increased hourly change error by 0.256 °C. The RH switch result remains unresolved. |
| [20261228-h13](20261228-h13/results.md) | EXECUTED-COMPLETE — Blending near observed moisture beat H12 on outage RH at all 18 first-time sites and improved transition accuracy. Hourly RH versus H11 remains unresolved. |
| [20261228-h12](20261228-h12/results.md) | EXECUTED-COMPLETE — Using H9 on short bracketed gaps beat H10 at 47 of 48 fresh sites without PRISM. H11 retained lower hourly RH error. H12 improved daily means and dew point. |
| [20261228-h11](20261228-h11/results.md) | EXECUTED-COMPLETE — H11 matched H10 at normal coverage. During a continental PRISM outage H11 lowered hourly RH MAE at 38 of 48 new sites, with a 95% interval crossing zero. |
| [20261228-humidity-validation](20261228-humidity-validation/results.md) | EXECUTED-COMPLETE — H10 improved RH with normal coverage. H9 also beat H6 when PRISM was removed from 48 continental sites. Evidence for H6 in Alaska and Hawaii is provisional. |
| [20261228-humidity](20261228-humidity/results.md) | EXECUTED-COMPLETE — Joint RH and dew point, 47 development stations. H8 led the planned comparison. H9 preserved temperature accuracy and remains exploratory. |
| [20261228-temperature-validation](20261228-temperature-validation/results.md) | EXECUTED-COMPLETE — 64 new stations. T13 passed in Alaska and Hawaii. T14 missed the hourly MAE criterion. Possible station reuse in the grids is a documented limitation. |
| [20261228-ghcnh-imputation](20261228-ghcnh-imputation/package.md) | IN PROGRESS — Rust scorer and national development controls verified. Annual gauges, regional storms and temperature hybrids evaluated. Rainfall and daily delivery remain open. |
| [20261226-ghcn](20261226-ghcn/package.md) | EXECUTED-COMPLETE — U.S. hourly acquisition, pilot, 2024 terrain, national screening and provisional masked fixture. |
| [20261225-observed-hourly-delivery](20261225-observed-hourly-delivery/package.md) | EXECUTED-COMPLETE — H4. Standalone handoff. |
| [20261225-observed-hourly-temperature](20261225-observed-hourly-temperature/package.md) | EXECUTED-COMPLETE — H3. Bounded temperature. |
| [20261225-observed-hourly-input](20261225-observed-hourly-input/package.md) | EXECUTED-COMPLETE — H2. Pair validation. |
| [20261225-observed-hourly-contract](20261225-observed-hourly-contract/package.md) | EXECUTED-COMPLETE — H1. Contract and fixtures. |
| [20261225-us-2027-notebook-layout](20261225-us-2027-notebook-layout/package.md) | EXECUTED-COMPLETE — Add About and a standalone Guide, explain limitations in context and align notebook margins. |
| [20261225-a4e-stochastic-qualification](20261225-a4e-stochastic-qualification/package.md) | EXECUTED-COMPLETE — Disclose climate quality for six Tahoe test forcings and measure Blackwood snow sensitivity. A4d HOLD remains. |
| [20261225-us-2027-handoff](20261225-us-2027-handoff/package.md) | EXECUTED-COMPLETE — Document provisional 2027.b6.7 limits and verify Tahoe climate pairs with WEPP-Forest Harder–Pomeroy. |
| [20261225-us-2027-promotion-review](20261225-us-2027-promotion-review/package.md) | EXECUTED-COMPLETE — Review 2027.b6.7 for provisional opt-in use and identify outstanding publication conditions. |
| [20261225-us-2027-full-whiskers](20261225-us-2027-full-whiskers/package.md) | EXECUTED-COMPLETE — Extend agreement whiskers to the full observed reference range. |
| [20261225-us-2027-agreement-ticks](20261225-us-2027-agreement-ticks/package.md) | EXECUTED-COMPLETE — Draw grade-colored stems above the series and mark the B and D thresholds. |
| [20261225-us-2027-agreement-whiskers](20261225-us-2027-agreement-whiskers/package.md) | EXECUTED-COMPLETE — Show stronger agreement higher on each whisker with grade-colored caps. |
| [20261225-us-2027-station-cache](20261225-us-2027-station-cache/package.md) | EXECUTED-COMPLETE — Refresh explorer resources when a new build changes their content. |
| [20261225-us-2027-disagreement-whiskers](20261225-us-2027-disagreement-whiskers/package.md) | EXECUTED-COMPLETE — Show optional disagreement whiskers and simplify station cell notes. |
| [20261225-us-2027-map-station-return](20261225-us-2027-map-station-return/package.md) | EXECUTED-COMPLETE — Center the returning station and show names at maximum explorer zoom. |
| [20261225-us-2027-wet-days-endpoints](20261225-us-2027-wet-days-endpoints/package.md) | EXECUTED-COMPLETE — Label only 0 and 31 on the wet-day axis. |
| [20261225-us-2027-wet-days-axis](20261225-us-2027-wet-days-axis/package.md) | EXECUTED-COMPLETE — Fix the wet-day axis at 0–31 days across stations. |
| [20261225-us-2027-wet-days-line](20261225-us-2027-wet-days-line/package.md) | EXECUTED-COMPLETE — Keep precipitation visible over the wet-day line in station normals. |
| [20261225-us-2027-release-table](20261225-us-2027-release-table/package.md) | EXECUTED-COMPLETE — Show the model and principal change for each station release. |
| [20261225-research-integration](20261225-research-integration/package.md) | EXECUTED-COMPLETE — Verify the combined station, stochastic, policy and GHCN changes. |
| [20261225-us-2027-dew-point](20261225-us-2027-dew-point/package.md) | EXECUTED-COMPLETE — Compare dew point with 41 NOAA sites and apply 75% PRISM and 25% gridMET in 2027.b6.7. |
| [20261225-us-2027-single-source](20261225-us-2027-single-source/package.md) | EXECUTED-COMPLETE — Use full native series, blend dew points and distinguish single-source estimates in 2027.b6.6. |
| [20261225-us-2027-elevations](20261225-us-2027-elevations/package.md) | EXECUTED-COMPLETE — Recalculate normals and agreement for 79 reviewed stations in 2027.b6.5. |
| [20261225-us-2027-stationgrid-omissions](20261225-us-2027-stationgrid-omissions/package.md) | EXECUTED-COMPLETE — Hide the 2015 precipitation comparisons for the 643 months newly estimated in 2027.b6.4. |
| [20261225-us-2027-positive-events](20261225-us-2027-positive-events/package.md) | EXECUTED-COMPLETE — Use positive precipitation events in 643 previously retained months across 208 stations. |
| [20261224-us-2027-investigations](20261224-us-2027-investigations/package.md) | EXECUTED-COMPLETE — Index the eight investigations and link them from each study. |
| [20261224-us-2027-map-pan](20261224-us-2027-map-pan/package.md) | EXECUTED-COMPLETE — Pan the station map at its starting zoom and retain keyboard focus indication. |
| [20261224-us-2027-precip-map](20261224-us-2027-precip-map/package.md) | EXECUTED-COMPLETE — Add annual precipitation beside station agreement using the FSWEPP2 PRISM palette. |
| [20261224-us-2027-period-fix](20261224-us-2027-period-fix/package.md) | EXECUTED-COMPLETE — Restore the seasonal explorer and exclude the period difference from 1996–2025 grades. |
| [20261224-us-2027-seasonal](20261224-us-2027-seasonal/package.md) | EXECUTED-COMPLETE — Paired seasonal tabs, historical markers, interactive station series and two-decimal tables. |
| [20261224-us-2027-station-charts](20261224-us-2027-station-charts/package.md) | EXECUTED-COMPLETE — Private B3.8 monthly source charts and copyable agreement references. |
| [20261224-us-2027-b310](20261224-us-2027-b310/package.md) | EXECUTED-COMPLETE — B3.8 updated to 1996–2025. Four pinned releases and a regional comparison at 2,397 common stations. |
| [20261224-us-2027-b38-summary](20261224-us-2027-b38-summary/package.md) | EXECUTED-COMPLETE — Monthly station charts and tables for four normals and all twelve B3.8 parameters in the staged explorer. |
| [20261224-us-2027-b38-promotion](20261224-us-2027-b38-promotion/package.md) | EXECUTED-COMPLETE — B3.8 opens by default in the explorer. Three snapshots, 2,765 dispositions, 2,673 exports and nine-region comparisons on 2,416 sites. |
| [20261224-us-2027-b39](20261224-us-2027-b39/package.md) | EXECUTED-COMPLETE — PRISM historical and daily lists flag all 111 withheld candidates. Riesel could support a local comparison. National qualification remains open. |
| [20261224-us-2027-b38](20261224-us-2027-b38/package.md) | EXECUTED-COMPLETE — Joint correction of wet frequency and persistence passed both development thresholds. Advance to independent testing. Annual precipitation bias remains. |
| [20261224-us-2027-b37](20261224-us-2027-b37/package.md) | EXECUTED-COMPLETE — PRISM frequency with fixed B3.5 persistence worsened rain after dry days at both thresholds. Retain B3.5. |
| [20261224-us-2027-b36](20261224-us-2027-b36/package.md) | EXECUTED-COMPLETE — B3.5 promoted for development. Separate monthly depth improved total error but missed the wet-day mean safeguard at ≥1 mm. |
| [20261224-us-2027-notebook](20261224-us-2027-notebook/package.md) | EXECUTED-COMPLETE — Integrated the observations guide, source weights and five Daymet bands with the four investigations. |
| [20261224-us-2027-b35](20261224-us-2027-b35/package.md) | EXECUTED-COMPLETE — Excluding gridMET only from P(W/W) improved persistence but missed the 2% gain at ≥1 mm. Retain B3.1. |
| [20261224-us-2027-b34](20261224-us-2027-b34/package.md) | EXECUTED-COMPLETE — Source comparison found a threshold-dependent Daymet effect on wet-day persistence. Retain B3.1. |
| [20261224-us-2027-b33](20261224-us-2027-b33/package.md) | EXECUTED-COMPLETE — Monthly precipitation constraint rejected on wet-day errors. B3.1 stays provisional. |
| [20261224-us-2027-b5a-b6](20261224-us-2027-b5a-b6/package.md) | EXECUTED-HOLD-DEPLOYMENT — Open science notebook, tested Daymet exclusion and verified opt-in snapshots. Main deployment pending. |
| [20261224-us-2027-b5](20261224-us-2027-b5/package.md) | EXECUTED-COMPLETE — Mixed geographic transfer, paired 30- and 100-year simulations and B6 readiness limits. |
| [20261224-us-2027-b4](20261224-us-2027-b4/package.md) | EXECUTED-COMPLETE — Private DuckDB, fixed agreement grades and static station explorer. B5 transfer design next. |
| [20261224-us-2027-b3a-b3b](20261224-us-2027-b3a-b3b/package.md) | EXECUTED-COMPLETE — US station first pass, block tests and provisional grades. Independent calibration remains on hold. |
| [20261224-us-2027-b1-b2](20261224-us-2027-b1-b2/package.md) | EXECUTED-HOLD-INDEPENDENCE — B1 inventory and B2 harmonization complete. B3 development only. |
| [20261225-agent-review-policy](20261225-agent-review-policy/package.md) | EXECUTED-COMPLETE — Specify when independent review is required and how to resolve findings. |
| [20261225-us-2015-elevations](20261225-us-2015-elevations/package.md) | EXECUTED-COMPLETE — Verify 79 US 2015 stations and publish the corrected 2026.07.1 collection. |
| [20261224-a4d-stochastic-evaluation](20261224-a4d-stochastic-evaluation/package.md) | EXECUTED-HOLD-PROMOTION — A4d-STOCH three-station evaluation, immutable candidate and station gate |
| [20261224-a4c-stochastic-joint](20261224-a4c-stochastic-joint/package.md) | EXECUTED-COMPLETE — A4c-STOCH New Meadows joint weather development experiment |
| [20261224-a4b-stochastic-calibration](20261224-a4b-stochastic-calibration/package.md) | EXECUTED-COMPLETE — A4b-STOCH, six X1 development companions and three preserved S0 holds |
| [20261224-a4a-stochastic-parquet](20261224-a4a-stochastic-parquet/package.md) | EXECUTED-COMPLETE — A4a-STOCH continuous climate v2, generated humidity baseline |
| [20261224-quality-spatial](20261224-quality-spatial/package.md) | EXECUTED-COMPLETE |
| [20261224-k10-release](20261224-k10-release/package.md) | SCAFFOLDED |
| [20260709-repo-scaffold](20260709-repo-scaffold/package.md) | EXECUTED-COMPLETE |
| [20260709-golden-fixture-harness](20260709-golden-fixture-harness/package.md) | EXECUTED-COMPLETE |
| [20260709-decomposition-ratification](20260709-decomposition-ratification/package.md) | EXECUTED-COMPLETE |
| [20260709-rng-deviates-port](20260709-rng-deviates-port/package.md) | EXECUTED-COMPLETE |
| [20260709-par-monthlies-port](20260709-par-monthlies-port/package.md) | SCAFFOLDED |
| [20260710-q1-quality-report](20260710-q1-quality-report/package.md) | EXECUTED-COMPLETE |
| [20260710-q2-station-db](20260710-q2-station-db/package.md) | EXECUTED-COMPLETE |
| [20261224-ghcn-headers](20261224-ghcn-headers/package.md) | EXECUTED-COMPLETE — Correct 43 GHCN names and verify the published 2026.12 data by anonymous sync. |
| [20260710-q3-qc-filter-dissection](20260710-q3-qc-filter-dissection/package.md) | EXECUTED-COMPLETE |
| [20260710-q4-fast-batch-adjudication](20260710-q4-fast-batch-adjudication/package.md) | EXECUTED-COMPLETE |
| [20260710-changelog-history-doc](20260710-changelog-history-doc/package.md) | EXECUTED-COMPLETE |
| [20260712-faithful-generation-spec](20260712-faithful-generation-spec/package.md) | EXECUTED-COMPLETE |
| [20260712-sota-climate-generator-review](20260712-sota-climate-generator-review/package.md) | EXECUTED-COMPLETE |
| [20260712-a4a-modern-station-schema](20260712-a4a-modern-station-schema/package.md) | EXECUTED-COMPLETE |
| [20260712-a1-typed-output-provenance](20260712-a1-typed-output-provenance/package.md) | EXECUTED-COMPLETE |
| [20260712-a5a-quality-v3-observed-corpus](20260712-a5a-quality-v3-observed-corpus/package.md) | EXECUTED-COMPLETE |
| [20260713-a5b-coefficient-source-assessment](20260713-a5b-coefficient-source-assessment/package.md) | EXECUTED-COMPLETE |
| [20260713-a5b-interannual-candidate-spike](20260713-a5b-interannual-candidate-spike/package.md) | EXECUTED-COMPLETE |
| [20260714-interannual-candidate-exp-001-report](20260714-interannual-candidate-exp-001-report/package.md) | EXECUTED-COMPLETE |
| [20260714-a5c-interannual-profile-adjudication](20260714-a5c-interannual-profile-adjudication/package.md) | EXECUTED-COMPLETE |
| [20260714-a5d0-successor-feasibility-calibration](20260714-a5d0-successor-feasibility-calibration/package.md) | EXECUTED-HOLD-CONTRACT-INCOMPLETE |
| [20260714-a5d1-selector-feasibility](20260714-a5d1-selector-feasibility/package.md) | EXECUTED-HOLD-PATH-INFEASIBILITY |
| [20260714-a5d1b-finite-path-realization](20260714-a5d1b-finite-path-realization/package.md) | EXECUTED-HOLD-COUNT-SEARCH-BOUNDED |
| [20260714-a5e0-direct-annual-state-pilot](20260714-a5e0-direct-annual-state-pilot/package.md) | EXECUTED-HOLD-PROSPECTIVE-BOUNDARY |
| [20260714-a5f0-annual-state-failure-attribution](20260714-a5f0-annual-state-failure-attribution/package.md) | EXECUTED-COMPLETE |
| [20260714-a5f1-retired-a5e0-runtime-cleanup](20260714-a5f1-retired-a5e0-runtime-cleanup/package.md) | EXECUTED-COMPLETE |
| [20260714-a7a-daily-precipitation-structure-baseline](20260714-a7a-daily-precipitation-structure-baseline/package.md) | EXECUTED-COMPLETE |
| [20260714-a7b-analytic-precipitation-feasibility](20260714-a7b-analytic-precipitation-feasibility/package.md) | EXECUTED-COMPLETE |
| [20260715-a8a-dry-regime-applicability](20260715-a8a-dry-regime-applicability/package.md) | EXECUTED-COMPLETE |
| [20260715-a8b-secondary-year-fallback](20260715-a8b-secondary-year-fallback/package.md) | EXECUTED-COMPLETE |
| [20260715-a8c-routed-daily-pilot](20260715-a8c-routed-daily-pilot/package.md) | EXECUTED-COMPLETE |
| [20260715-a8c1-routed-daily-retirement](20260715-a8c1-routed-daily-retirement/package.md) | EXECUTED-COMPLETE |
| [20260715-a9a-successor-family-foundation](20260715-a9a-successor-family-foundation/package.md) | EXECUTED-COMPLETE |
| [20260715-a9b-calibration-harness](20260715-a9b-calibration-harness/package.md) | EXECUTED-COMPLETE |
| [20260715-a9c-observed-development](20260715-a9c-observed-development/package.md) | EXECUTED-HOLD-GATE-CALIBRATION |
| [20260715-a9c2-grouped-hot-arid-reentry](20260715-a9c2-grouped-hot-arid-reentry/package.md) | EXECUTED-HOLD-HOT-ARID-ROSTER |
| [20260715-a9c3-two-site-grouped-observed-comparison](20260715-a9c3-two-site-grouped-observed-comparison/package.md) | EXECUTED-HOLD-NO-SELECTABLE-CANDIDATE |
| [20260715-a9c4-context-support-completeness](20260715-a9c4-context-support-completeness/package.md) | EXECUTED-HOLD-COMPLETENESS-SURFACE |
| [20260715-a9d-successor-development-confirmation](20260715-a9d-successor-development-confirmation/package.md) | EXECUTED-HOLD-NO-SELECTABLE-CANDIDATE |
| [20260716-a10m0-dispatch-predecessor-freeze](20260716-a10m0-dispatch-predecessor-freeze/package.md) | EXECUTED-COMPLETE |
| [20260716-a10m2-lemhi-gpu-integration](20260716-a10m2-lemhi-gpu-integration/package.md) | EXECUTED-HOLD-CUDA-ENVIRONMENT |
| [20260716-a10m2d1-lemhi-cuda-drift-diagnostic](20260716-a10m2d1-lemhi-cuda-drift-diagnostic/package.md) | EXECUTED-COMPLETE |
| [20260716-a10m2d2-rmm-lemhi-scp-characterization](20260716-a10m2d2-rmm-lemhi-scp-characterization/package.md) | EXECUTED-COMPLETE |
| [20260717-a10m1-corpus-role-freeze](20260717-a10m1-corpus-role-freeze/package.md) | EXECUTED-COMPLETE |
| [20260717-a10m2-completion](20260717-a10m2-completion/package.md) | EXECUTED-COMPLETE |
| [20260717-a10-lemhi-toolkit-foundation](20260717-a10-lemhi-toolkit-foundation/package.md) | EXECUTED-COMPLETE |
| [20260717-a10-lemhi-python311-smoke](20260717-a10-lemhi-python311-smoke/package.md) | EXECUTED-COMPLETE |
| [20260717-a10-lemhi-canonical-configuration](20260717-a10-lemhi-canonical-configuration/package.md) | EXECUTED-COMPLETE |
| [20260717-a10m3-model-training-generation-selector-freeze](20260717-a10m3-model-training-generation-selector-freeze/package.md) | EXECUTED-COMPLETE |
| [20260717-a10m4-one-l40-qualification](20260717-a10m4-one-l40-qualification/package.md) | EXECUTED-COMPLETE |
| [20260717-a10m4o1-lemhi-operational-hardening](20260717-a10m4o1-lemhi-operational-hardening/package.md) | EXECUTED-COMPLETE |
| [20260717-a10-lemhi-canonical-v2-smoke](20260717-a10-lemhi-canonical-v2-smoke/package.md) | EXECUTED-HOLD |
| [20260717-a10-lemhi-canonical-v2-environment-closure-smoke](20260717-a10-lemhi-canonical-v2-environment-closure-smoke/package.md) | EXECUTED-HOLD |
| [20260717-a10-lemhi-canonical-v2-exact-asset-smoke](20260717-a10-lemhi-canonical-v2-exact-asset-smoke/package.md) | EXECUTED-COMPLETE |
| [20260717-a10-lemhi-canonical-v2-designation](20260717-a10-lemhi-canonical-v2-designation/package.md) | EXECUTED-COMPLETE |
| [20260717-a10m4o2-lemhi-toolkit-acceptance](20260717-a10m4o2-lemhi-toolkit-acceptance/package.md) | EXECUTED-COMPLETE |
| [20260717-a10m5-bounded-gpu-screen](20260717-a10m5-bounded-gpu-screen/package.md) | EXECUTED-HOLD-NO-VALID-NEURAL-FIT |
| [20260717-a10m5r1-cpu-export-memory-remedy](20260717-a10m5r1-cpu-export-memory-remedy/package.md) | EXECUTED-COMPLETE |
| [20260718-a10m5r2-corrected-cpu-export-screen](20260718-a10m5r2-corrected-cpu-export-screen/package.md) | EXECUTED-COMPLETE |
| [20260718-a10m5r3-candidate-family-capacity-knee](20260718-a10m5r3-candidate-family-capacity-knee/package.md) | EXECUTED-HOLD-A10-RESOURCE-BOUND |
| [20260718-a10m5r3r1-evidence-reconciliation](20260718-a10m5r3r1-evidence-reconciliation/package.md) | EXECUTED-COMPLETE |
| [20260718-a10m5r4-realized-temporal-adjudication](20260718-a10m5r4-realized-temporal-adjudication/package.md) | EXECUTED-HOLD-A10-REVISED-STOCHASTIC-PRISM-COMPARATOR |
| [20260718-a10m5r4r1-stochastic-prism-comparator](20260718-a10m5r4r1-stochastic-prism-comparator/package.md) | EXECUTED-COMPLETE |
| [20260718-a10m5r4r2-realized-temporal-adjudication](20260718-a10m5r4r2-realized-temporal-adjudication/package.md) | EXECUTED-HOLD-MODEL-RECONSTRUCTION-IDENTITY |
| [20260718-a10m5r4r2r1-reconstruction-identity-remedy](20260718-a10m5r4r2r1-reconstruction-identity-remedy/package.md) | EXECUTED-HOLD-EVALUATION-YEAR-AXIS |
| [20260718-a10m5r4r2r1r1-evaluation-year-axis-remedy](20260718-a10m5r4r2r1r1-evaluation-year-axis-remedy/package.md) | EXECUTED-HOLD-LEAP-CENTURY |
| [20260718-a10m5r4r2r1r2-leap-century-remedy](20260718-a10m5r4r2r1r2-leap-century-remedy/package.md) | EXECUTED-HOLD-NO-TEMPORALLY-ELIGIBLE-CAPACITY |
| [20260718-a10m5r7-structural-architecture-identification](20260718-a10m5r7-structural-architecture-identification/package.md) | EXECUTED-HOLD-OBSERVATION-SHARD-PATH |
| [20260718-a10m5r7r1-observation-shard-path-remedy](20260718-a10m5r7r1-observation-shard-path-remedy/package.md) | EXECUTED-HOLD-RESOURCE-AUTHORITY-EXHAUSTED |
| [20260718-a10m5r7r2-authorized-architecture-execution](20260718-a10m5r7r2-authorized-architecture-execution/package.md) | EXECUTED-HOLD-ARCHITECTURE-HYPOTHESIS-MIXED |
| [20260719-a10m5r8-climate-statistics-objective](20260719-a10m5r8-climate-statistics-objective/package.md) | EXECUTED-HOLD-AUTHORITY-SOURCE-IDENTITY |
| [20260719-a10m5r8r1-authority-source-identity-remedy](20260719-a10m5r8r1-authority-source-identity-remedy/package.md) | EXECUTED-HOLD-CALENDAR-MISSINGNESS |
| [20260719-a10m5r8r2-calendar-missingness-remedy](20260719-a10m5r8r2-calendar-missingness-remedy/package.md) | EXECUTED-HOLD-CALENDAR-END-EXCLUSION |
| [20260719-a10m5r8r3-calendar-end-exclusion-remedy](20260719-a10m5r8r3-calendar-end-exclusion-remedy/package.md) | EXECUTED-HOLD-CORE-OBJECTIVE-NOT-SUPPORTED |
| [20260719-a10-calendar-contract-hardening](20260719-a10-calendar-contract-hardening/package.md) | EXECUTED-COMPLETE |
| [20260719-a10m5r9-climate-normal-residual-architecture](20260719-a10m5r9-climate-normal-residual-architecture/package.md) | EXECUTED-HOLD-RESIDUAL-ARCHITECTURE-NOT-SUPPORTED |
| [20260719-a10m5r10-parallel-architecture-portfolio](20260719-a10m5r10-parallel-architecture-portfolio/package.md) | EXECUTED-HOLD-JOB-LOCAL-CAPACITY |
| [20260719-a10m5r10r1-candidate-job-local-capacity-remedy](20260719-a10m5r10r1-candidate-job-local-capacity-remedy/package.md) | EXECUTED-HOLD-PYTHON311-CONTROL-PLANE |
| [20260719-a10m5r10r1r1-python311-control-plane-remedy](20260719-a10m5r10r1r1-python311-control-plane-remedy/package.md) | EXECUTED-HOLD-COMPUTE-PYTHON311-ABSENT |
| [20260719-a10m5r10r1r2-portable-bootstrap-control-plane-remedy](20260719-a10m5r10r1r2-portable-bootstrap-control-plane-remedy/package.md) | EXECUTED-HOLD-CORPUS-ROOT-NESTING |
| [20260719-a10m5r10r1r3-corpus-extraction-root-remedy](20260719-a10m5r10r1r3-corpus-extraction-root-remedy/package.md) | EXECUTED-HOLD-CUBLAS-ENVIRONMENT-SCOPE |
| [20260719-a10m5r10r1r4-science-environment-closure-remedy](20260719-a10m5r10r1r4-science-environment-closure-remedy/package.md) | EXECUTED-COMPLETE |
| [20260719-a10m5r11-retained-adapter-temporal-generalization](20260719-a10m5r11-retained-adapter-temporal-generalization/package.md) | EXECUTED-HOLD-ADMISSION-ROLE-MATRIX |
| [20260719-a10m5r11r1-admission-role-matrix-remedy](20260719-a10m5r11r1-admission-role-matrix-remedy/package.md) | EXECUTED-HOLD-SCORER-COMPARATOR-BURNS |
| [20260719-a10m5r11r2-comparator-burn-contract-remedy](20260719-a10m5r11r2-comparator-burn-contract-remedy/package.md) | EXECUTED-HOLD-NO-TEMPORALLY-ELIGIBLE-CANDIDATE |
| [20260719-a10m5r12-continuous-latent-temporal-process](20260719-a10m5r12-continuous-latent-temporal-process/package.md) | EXECUTED-HOLD-ADMISSION-MATERIALIZATION |
| [20260719-a10m5r12r1-admission-materialization-remedy](20260719-a10m5r12r1-admission-materialization-remedy/package.md) | EXECUTED-HOLD-COLLECTION-CAPACITY |
| [20260720-a10m5r12r2-collection-ceiling-reconciliation](20260720-a10m5r12r2-collection-ceiling-reconciliation/package.md) | EXECUTED-HOLD-NO-TEMPORALLY-ELIGIBLE-CANDIDATE |
| [20260720-a10m5r13-selector-aligned-continuous-hierarchy](20260720-a10m5r13-selector-aligned-continuous-hierarchy/package.md) | EXECUTED-ABORTED-BEFORE-SUBMISSION |
| [20260720-a10m5r13r1-admission-controller-materialization-remedy](20260720-a10m5r13r1-admission-controller-materialization-remedy/package.md) | EXECUTED-HOLD-NO-TEMPORALLY-ELIGIBLE-CANDIDATE |
| [20260720-a10m5r13r2-semantic-plan-replay-authentication-remedy](20260720-a10m5r13r2-semantic-plan-replay-authentication-remedy/package.md) | EXECUTED-HOLD-NO-TEMPORALLY-ELIGIBLE-CANDIDATE |
| [20260720-a10m5r14-continuous-distribution-head-factorial](20260720-a10m5r14-continuous-distribution-head-factorial/package.md) | EXECUTED-ABORTED-BEFORE-SUBMISSION |
| [20260720-a10m5r14r1-admission-role-matrix-remedy](20260720-a10m5r14r1-admission-role-matrix-remedy/package.md) | EXECUTED-HOLD-OPERATIONAL-PREREQUISITES |
| [20260720-a10m5r14r2-shared-environment-four-l40-portfolio](20260720-a10m5r14r2-shared-environment-four-l40-portfolio/package.md) | EXECUTED-ABORTED-BEFORE-SUBMISSION |
| [20260720-a10m5r14r2r1-inherited-admission-checker-identity-remedy](20260720-a10m5r14r2r1-inherited-admission-checker-identity-remedy/package.md) | EXECUTED-HOLD-FOUR-IDLE-L40-UNAVAILABLE |
| [20260720-a10m5r14r2r2-two-l40-two-wave-portfolio](20260720-a10m5r14r2r2-two-l40-two-wave-portfolio/package.md) | EXECUTED-HOLD-NO-TEMPORALLY-ELIGIBLE-CANDIDATE |
| [20260721-a10m5r15-external-normal-conditioning](20260721-a10m5r15-external-normal-conditioning/package.md) | HOLD-A10M5R15-ENGINEERING-INCOMPLETE |
| [20260721-a10m5r15r1-prism-eligible-cohort](20260721-a10m5r15r1-prism-eligible-cohort/package.md) | A10M5R15R1-COHORT-READY |
| [20260721-a10m5r15r2-external-normal-conditioning-execution](20260721-a10m5r15r2-external-normal-conditioning-execution/package.md) | EXECUTED-HOLD-SUCCESSOR-CONTROL-IDENTITY |
| [20260722-a10m5r15r2r1-successor-control-identity-calibration](20260722-a10m5r15r2r1-successor-control-identity-calibration/package.md) | A10M5R15R2R1-SUCCESSOR-CONTROL-IDENTITY-READY |
| [20260722-a10m5r15r2r2-successor-control-execution](20260722-a10m5r15r2r2-successor-control-execution/package.md) | EXECUTED-HOLD-PORTFOLIO-LAUNCHER-FAILURE |
| [20260722-a10m5r15r2r3-portfolio-evidence-remedy](20260722-a10m5r15r2r3-portfolio-evidence-remedy/package.md) | EXECUTED-HOLD-E2-INITIALIZATION-IMPLEMENTATION |
| [20260722-a10m5r15r2r4-e2-initialization-remedy](20260722-a10m5r15r2r4-e2-initialization-remedy/package.md) | EXECUTED-HOLD-OCCUPANCY-PARSER |
| [20260812-a10m5r15r2r5-pending-admission-remedy](20260812-a10m5r15r2r5-pending-admission-remedy/package.md) | HOLD — E1 NONFINITE TRAINING |
| [20260825-a11-forced-monthly-annual-stochastic-generator](20260825-a11-forced-monthly-annual-stochastic-generator/package.md) | EXECUTED-HOLD-CONTRACT-NONCONFORMANCE |
| [20260825-a11e-exploratory-strategy-lab](20260825-a11e-exploratory-strategy-lab/package.md) | EXECUTED-COMPLETE |
| [20260825-a11e1-observed-strategy-comparison](20260825-a11e1-observed-strategy-comparison/package.md) | EXECUTED-COMPLETE |
| [20260825-a11e2-nearest-candidate-forcing](20260825-a11e2-nearest-candidate-forcing/package.md) | EXECUTED-COMPLETE — SUPPORTED_FOR_EXPLORATION |
| [20260825-a11e3-multi-member-forcing-stability](20260825-a11e3-multi-member-forcing-stability/package.md) | EXECUTED-COMPLETE — STABLE_FOR_EXPLORATION |
| [20260825-a11e4-heterogeneity-attribution](20260825-a11e4-heterogeneity-attribution/package.md) | EXECUTED-COMPLETE — NO_STABLE_METADATA_ASSOCIATION |
| [20260827-a11e5-interannual-family-stability](20260827-a11e5-interannual-family-stability/package.md) | EXECUTED-COMPLETE — NOT_VIABLE_ON_FROZEN_CRITERION |
| [20260827-a11e5d-directional-error-attribution](20260827-a11e5d-directional-error-attribution/package.md) | EXECUTED-COMPLETE — DIRECTIONAL_ERROR_ATTRIBUTED |
| [20260827-a11e6-faithful-baseline-comparison](20260827-a11e6-faithful-baseline-comparison/package.md) | EXECUTED-COMPLETE — MIXED_VS_FAITHFUL |
| [20260827-a11e6s-faithful-temperature-static-review](20260827-a11e6s-faithful-temperature-static-review/package.md) | EXECUTED-COMPLETE — DESIGN_CONSISTENT_UNDERDISPERSION_EXPECTED |
| [20260828-a11e7-faithful-temperature-qc-attribution](20260828-a11e7-faithful-temperature-qc-attribution/package.md) | EXECUTED-COMPLETE — QC_MATERIAL_AND_STRUCTURAL_DEFICIT_REMAINS |
| [20260904-a11e8-deterministic-cohort-joint-foundation](20260904-a11e8-deterministic-cohort-joint-foundation/package.md) | EXECUTED-COMPLETE — THERMAL_COMPONENT_REJECTED |
| [20260910-a11e9-thermal-mean-regression-attribution](20260910-a11e9-thermal-mean-regression-attribution/package.md) | EXECUTED-COMPLETE — CENTERING_REMEDY_SUPPORTED |
| [20260910-a11e10-centered-thermal-prospective-validation](20260910-a11e10-centered-thermal-prospective-validation/package.md) | EXECUTED-COMPLETE — CENTERED_THERMAL_COMPONENT_REJECTED |
| [20260910-a11e11-cohort-temporal-instability-attribution](20260910-a11e11-cohort-temporal-instability-attribution/package.md) | EXECUTED-COMPLETE — STATION_CONCENTRATED_LOADING_INSTABILITY |
| [20260910-a11e12-station-loading-signal-influence](20260910-a11e12-station-loading-signal-influence/package.md) | EXECUTED-COMPLETE — STATION_SPECIFIC_NO_COMMON_LOADING_RULE |
| [20260910-a11e13-thermal-successor-law-freeze](20260910-a11e13-thermal-successor-law-freeze/package.md) | EXECUTED-COMPLETE — AR1_FEASIBLE_TRANSFER_REQUIRED |
| [20260910-a11e14-ar1-parameter-transfer](20260910-a11e14-ar1-parameter-transfer/package.md) | EXECUTED-COMPLETE — REGIME_PHI_TRANSFER_SUPPORTED |
| [20261208-a11e15-transferred-ar1-fresh-burn-validation](20261208-a11e15-transferred-ar1-fresh-burn-validation/package.md) | EXECUTED-COMPLETE — TRANSFERRED_AR1_FRESH_BURN_VALIDATED |
| [20261208-a11e16-regime-loading-transfer](20261208-a11e16-regime-loading-transfer/package.md) | EXECUTED-COMPLETE — LOADING_NONDEPLOYABLE_RETIRE_THERMAL_CAMPAIGN |
| [20261208-a11e17-observed-monthly-coherence](20261208-a11e17-observed-monthly-coherence/package.md) | EXECUTED-COMPLETE — COHERENCE_PENALTY_RESAMPLING_ROBUST |
| [20260826-a12-station-selection-heuristic-evaluation](20260826-a12-station-selection-heuristic-evaluation/package.md) | EXECUTED-HOLD-UNLOCALIZABLE-DONOR |
| [20260826-a12r1-localizability-aware-selection](20260826-a12r1-localizability-aware-selection/package.md) | EXECUTED-COMPLETE |
| [20260826-a12r2-localizability-repair-comparison](20260826-a12r2-localizability-repair-comparison/package.md) | EXECUTED-HOLD-REPAIR-INELIGIBLE |
| [20260826-a12r3-localizable-selector-quality](20260826-a12r3-localizable-selector-quality/package.md) | EXECUTED-COMPLETE — CLOSEST_PREFERRED |
| [20260826-a12r4-station-source-cli](20260826-a12r4-station-source-cli/package.md) | EXECUTED-COMPLETE — CLOSEST_DEFAULT |
| [20261209-a13m0-cyclic-state-predictability](20261209-a13m0-cyclic-state-predictability/package.md) | EXECUTED-COMPLETE — CYCLIC_STATE_PREDICTABILITY_NOT_SUPPORTED |
| [20261209-a13m1-independent-monthly-state](20261209-a13m1-independent-monthly-state/package.md) | EXECUTED-COMPLETE — INDEPENDENT_MONTHLY_STATE_PREDICTABILITY_SUPPORTED |
| [20261209-a13m2-station-available-predictors](20261209-a13m2-station-available-predictors/package.md) | EXECUTED-COMPLETE — STATION_AVAILABLE_PREDICTABILITY_SUPPORTED |
| [20261209-a13m3-independent-monthly-fresh-generation](20261209-a13m3-independent-monthly-fresh-generation/package.md) | EXECUTED-COMPLETE — INDEPENDENT_MONTHLY_FRESH_GENERATION_REJECTED |
| [20261223-a3-observed-parquet](20261223-a3-observed-parquet/package.md) | EXECUTED-COMPLETE — one mapped daily Parquet input per series, RH or VPD extrema and standalone v2 output. [Evidence](20261223-a3-observed-parquet/artifacts/results.md) |
| [20261223-ci-zenodo-governance](20261223-ci-zenodo-governance/package.md) | EXECUTED-COMPLETE — protected PRs, hosted CI, governance and [6.0.0 source and binaries](../../release/DOIS.md) with [verified sidecars](20261223-ci-zenodo-governance/artifacts/execution.md). Dedicated runner activation deferred by operator. |
| [20260722-lemhi-gpu-capacity-policy](20260722-lemhi-gpu-capacity-policy/package.md) | EXECUTED-COMPLETE |
| [20260718-prism-mode-bundle-pedigree](20260718-prism-mode-bundle-pedigree/package.md) | EXECUTED-COMPLETE |
| [20260718-prism-residual-attribution](20260718-prism-residual-attribution/package.md) | SCAFFOLDED |
| [20260719-a10m5o1-multi-l40-toolkit-hardening](20260719-a10m5o1-multi-l40-toolkit-hardening/package.md) | EXECUTED-COMPLETE |
| [20260719-a10m5o1r1-evidence-token-projection-hardening](20260719-a10m5o1r1-evidence-token-projection-hardening/package.md) | EXECUTED-COMPLETE |
| [20260719-a10m5o1r2-terminal-failure-closure-hardening](20260719-a10m5o1r2-terminal-failure-closure-hardening/package.md) | EXECUTED-COMPLETE |
| [20260720-a10m5o1r3-composed-admission-identity-hardening](20260720-a10m5o1r3-composed-admission-identity-hardening/package.md) | EXECUTED-COMPLETE |
| [20260719-a10m5o2-canonical-multi-l40-qualification](20260719-a10m5o2-canonical-multi-l40-qualification/package.md) | EXECUTED-COMPLETE |
| [20260719-a10m5o2d1-l40-interconnect-diagnostic](20260719-a10m5o2d1-l40-interconnect-diagnostic/package.md) | EXECUTED-COMPLETE |
