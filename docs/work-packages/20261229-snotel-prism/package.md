# SNOTEL precipitation P8–P10

Start from `05e3de9` on `feat/ghcn`. Optimize the retrospective gap-free series using [P7](../20261229-snotel-p7/package.md) as the reference and fallback. Keep all reserved answers closed. These development results measure reconstruction against synthetic gaps. PRISM may contain the original station reading. A real gauge outage can remove that information upstream.

## Plan before scoring

Use the same 117,092 development blocks across 534 sites, including 111,725 blocks and 107,446 outage days at 508 continental sites. Reconcile the 73,568,136 training hours, 66,399,580 accepted gauge readings, 3,065,316 daily labels and 2,934,708 daily values with the P7 preflight. Verify all 404 ERA5 cells. Test PRISM on continental sites. Retain identical P7 estimates at all 26 Alaska sites and report those separately.

* P8 distributes each noon-UTC PRISM amount in proportion to ERA5 intervals over that same grid day. Use equal fractions for a dry grid profile. Reassemble local days, then conserve visible daily amounts or the guarded cumulative budget. Use ERA5 if a positive visible amount has no PRISM signal and P7 if an entire positive-budget outage has no PRISM mass.
* P9 uses 75% of P8's aligned local daily amount and 25% of P7's unconstrained amount as daily weights before budget normalization. Keep P7's hourly profile. The soft constraint retains some neighbor evidence when PRISM misses a day.
* P10 uses the same mixture with a site correction to the aligned PRISM amount. Use visible V days only, fitting a multiplicative correction by season and predictor amount with shrinkage. A single constant ratio would largely cancel in budget normalization. Do not use hidden values, alternate gauges or station estimates for calibration.

Score daily MAE, bias, RMSE, station wins, wet-day misses and false alarms at 0.254 and 2.54 mm, dry and ≥25 mm days, outage length and donor availability. Separate V and E. Check gauge states, direct intervals, peak and timing, control disagreements, extreme hourly errors, and daily mass. Freeze predictions before scoring. No automatic replacement of production data.

P10 groups strictly positive aligned PRISM estimates into <2.54, 2.54–10, 10–25 and ≥25 mm using left-inclusive cutoffs. Use the ratio of observed to predicted sums, adding 100 mm to each and bounding the factor to [0.5, 1.5]. Require 30 paired V days in the meteorological season and bin, otherwise use that site's all-season bin with the same minimum, then unity. A zero predictor stays zero. Exclude local 1996-01-01 and 2021-12-31 because the UTC hourly cache only partially covers their outer PRISM days. The eligible training set contains 1,585,312 V dates before removing zero predictors. These are fixed development choices.

## Decision

**Use P8 as the leading daily reconstruction candidate where PRISM covers the station. Retain P7 as the fallback.** Preserve observed amounts and cumulative constraints. P8 halved mean absolute error on the 60,685 V daily labels in the contiguous US and reduced error at [504 of 508 sites](artifacts/stations.csv). P9 and P10 helped when the priority was avoiding missed rain, but blending back the neighboring station estimate increased false alarms and amount errors. P10's calibration provided little additional benefit. No change to production or reserved scoring.

The grid may include the original observations hidden by the fixture. That is useful in retrospective reconstruction when the station archive is incomplete but an observation reached PRISM. During an instrument failure the observation may be absent from both. The measured improvement cannot establish the size of the gain during genuine outages. Even holding out additional stations or years in our code leaves upstream inclusion possible. Seek a comparison with known station omissions or reference gauges outside the input network before claiming independent predictive skill.

### Daily amounts and occurrence

The [primary results](artifacts/overall.csv) cover continental stations only. Bias is prediction minus observation. All errors below are in mm except the critical success index and counts. Evaluate the 46,761 estimated daily labels separately.

| Metric | P7 | P8 | P9 | P10 |
| --- | ---: | ---: | ---: | ---: |
| MAE | 1.613 | 0.798 | 0.916 | 0.910 |
| Equal-site MAE | 1.611 | 0.807 | 0.923 | 0.917 |
| RMSE | 3.269 | 1.917 | 2.005 | 1.999 |
| Bias | −0.133 | −0.041 | −0.063 | −0.063 |
| Critical success index at 0.254 mm | 0.609 | 0.776 | 0.734 | 0.731 |
| Missed wet days | 3,807 | 548 | 402 | 396 |
| False wet days | 9,530 | 6,402 | 8,361 | 8,520 |
| MAE for days ≥25 mm | 8.858 | 5.204 | 5.471 | 5.497 |
| MAE for estimated labels | 1.004 | 0.488 | 0.577 | 0.577 |

