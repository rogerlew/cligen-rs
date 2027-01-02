# Limited wind history at SNOTEL stations

**N7 improved both speed and vector accuracy with zero or six prior calibration hours and observed wind on both sides of the gap. N2 won at 24 hours and every longer history tested.** The advantage replicated on a second group of development stations. Keep N2 for established records and N4 where local wind is absent. The existing archive does not warrant a rebuild for this narrow case.

## Results

We withheld 185,212 distinct hours at 71 development stations. Six pairs included an agency estimate. The primary comparison uses 185,206 verified speed and direction pairs, including calm. We evaluated the same gaps at eight history levels. Repeating a target at different levels does not increase the independent sample size.

The [selection group](artifacts/select/primary.csv) comprised 46 stations and 115,805 verified hours. All three hybrids improved both metrics over both controls at zero and six hours. None did so at 24 hours. [N7 won](artifacts/select/choice.csv) on the prespecified normalized error criterion. We committed that decision before scoring the 25 check stations. [Both selected levels passed](artifacts/check/decision.csv).

Each entry gives speed MAE / vector RMSE in m/s on [69,401 verified hours at the check stations](artifacts/check/primary.csv). We calculated both metrics within each station and weighted stations equally. Lower is better.

| Prior hours | N2 local | N4 regional | N5 by gap length | N6 by distance to edge | N7 blended background |
|---:|---:|---:|---:|---:|---:|
| 0 | 1.236 / 2.218 | 1.180 / 2.138 | 1.091 / 2.032 | 1.074 / 2.014 | **1.043 / 1.971** |
| 6 | 1.115 / 2.064 | 1.180 / 2.138 | 1.075 / 2.009 | 1.053 / 1.984 | **1.047 / 1.976** |
| 24 | **0.899 / 1.768** | 1.180 / 2.138 | 1.047 / 1.969 | 1.015 / 1.931 | 1.002 / 1.912 |

N7 reduced speed MAE by 11.6% against the better control at zero hours and by 6.1% at six. [Station results](artifacts/check/wins.csv) show both metrics improved against N4 at all 25 check sites at each of these levels. Against N2 they improved together at 23 sites with zero prior hours and 18 sites with six. N2's station-average speed MAE fell to 0.595 at 168 hours and 0.406 at 8,760 hours. N7's small disadvantage persisted at those longer histories. The [comparison table](artifacts/check/comparison.csv) includes all levels.

## Where the gain came from

N2 calibrates the ERA5 vector and scalar speed against visible local observations, then adjusts the forecast with residuals from nearby hours. N4 uses ERA5 and contemporaneous departures from up to eight other stations. N5 takes N2 through 24 hours and N4 for longer gaps. N6 uses N2 within 12 hours of either endpoint and N4 farther inside the gap.

N7 gives N4 a weight of `72 / (72 + prior hours)` and the N2 regression the remaining weight. It blends speed and the two horizontal components, then applies the existing 12-hour residual bridge relative to that blended background, including at the anchors. At zero history N7 starts from N4 and uses local endpoints. At six hours N4 still has 92.3% weight. By 24 hours the fit to local observations helps enough that this much reliance on the regional estimate costs accuracy.

- At zero history, [pooled speed MAE](artifacts/check/duration.csv) through 24 hours fell from 0.824 for N2 to 0.715 for N7. For multiday gaps it fell from 1.164 for N4 to 1.135 for N7. At six hours the multiday advantage over N4 was only 0.024 m/s.
- [Peer availability matters](artifacts/strata.csv). At six hours N7 improved pooled speed MAE over N2 from 1.118 to 1.032 when a peer was present. On the 5,133 hours without a reporting peer it worsened from 1.238 to 1.431. N7 can still see peers at the endpoints. In Alaska, six-hour speed MAE improved from 0.922 to 0.876, while vector RMSE worsened from 1.735 to 1.759.
- Excluding [2,486 flagged hours](artifacts/check/unflagged.csv) preserved the two passes. At six hours, [pooled errors over 5 m/s](artifacts/check/pooled.csv) increased from 240 for N2 to 274 for N7. N7 issued 61,767 bearings on 62,653 moving hours with 67.6° mean angular error. The check group had just 19 hours at or above 8 m/s. N7 underestimated those by 5.60 m/s on average. The [selection group](artifacts/select/pooled.csv) had 1,010 such hours with N7 bias of −3.25 m/s. Do not infer improved extreme-wind accuracy.

## Would it change the existing archive?

The [natural gap inventory](artifacts/opportunity.csv) accounts for all 524,270 interior speed fills in the development database. It counts available observations before each gap. The retrospective archive can also calibrate from later history. This tally is a measure of opportunity only.

