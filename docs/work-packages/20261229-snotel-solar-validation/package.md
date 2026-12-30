# Independent validation of SNOTEL solar radiation

**Use the reported hour as the start of the solar interval for both SRADV and SWINV in the next build. Use L3 for gaps within measured records and L5 for modeled windows without a radiation sensor.** Both methods beat same-clock ERA5 on both daylight metrics in all five tests under both clocks. Interval start improved both metrics for both methods in every test, for daylight and all hours. The existing [development database](../20261229-snotel-solar/package.md) remains byte-for-byte unchanged.

## What changed with the clock

The comparison uses the same 71,847 verified daylight hours at 99 stations. A pair qualifies if either interpretation has positive light in the ERA5 envelope. The [combined summary](artifacts/combined.csv) weights stations equally after combining disjoint periods at any station appearing twice. Each entry below is MAE / RMSE in W/m². Lower is better.

| Method | Timestamp ends the interval | Timestamp starts the interval | MAE reduction from changing clocks |
|---|---:|---:|---:|
| L0 ERA5 | 156.29 / 213.15 | 137.92 / 194.10 | 11.8% |
| L3 local history, edges and peers | 78.89 / 119.83 | **74.62 / 115.51** | 5.4% |
| L5 regional calibration and peers | 140.23 / 192.68 | **123.04 / 175.06** | 12.3% |

With the interval-start clock, L3 reduced station-average daylight MAE by 45.9% and L5 by 10.8% against ERA5. On [all 110,326 verified hours](artifacts/combined.csv), MAE fell from 55.45 to 52.55 for L3 and from 95.80 to 84.19 for L5 when changing clocks. The clock improvement is larger for L5, which cannot use the station's radiation history.

The [prespecified decision](protocol.md) used unrounded fold scores. The [clock decision](artifacts/clock.csv) required lower MAE and RMSE for both methods under both light selections across every fold for an element. All [timing differences](artifacts/timing.csv) favored the later alignment. This supports a predictive alignment. Instrument logging semantics still require separate evidence. Do not infer a change to other weather channels from this result.

## Results by independent test

[Daylight MAE / RMSE](artifacts/metrics.csv) in W/m² under the interval-start interpretation. Reserved sites were excluded from solar model development. The five groups have disjoint target hours. The same reserved station can contribute to both periods.

| Sensor and targets | Sites | Hours | ERA5 | L3 | L5 |
|---|---:|---:|---:|---:|---:|
| SRADV reserved sites through 2018 | 14 | 31,270 | 100.30 / 158.79 | 58.52 / 108.11 | 84.01 / 137.60 |
| SRADV reserved sites 2022–25 | 14 | 7,586 | 111.54 / 163.37 | 60.81 / 101.26 | 90.35 / 138.55 |
| SRADV development sites 2022–25 | 24 | 14,785 | 120.87 / 169.33 | 73.43 / 110.02 | 101.27 / 148.20 |
| SWINV reserved sites 2022–25 | 14 | 5,617 | 174.85 / 234.76 | 85.01 / 124.44 | 162.94 / 217.78 |
| SWINV new sensors at development air sites 2022–25 | 46 | 12,589 | 142.69 / 199.64 | 76.06 / 116.40 | 131.04 / 183.33 |

The [20 model comparisons](artifacts/decision.csv) all passed. At individual stations, [L3 beat ERA5](artifacts/combined.csv) on both metrics at 94 of 99, L5 at 57. L5 tied ERA5 at all [31 sites without an eligible peer](artifacts/donors.csv), including 28 of the 60 SWINV sites. Where peers were geographically eligible, L5 won both metrics at 28 of 36 SRADV and 29 of 32 SWINV sites. Eligibility does not guarantee a live peer. L5 can use pre-2022 regional calibration even when no contemporary observation is available.

## Limitations for forcing

