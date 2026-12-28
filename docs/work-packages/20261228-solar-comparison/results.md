# Daily solar comparison with WEPPCLIFF 2.1.1

**Only the seven-station MICE diagnostic passed.** No full-panel
comparison passed, and no PHIGI score was obtained. The measured subset
contains five Alaska stations, Hilo in Hawaii and Darrington in Washington.
It was specified after the full-batch failures, before either subgroup
was scored. These 239 station-days are 24% of the 1,008 eligible
development cases. The result cannot establish a winner across the
original 27 sites or the independent validation cohort.

## Accepted comparison

[Daily totals](artifacts/other-counts.csv) use 24 accepted hidden
hours per local standard date in 2019–2021. Weight each station-day
equally. Bias is prediction minus observation. All errors are in
MJ/m² per day.

| System | MAE | RMSE | Bias | Batch time |
|---|---:|---:|---:|---:|
| [Rust S2](artifacts/other.json) | 2.323 | 3.711 | −0.541 | 0.029 s |
| [WEPPCLIFF MICE](artifacts/receipts/1fabbb93-3653-4c22-ae6b-8638db0c9de6.json) | 6.266 | 8.403 | +0.518 | 5.970 s |

S2 had 62.9% lower MAE and 55.8% lower RMSE. Absolute bias was slightly
smaller for MICE. The models had different information. S2 could use
hourly ERA5 radiation and visible station hours from incomplete days.
The external bundle contained only complete visible daily solar totals,
site metadata and ERA5 temperature extrema, mean dew point, wind and
rain. No ERA5 solar was supplied to the external methods. The result
cannot separate the effects of predictor access and method.

The [Rust timing](artifacts/other-timing.txt) is the median of five
seven-worker trials after warm-up. It includes sandbox launch, hourly
S0–S2 calculation, daily aggregation and Parquet writes. The timing
build reproduced all 239 S2 totals within 1e-10 MJ/m². The
[MICE timing](artifacts/receipts/1fabbb93-3653-4c22-ae6b-8638db0c9de6.timing.json)
is one batch of seven isolated station processes, including launch and
format conversion. Median station time was 5.885 s and p95 was 5.969 s.
Scoring took 0.244 s separately. Both exclude provisioning and staging.
The observations measure these specific workflows on the M4.

## Full-panel outcome

For all 1,008 days the [native S2 score](artifacts/native.json) was
1.718 MAE, 2.732 RMSE and −0.003 bias. The [full Rust batch](artifacts/native-timing.txt)
took a median 0.052 s with ten workers. There is no accepted external
score at that coverage. Never compare the seven-site MICE result with
this number.

| MICE attempts in order | Sites | Seconds | Outcome |
|---|---:|---:|---|
| [First](artifacts/receipts/71e34583-c8bb-4bc5-9a42-20bc589f3392.json) | 27 | 14.959 | Failed before scoring |
| [Second](artifacts/receipts/526d1347-443e-472a-be3a-c52faf0c26be.json) | 27 | 22.735 | Output rejected at scoring |
| [Classified retry](artifacts/receipts/7a3b2bba-a47f-44fa-8e78-f7bd7e5c958e.json) | 27 | 21.299 | Visible agreement failed |
| [Interior inputs](artifacts/receipts/ac77271c-9735-4aa3-be18-561a37312e9d.json) | 27 | 20.899 | Visible agreement failed |
| [Fresh synthetic check and invocation](artifacts/receipts/65360a18-96e2-44f6-b560-1eddf4f43450.json) | 27 | 13.445 | Failed before scoring |
| [Continental group outside Darrington](artifacts/receipts/9c65c86b-7f08-4715-8a4a-2a315a1244f1.json) | 20 | 14.441 | Visible agreement failed |
| [Other stations](artifacts/receipts/1fabbb93-3653-4c22-ae6b-8638db0c9de6.json) | 7 | 5.970 | Accepted |

The visible check requires at least 98% agreement within 0.1 MJ/m²
at every site. The failure code cannot identify the station or cause.
The supplemental input check withheld another 1,795 visible daily totals.
It kept the same targets and acceptance rules. Four separate PHIGI
synthetic attempts failed before a real run could be registered.
No timing or relative skill claim applies to those attempts.

## Verification

Fresh isolated agents ran each preflight and each registered batch.
The scorer authenticated the one successful aggregate. All seven
[request and receipt records](artifacts/receipts) retain their input
and scorer identities. The public verifier checks consistency after
disposal of the one-use keys. It cannot reconstruct private predictions
or reauthenticate the original handoff.

Reviewer review_solar_gate checked case construction, clocks, units,
scoring and gate checks against 25ec26d. The first scorer failure
had an ambiguous code. The classified scorer distinguishes visible
agreement without releasing any private values. The original floating
point tolerance remains fixed, including binary rounding at the exact
boundary. Fixture digests were verified separately. The reviewer
confirmed that the two cohorts partition the manifest, that their
pooled S2 scores reproduce the full result and that only one of
seven receipts released metrics. No blocking findings remained.

[Offline replay](../../../research/ghcn-rs/README.md#daily-solar-comparison)
reproduced the native and subgroup forecasts, masks, keys and scores.
Synthetic checks exercised valid and invalid receipts, authentication,
dates and numeric bounds. Root and research workspace formatting,
Clippy with warnings denied and tests passed.