No naturally occurring speed gaps with usable immediate endpoints had exactly zero or six previous usable hours before the left endpoint. At one to five prior hours, six one-hour gaps lacked both channels. A single [7,209-hour speed gap](artifacts/early_multiday.csv) at `1085:WA:SNTL` had two previous hours and retained direction at 7,203 hours. That is a different problem from the joint losses studied here. The experiment does not establish an exact switching threshold or support rewriting these hours.

Across all gaps with fewer than 24 prior observations and two usable anchors, only 36 of 7,247 hours fell in gaps with both channels absent throughout. In the inventory, `both_missing=false` means at least one bearing survived somewhere in the gap.

## Experimental design

The [protocol](protocol.md) and [receipts](artifacts/freeze.sha256) were committed on `feat/ghcn` at `b915bbf` from `7f92ee6`. The [selection](artifacts/select/comparison.csv) was locked at `0b84f3a` before scoring the check group at `91a7626`. Supplemental diagnostics followed at `2a8a75f9`. The gate requires lower speed MAE and lower vector RMSE than both controls before rounding. Rank by the number of consecutive passing levels starting at zero, then the average sum of ratios to the better control on each metric. The check must reproduce each selected pass.

The [Rust experiment](../../../research/ghcn-rs/snotel/wind-hybrid.rs) uses the [original wind implementation](../20261229-snotel-wind/package.md) with a temporary entry point and the unrestricted local fit disabled. Rebuild the original masks and retain those holes. The [new sample](artifacts/support.csv) comprises 2,380 selection and 1,323 check blocks from complete paired local days through 2018. No new target day overlaps an original target day at the same station. This keeps the earlier pilot years and [independent wind validation](../20261229-snotel-wind-validation/package.md) out of the target sample.

Use the S8 station windows and fixed local standard clock. Shift AWDB interval ends back one hour after the 87,648-hour epoch adjustment. Retain the two bracketing ERA5 hours for each hourly vector. Verify the original screened observations, grid and prior masks before scheduling. Hide speed, direction and both grades across all sites simultaneously. Partition the 77 original paired sites by a seeded station hash separately within Alaska and the contiguous states. The final third of each ordered list, rounded up, forms the check group. Six stations had insufficient support for new targets. Both groups share visible donors. The check is a replication on different development stations with simulated data scarcity.

For calibration use the last requested number of visible vectors strictly before the left anchor, counting measured calm as usable. Discard earlier readings and all later observations from regression fitting. Both immediate endpoints remain available to the bridge. [Observed history spans](artifacts/history.csv) vary because missing hours do not count. Require enough data for the 8,760-hour comparison for every gap. This favors stations with established records. It cannot represent an entirely uninstrumented station or prove behavior during an actual startup.

## Reproduction and review

**Ran** from the repository root with the same AWDB, S8 and development wind caches, Rust 1.95.0, DuckDB 2.0.1, four Rayon workers and one Polars thread.

```sh
bash research/ghcn-rs/snotel/wind-hybrid.sh
cd docs/work-packages/20261229-snotel-wind-hybrid/artifacts
duckdb -readonly -list ../../20261229-snotel-wind/raw/wind.duckdb < ../diagnostics.sql
```

The first command verifies both answer digests and the forecasts without scoring. The second reconciles published aggregates and audits real gap availability. The original scores used the following in each cohort's staging directory, with `phase` set to `select` then `check` and `src` the absolute SNOTEL research directory. A read-only link to the original wind archive supplied review flags. Its signature matched. The [scorer](../../../research/ghcn-rs/snotel/wind-hybrid-score.sql) reads only the current cohort's key. These answers are spent.

```sh
{
  echo "SET VARIABLE cohort='$phase';"
  cat "$src/wind-hybrid-score.sql" "$src/wind-hybrid-$phase.sql"
} | bash "$src/temperature-guard.sh" duckdb -list
```

Clean warm replay took 13.12 s, including 0.42 s to schedule new gaps and 0.83 s for all five forecasts at eight history levels. Peak sampled process RSS was 1,575 MiB. The audit independently checked history ranks, masking, rule boundaries and exact N4 invariance. A synthetic score exercised the selection and replication steps. Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` in the temporary experiment, SNOTEL and GHCN crates and root workspace. Including explicit example tests, 440 passed and 10 were ignored.

`continuity_review` independently checked `7f92ee6..b915bbf` before scoring and `b915bbf..2a8a75f9` for selection, replication and archive applicability. No blockers. The reviewer reconciled the results and all 320 regional and peer summaries. We clarified the role of shared donors, missing peers, partial direction coverage and the limited applicability of the two passing calibration levels.