- **SWINV has substantial positive bias.** The [station-average daylight bias](artifacts/combined.csv) for L5 is +113.24 W/m² on SWINV and +25.12 on SRADV. L3 reduces these to +35.00 and +5.18. SWINV has no Alaska validation targets. The modeled-site test suppresses target history at sites where a sensor supplied truth. It cannot measure error at genuinely uninstrumented locations.
- **Strong radiation remains underestimated.** On [996 verified SWINV readings ≥800 W/m²](artifacts/segments.csv), pooled MAE was 69.90 for ERA5, 148.47 for L3 and 102.48 for L5. The corresponding errors on 1,131 SRADV readings were 366.17, 410.29 and 441.16. These include flagged source periods. Both models still improved pooled common-daylight MAE on unflagged observations for each sensor. See the [region, width, warning and peer breakdown](artifacts/pooled.csv).
- **Daily energy gains from the clock change were negligible.** Across [3,381 complete 24-reading blocks](artifacts/blocks.csv), MAE in MJ/m² changed from 2.595 to 2.600 for L3 and 4.586 to 4.577 for L5. These comparisons retain identical physical readings, so the later windows start at 01:00 local. Recompute calendar-day energy from the revised hours on the next build. [SWINV energy bias](artifacts/energy.csv) warrants attention even after the clock change.

## Design and verification

We started from `b8472ce7` on `feat/ghcn`. The [panel](artifacts/panel.csv) comes from the 693-site S8 roster. We checked 289 source files and reconciled 5,249,825 screened observations at 111 stations. Drop 71 right-edge readings for which the later interpretation leaves air support. The [2,220 blocks](artifacts/support.csv) cover 127,189 hours at 99 stations and contain [114,310 recorded answers](artifacts/labels.csv), including 3,984 AWDB edits outside the verified sample. Exclude 2019–21 targets. Require six accepted readings per candidate day for scheduling. No month or year completeness inference.

Nominal `t = period − 87649` and alternative `t + 1` are interval starts since 1980 on fixed local clocks. Read ERA5 at the corresponding UTC interval end. We checked the leap year, the ten-hour ERA5 seam, coverage through 09 UTC on 1 January 2026 and equality of all 5,135,444 visible readings and grades after translating the clock. Every target remained hidden from local and donor fits.

The [Rust validation changes](../../../research/ghcn-rs/snotel/l-validation.patch) apply to a temporary copy of the frozen solar code. L3 reconstructs retrospectively from visible history on either side, including within target years. L5 fits calibration bins only before local 2022 on each clock. The final nominal 2021 hour crosses that cutoff after translation. Both use live observations from the original 36 donor sites, excluding self and same-cell donors. Dropping the target from the donor roster reproduced L5 exactly over 18,249,535 air hours per interpretation.

[Forecast replay](../../../research/ghcn-rs/snotel/l-validation.sh) uses the screened AWDB, station roster and solar development caches. From the repository root run

```sh
bash research/ghcn-rs/snotel/l-validation.sh
```

The script verifies both clock predictions without scoring. The forecast and [scorer](../../../research/ghcn-rs/snotel/l-validation-score.sql) freeze was `71372a90`. The guarded scorer joined the answers once in the staging directory. The targets are spent. The [summary](summary.sql) runs in `artifacts/` on rounded published metrics. It combines station errors using hour counts, pooling the squared RMSE before the square root. The [coverage audit](coverage.sql) uses the staged station roster and station scores only.

Warm replay took 13.98 s, including 0.84 s and 1.06 s for the two Rust prediction passes. Scoring took 1.94 s. Maximum sampled process RSS was 1,437 MiB with four Rayon workers and one Polars thread. The generated model, SNOTEL and GHCN research crates and root workspace passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. With explicit example tests, 439 passed and 10 were ignored. No production crate changed.

## Sensitivity and independent review

Two SWINV stations contributed just 9 and 25 verified daylight readings. The [sensitivity check](artifacts/robustness.csv) removed each station in turn from its fold average, leaving forecasts and donor pools fixed. Both error improvements survived all 448 station omissions for model comparisons and 448 for timing. This checks how individual stations influence the summary. Spatially correlated errors and the limited geographic coverage remain sources of uncertainty.

`continuity_review` independently reviewed `b8472ce7..71372a90` before scoring, then `71372a90..9c313c3c` and `9c313c3c..1b1b57eb`. All three reviews were clean. The reviewer checked masks, clipping, clock alignment, donor exclusions, scores, timing decisions, peer coverage and all 896 station omissions. We documented the per-clock calibration cutoff, repeated stations, sparse SWINV support and the difference between geographic and live peer availability.
