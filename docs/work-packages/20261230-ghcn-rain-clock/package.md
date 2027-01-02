# Time-of-day calibration for C5 precipitation gaps

EXECUTED-COMPLETE · feat/ghcn from 5cb64690 · 2026-12-30

## Frozen protocol

Does matching the local start hour improve [C5](../20261230-ghcn-rain-local/results.md) for outages spanning midnight, especially at USW stations, without shifting errors into the rest of the day? Test a continuous local clock effect. Midnight itself has no special role in the model.

Keep the same 349 sites and five-year windows. Use the complementary pairs of dates left out of the last masking schedule. No target date can have an earlier confirmation or local-calibration mask. Start with the previous **masked** local inputs so all earlier hidden reports stay unavailable, even for training. New target hours could have been visible to earlier fits. These are separate test dates at previously studied stations. Use no prior keys, reserved answers or daily totals. Preserve interval-start alignment, fixed local standard time, observed bounds and unchanged direct reports. Rotate 1, 6 and 12 hours within days and 6 and 12 hours across midnight, scoring only complete blocks and complete original dates within them.

Refit C3 and C5 on the same visible history as the new methods. Retain raw ERA5 F0 and calibrated gauge blend F4. Each calibration example is a fully visible sliding window of the same duration plus both bordering hours. Predict its depth using C3 with the two borders. Accumulate measured and predicted depth by local start hour.

- **C7 is primary.** Average the totals in five starting hours centered on the target using circular weights 1, 2, 3, 2, 1 divided by nine. Normalize by nine to keep the evidence on the scale of one start hour. This limits the weight given to overlapping examples.
- C8 matches the start hour exactly as a sensitivity check.
- For each, multiply C3 by (reported depth + 100 mm × C5 factor) / (predicted depth + 100 mm), clipped to 0.5–2. Keep the C5 factor if fewer than 90 windows or 20 wet windows contribute after weighting, or if the original C5 fit lacks support. The factor stays fixed throughout a gap. No timing shifts or wet/dry changes.

Primary comparison is the change from C5 to C7 in absolute pooled percent depth bias for **USW midnight crossings**. Use paired 2,000-draw station bootstrap intervals, preserving network counts. Report signed bias and intervals separately for within-day and crossing gaps in both networks. Check station water imbalance, hourly and gap depth errors, daily peaks, wet occurrence and hidden heavy peaks over 10 mm/h. Report results even if the preceding deficit does not repeat. Require evidence of a smaller shortfall without a material tradeoff elsewhere before changing the recommendation. No production changes.

## Preflight

Advance the previous calendar phase by one to select its unused pairs. Verified old masks at each site and no target date overlap. From 14,917,320 slots, 9,225,645 reports stay visible and 637,645 become answers. Of 91,421 intended gaps, 85,418 have complete answers, including 64,797 at USC sites and 20,621 at USW sites.

## Reproduction

Run `bash research/ghcn-rs/rain-clock/replay.sh` from the repository root after the [C5 local calibration replay](../20261230-ghcn-rain-local/package.md). It reuses the reviewed calendar, station and ERA5 kernels and block scorer from the preceding work. Only the original confirmation time and gap columns supply the pairing calendar. The [fixture builder](../../../research/ghcn-rs/rain-clock/fixture.rs) reads the last run's masked observations and verifies its schedule before advancing the phase. The [model](../../../research/ghcn-rs/rain-clock/model.rs) receives only the resulting masked reports, site and gap metadata, grid and donor panels. Data and per-site outputs remain in ignored `raw/`. [Aggregate results](results.md) are tracked.

The warm local replay took 8.65 s including builds and tests. Fitting and prediction took 1.27 s, scoring 1.16 s. SHA-256 checks reproduced ten summary tables and four intermediate CSVs. The root formatting and Clippy checks passed, as did 256 workspace tests with 10 ignored. The four research examples passed seven release tests, rustfmt and release Clippy with warnings denied. No production functions changed.

## Independent review and disposition

Reviewer `clock_c5_review` independently checked `5cb64690..c4ff4a6e` under the protocol frozen at `1946897a`. Clean review, no findings. The reviewer checked all 14,917,320 slots for target overlap and prior mask exposure, recalculated the aggregate scores, checked clock weighting and fallback and reproduced the primary estimate and interval by station resampling. Retain C5 as the research reference. Neither C7 nor C8 advances to production.
