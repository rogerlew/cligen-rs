# Daily rainfall controls at reported observation times

**Use the reported clock to find additional daily totals. Validate a proportional correction before using it in station production.** The [larger native experiment](native.md) found that enforcing every extra total improved longer gaps and overfilled shorter ones. A partial adjustment reduced total-depth error at 252 of 268 newly covered stations and brought partial-gap volume bias from +22.2% to +3.1%.

## Operational baseline

The [original 48-site comparison](../20261230-ghcn-rain-combined/results.md) remains valid for its own 82,906 hours. WEPPCLIFF-Python MICE recovered 3.0% of measured precipitation with hourly MAE 0.1113 mm/h. Rust recovered 86.6% with MAE 0.1285 mm/h. None of those stations received an extra control, and all native variants reproduced the original D5 metrics. Those scores cannot measure the effect of reporting times.

We therefore selected a [second panel](artifacts/panel.csv) by station hash among sites receiving new controls. All 48 are USC stations. The [81,560 original hidden reports](artifacts/panel-reference.csv) include 6,709 wet hours and 13,008.9 mm of rain. O5 reached 61,086 hours with new controls. Selection used no answers or scores. Rust had access to additional station daily rainfall, nearby gauges and gridded precipitation. The external system received masked station rain, station metadata and ERA5 daily non-rain weather. Treat this as a system comparison.

The [first attempt](artifacts/receipts/368cea9f-e89d-48b8-a247-776ce4a0c013.json) returned `scoring_failed`. Its [53.948 s batch and 0.151 s scoring attempt](artifacts/receipts/368cea9f-e89d-48b8-a247-776ce4a0c013.timing.json) produced no usable score.

A fresh isolated runner completed the [validated retry](artifacts/receipts/c26ec7e9-1a40-4e4e-aa0c-9abd9ed67c22.json) on all 48 sites and 81,560 hours. The masked inputs, hidden answers, native estimates and scorer were identical across attempts.

## Matched results on the second panel

**WEPPCLIFF-Python MICE had the lowest hourly MAE and estimated 159.57 of the measured 13,008.9 mm.** O5 recovered the most rain but had the highest hourly RMSE. O7 gave up some volume recovery in exchange for the lowest RMSE. A zero estimate is competitive on MAE because 91.8% of these hours are dry. The released aggregate cannot explain the low MICE total or show how it varies across stations.

| Series | Hourly MAE (mm/h) | RMSE (mm/h) | Estimated mm | Volume recovered |
|---|---:|---:|---:|---:|
| WEPPCLIFF-Python 2.1.1 MICE | 0.15928 | 1.14396 | 160 | 1.23% |
| D5, existing controls | 0.17885 | 1.10096 | 10,341 | 79.50% |
| O5, frozen reported-clock candidate | 0.18029 | 1.24447 | 12,002 | 92.26% |
| O7, exploratory weighted adjustment | 0.17341 | 1.06890 | 10,788 | 82.93% |
| Zero rain | 0.15950 | 1.14445 | 0 | 0% |

[Matched comparison](artifacts/comparison.csv) · [Native hourly scores](artifacts/hourly.csv) · [Batch timing](artifacts/native-timing.csv) · [Methods](package.md)

The [eight-worker MICE batch](artifacts/receipts/c26ec7e9-1a40-4e4e-aa0c-9abd9ed67c22.timing.json) took 54.520 s plus 2.717 s for independent scoring. The eight-worker native batch took a median 1.182 s across three runs from cached inputs, including both fitting and the adjustment pass. All outputs matched the original files. Batch times exclude acquisition, staging and scoring. The two systems have different input and output costs. O5 was the registered native candidate. O7 was developed after examining native short-gap errors. Reusing this panel to describe O7 does not give independent confirmation.

The [gap analysis](native.md) separates the effect on measured rainfall from the effect on hourly timing. Keep existing aligned controls and C5/F4 for now. Validate O7 on independent station records with particular attention to one-hour gaps, wet-day frequency, incomplete outages and peak rates. No production grade or database changed.
