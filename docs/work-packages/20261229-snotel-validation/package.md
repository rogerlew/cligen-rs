# SNOTEL precipitation validation

**Retain P8 with P7 fallback for retrospective daily reconstruction.** The pair passed the [frozen criteria](protocol.md) on all three reserved folds. The direct hourly test at Porter Canyon slightly favored P7. We have no second hourly reference site. This work validates a research choice and leaves the production archive unchanged.

## Decision evidence

The primary comparison covers all 30,074 verified continental outage days. The reference is P7 alone. The P8 column always includes P7 fallback. Values are [daily mean absolute errors](artifacts/overall.csv) in mm. A [site win](artifacts/wins.csv) means lower station-specific MAE by more than 1e−8 mm.

| Held out | Years | Blocks, all tasks | Verified continental days | P7 | P8 | Reduction | P8 site wins |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Stations | Through 2018 | 21,494 | 11,540 | 1.758 | 0.864 | 50.8% | 114/114 |
| Years | 2022–2025 | 28,239 | 15,358 | 1.477 | 0.706 | 52.2% | 474/503 |
| Stations and years | 2022–2025 | 6,342 | 3,176 | 1.590 | 0.768 | 51.7% | 104/114 |

Pooled by day, MAE fell from 1.597 to 0.773 mm, RMSE from 3.190 to 1.855 mm and signed bias from −0.118 to −0.020 mm. Bias is prediction minus observation. The result also holds with equal station weights, for each of the [3-, 7- and 30-day outages](artifacts/duration.csv), and nationally with Alaska included. National verified daily MAE fell from 1.758 to 0.876, 1.502 to 0.760 and 1.587 to 0.772 mm in table order. The folds share stations or years. These are descriptive comparisons.

- At [0.254 mm](artifacts/occurrence.csv), P8 missed 232 wet days versus 1,679 for P7. False alarms fell from 5,021 to 3,031. The critical success index rose from 0.608 to 0.784. At 2.54 mm it rose from 0.588 to 0.688.
- On [704 days with ≥25 mm](artifacts/heavy.csv), MAE fell from 8.52 to 5.20 mm. Both methods underestimated heavy precipitation. Mean bias improved from −4.91 to −1.51 mm.
- Verified continental cumulative gauge state MAE fell from 7.72 to 6.68, 5.34 to 4.43 and 6.11 to 5.19 mm. Gauge state is a running accumulation. Its error does not measure hourly rainfall intensity.
- [Estimated and corrected observations](artifacts/overall.csv) remain separate. Across the US the scorer matched 30,873 verified, 22,330 estimated and 17 corrected daily readings. Daily MAE on estimated readings fell in each fold. All corrected days came from one continental site in the joint fold.
- Porter Canyon, Nevada supplied all 4,104 verified hourly intervals. Hourly MAE rose from 0.188 to 0.196 mm and RMSE from 0.733 to 0.833 mm. On [66 complete wet days](artifacts/timing.csv), daily maximum hourly amount MAE rose from 1.679 to 1.741 mm. P7 missed four days and P8 missed five. On the 61 days both predicted wet, precipitation-weighted center error rose from 3.03 to 3.24 hours. This measures the center of rainfall, not the hour of peak intensity.

### Scope of independence

The [v1 fixture](../20261229-snotel-precip/package.md) excluded these targets from development. Earlier exploration disqualified 2019–2021 at reserved sites. Record screening used availability across the archive. We excluded reserved sites from all donor lists and used no fitted corrections. Both methods could use unmasked contemporaneous observations and visible target boundaries.

PRISM may have incorporated readings hidden locally. This experiment tests transfer to withheld stations and years when reconstructing an archive with those grids available. A failed instrument may also leave PRISM without that observation. The size of the gain in that setting remains unknown. Testing that question requires documented station exclusions or independent reference gauges. The v1 reserved folds are now spent. Do not use them as fresh confirmation of further model changes.

## Replay and checks

On `feat/ghcn`, commit `14535d7` froze [code, protocol, inputs and predictions](artifacts/freeze.sha256) before opening the reserved key. The model formulas came from `d0eb3e1`. Prepare the [development caches](../20261229-snotel-prism/package.md) first. From the repository root run

```sh
bash research/ghcn-rs/snotel/validation.sh
```

The replay verifies the [masked inputs](artifacts/inputs.sha256), [ERA5 sidecars](artifacts/grid.sha256), [predictions](artifacts/predictions.sha256) and [coverage](artifacts/support.csv) without accessing answer keys. The [aggregate scorer](../../../research/ghcn-rs/snotel/validation-score.sql) was dry-run on synthetic labels, then run once with the reserved DuckDB opened read-only and the frozen predictions in `raw/pred`. It matched all 2,289,940 labels, including 2,232,616 gauge states. Only aggregate reports and hashes enter Git.

The masked panel has 111,898,267 hours and 4,662,394 days at 652 sites. All windows stay within screened support. Across both periods, daily precipitation and cumulative gauge states supply controls and peers. Temperature and direct rainfall remain outside predictor inputs. The [specification](../../specifications/SPEC-SNOTEL.md#fixed-p8-and-p7-validation) describes the grid calendar and output schema.

- Copernicus ERA5 via Open-Meteo provided hourly precipitation. We reused 404 development cells, added 75, and extended all 479 through 2025 plus nine UTC hours. Ten overlapping end stamps matched at each seam.
- Oregon State University PRISM Climate Group daily AN91d precipitation at 800 m covered 622 continental sites. We added 114 site histories and extended 508 through 2025. All 508 overlapping 2022-01-01 records matched. Caches use Parquet with JSON receipts.
- Both methods covered all 2,618,856 core hours. They conserved 55,899 visible daily controls and all 4,035 usable guarded budgets to 1e−7 mm. Eight outages had one anchor and one had a decreasing bracket. Neither method forced a budget in these nine cases. Alaska reproduced P7 exactly. Seven continental outages covering 37 core days used P7 because the budget was positive and aligned PRISM precipitation was zero.
- On the local ten-worker release build, cached input projection took 2.40 seconds and paired prediction 1.42 seconds. The repeat took 1.77 and 1.41 seconds. Aggregate scoring took 0.35 seconds. Times exclude acquisition, compilation and separate digest checks.
- Prediction and report replays for the P7 and P8–P10 development suites matched their frozen receipts. Formatting, Clippy with warnings denied and default tests passed in the SNOTEL crate, GHCN research crate and workspace.

## Independent review

EXECUTED-COMPLETE on 2026-12-29. Reviewer `continuity_review` checked `14535d7` against `d0eb3e1` and independently reconstructed the masked outage totals. All 53,220 P7 and 51,781 continental P8 daily totals agreed within 3e−13 mm. No masked readings leaked into controls or peer observations. The reviewer checked ERA5 source samples, PRISM calendar and coordinates, and the full guard and donor counts.

During pre-score review the reviewer identified that the initial grade check excluded C. We allowed C separately, kept V primary and tightened the null checks for peer counts. The reviewer verified both fixes, all frozen hashes and aggregate reconciliation across grades, regions, durations, occurrence, heavy days and site wins. No blockers remained. The reviewer had no access to individual answers during review.