* P8 reduced bias from −5.02 to −1.98 mm on [1,369 days with at least 25 mm](artifacts/amounts.csv). At the primary threshold it [missed nine of 6,788 days with at least 10 mm](artifacts/misses.csv), versus 66 for P7. P10 missed six. At the [2.54 mm reporting increment](artifacts/resolution.csv), P8 still had the highest critical success index (0.680).
* P8 daily MAE was [0.802, 0.803 and 0.796 mm](artifacts/by-task.csv) for 3-, 7- and 30-day gaps. On [88 complete V 30-day outages](artifacts/complete-outages.csv) the mean absolute error in the largest daily amount fell from 5.39 to 2.61 mm. Total core amount error fell from 3.15 to 1.55 mm. The same budget also covers guard days, so the core total can differ. P8 still averaged 3.52 extra wet days in those blocks at 0.254 mm.
* At the [1,133 V dates without reporting peers](artifacts/peers.csv) P8 lowered MAE from 2.262 to 0.954 mm. On 7,748 days when the peer-based P2 estimate was wet and P8 was dry, the target was wet on 338 days. On 4,826 P8-wet and P2-dry days, the target was wet on 2,896. These [disagreements](artifacts/disagreement.csv) compare final budget-adjusted estimates. Nine positive-budget outages had zero aligned PRISM mass and used P7. Six of them included V labels.
* All 26 Alaska sites reproduced P7 exactly. Across [all 534 development sites](artifacts/domain.csv), including Alaska, P8 reduced daily MAE from 1.623 to 0.825 mm. The Alaska-only result stayed at 2.053 mm.

### Hourly quality

P8 reduced cumulative gauge MAE from 7.201 to 6.282 mm across 4,390,321 V states. Short and midnight gaps had slightly higher gauge errors than P7. Daily controls were conserved within 1e−7 mm on all 116,772 controlled days. P9 and P10 reproduced P7 on those days by design.

Porter Canyon is the only direct hourly site. Over [8,639 direct hours](artifacts/overall.csv), P8 changed MAE from 0.1656 to 0.1651 mm and RMSE from 0.801 to 0.805 mm. On [108 complete days wet in both records](artifacts/timing.csv), hourly peak amount MAE fell from 1.636 to 1.581 mm and precipitation-weighted center error fell from 3.68 to 3.51 hours. The center is distinct from the time of the peak. On [87 complete days without visible totals](artifacts/direct.csv), hourly MAE fell from 0.0528 to 0.0505 mm.

PRISM controls daily mass. ERA5 determines how P8 distributes it. Across the 107,446 continental outage days, P8 produced [199 days with an hourly peak above 10 mm](artifacts/predicted-peaks.csv), versus 112 for P7. These counts describe predictions. They cannot validate subdaily extremes. Retain the uncertainty in storm timing and peak rates.

## Data and replay

Run `bash research/ghcn-rs/snotel/prism.sh` from the repository root with the [P7 prerequisites](../20261229-snotel-p7/package.md), curl and jq. The [replay](../../../research/ghcn-rs/snotel/prism.sh) builds missing dependencies and verifies source, grid and forecast hashes. The initial [acquisition](../../../research/ghcn-rs/snotel/prism-fetch.sh) took 184 seconds for 11 serial batches. A warm replay with ten Rust workers took 5.19 seconds, including 1.38 seconds of preflight and export, 1.15 of prediction and 1.98 of scoring.

The [PRISM Climate Group, Oregon State University](https://prism.oregonstate.edu/explorer/bulk.php) supplied AN91d stable 800 m precipitation in mm with interpolation disabled, retrieved 2026-12-29 UTC. The [dataset documentation](https://prism.oregonstate.edu/documents/PRISM_datasets.pdf) describes station inputs and the noon boundary. The [packer](../../../research/ghcn-rs/snotel/prism-pack.sql) validated coordinates to returned precision, unique labels, seven leap days per site and all 4,824,984 values. [`precip.parquet`](artifacts/cache.sha256) and its JSON receipt with the response headers and source hashes remain in the ignored `raw/prism` directory. Temporary CSV responses were discarded after the Parquet round trip. A changed upstream extract or serialization fails the frozen replay.

The continental station day starts at 08 UTC. The [implementation](../../../research/ghcn-rs/snotel/src/prism.rs) takes the last four hourly allocations from the PRISM day ending that morning and the first twenty from the next one. A dry ERA5 grid day gives uniform fractions. With a positive visible control and zero aligned PRISM signal, P8 uses local-day ERA5, then uniform weights if necessary. All three methods preserve each available guarded budget. P10's [correction counts](artifacts/calibration.csv) report the number of seasonal cells using each source and the positive grid dates in those cells.

## Verification

EXECUTED-COMPLETE on 2026-12-29. The independent reviewer `continuity_review` checked the working tree against `05e3de9`. Final SHA-256 prefixes were `f16871f01472` for PRISM, `dc147b8d72aa` for the shared experiment, `b06ec7c751c9` for the baseline driver and `5dd4275f8ce2` for the scorer. The reviewer found that rounding at 2.54, 10 and 25 mm could change P10 calibration bins. A 1e−8 mm cutoff tolerance and regression tests corrected this. All predictions and scores were regenerated. P8 and P9 were unchanged. Re-review matched all 8,128 calibration cells and all 107,446 continental outage-day estimates within 2.6e−9 mm. The independent check also verified the Alaska fallback, station comparisons, occurrence, disagreement and peak diagnostics. No remaining blocker.

All [58 prediction hashes](artifacts/predictions.sha256) were fixed before opening the development key for scoring. All 18 reports reproduced. Earlier P0–P7 replays passed. Formatting, Clippy with warnings denied and tests passed in the standalone SNOTEL crate (20 tests), parent research crate and workspace. No reserved labels were inspected.
