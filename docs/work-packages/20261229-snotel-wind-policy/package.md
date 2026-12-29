# Wind at newly instrumented SNOTEL stations

**The next build can use N7 at exactly zero or six prior observed vectors. The existing wind database stays unchanged.** None of the 524,270 missing speeds inside paired station records met the full rule. The [natural gap inventory](../20261229-snotel-wind-hybrid/artifacts/opportunity.csv) found six joint hours with one to five earlier vectors and another 30 with seven to 23. Those intermediate counts were outside the two passing tests.

## How the builder chooses

For each speed gap, check the entire run. Both channels must be missing throughout, inside both channel records, with an observed vector immediately before and after the run. A reported calm speed supplies a vector even without a bearing. Count usable AWDB vectors strictly before the left anchor. An earlier fill never counts. No history resets after an outage.

| Condition | Estimate |
|---|---|
| Joint gap with both anchors and exactly 0 or 6 earlier vectors | N7 for the gap |
| Other gaps within paired records | N2 with the existing retrospective calibration |
| No speed sensor | N4 speed, with local bearings and the circular bridge where a direction sensor exists |
| Neither sensor | N4 within the S8 air window |

The [Rust policy](../../../research/ghcn-rs/snotel/wind-policy.rs) uses the [tested hybrid](../20261229-snotel-wind-hybrid/package.md). It fits the local background from only the counted vectors. N4 contributes all the background at zero hours and 72/78 at six. Apply the same blend at the anchors before the 12-hour residual adjustment. N7 reads no later target observations beyond the right anchor. Keep calm direction undefined. The new database exposes `startup_prior` and method 7 on each emitted N7 channel.

The measured benefit came from simulated scarcity at established stations. Actual startup accuracy remains unknown. At six hours N7 was weaker than N2 without a reporting peer. Strong winds remain underestimated. No new holdout scores were used here.

## Replay and checks

Run the [builder](../../../research/ghcn-rs/snotel/wind-policy.sh) with the original S8, AWDB, station screen and wind grid caches. The default discards the temporary database. An optional new filename retains a reviewed copy. An existing destination is rejected. The [internal stage](../../../research/ghcn-rs/snotel/wind-policy-stage.sh) also accepts separately preflighted station panels under the [S8 input contract](../../specifications/SPEC-SNOTEL.md#wind-policy-for-subsequent-s8-builds). Run the appropriate source and warning audits for each new panel. The outer replay pins the original snapshot.

```sh
bash research/ghcn-rs/snotel/wind-policy.sh
```

The [preflight](protocol.md) matched the S8 signature and development source and grid receipts. Use AWDB `period − 87649` for the local hour beginning, relative to 1980-01-01. The panel spans 1996–2021 within station support. Grades determine observed coverage. No calendar month or year counts as observed by default.

- [Full replay](artifacts/routes.csv) passed for 77 paired, six direction-only and 451 modeled sites. Source grades identified 6,803,369 recorded speeds and 7,800,060 recorded bearings. All 70,017,322 sample rows matched the v1 aggregate signature. All warning checks passed.
- [Independent comparison](artifacts/reviewed.csv) of the two read-only databases matched by station type. In DuckDB 2.0.1 group `reviewed_hours` by `kind` and compute `sum(hash(sid,t,id,local_time,speed,bearing,qs,qd,observed_speed,observed_bearing,direction,speed_method,bearing_method,u,v,review_flags,review_max_ms))`. Separately, the original file SHA-256 before and after was `af2bbdb85938d8b4b07321714b1d5b60d7a26733aec5228af1de25932bec5317`.
- [Synthetic gaps](artifacts/synthetic.csv) exercised the complete stage on 336 hours at seven artificial sites over 29 February and 1 March 2000 with a cached ERA5 cell. Both three-hour qualifying gaps emitted method 7. Five and 24 prior vectors stayed on N2. One surviving 360° bearing preserved the whole gap on the default route. Direction-only and sensorless controls passed. Rust tests covered every prior count through 24, calm, both support boundaries and a 72-hour peer comparison with later target observations perturbed.
- The full command took 34.52 s with four Rayon workers and one Polars thread, including compilation, synthetic checks and QC. The 534-site fill took 3.54 s and peaked at 754 MiB sampled RSS. The largest guarded process sampled 1,621 MiB.

## Verification and review

At `a3f1fb3c` the generated model, SNOTEL and GHCN research crates and root workspace passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. Including explicit example tests, 444 passed and 10 were ignored. No production crate changed.

`continuity_review` independently reviewed `beaec34f..a3f1fb3c` and found no blockers. The reviewer checked routing, arithmetic, the eight-vector stopping condition, channel bounds, method labels, signatures and synthetic coverage. We distinguish the logical row comparisons from the byte checksum and limit the natural replay claim to preservation.
