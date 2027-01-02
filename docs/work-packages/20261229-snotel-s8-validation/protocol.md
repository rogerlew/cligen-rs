# S8 independent temperature validation

Freeze the [S8 development policy](../20261229-snotel-s8/protocol.md) at `8920388`. No threshold selection or exclusions based on errors. Commit this design, source, mask and forecast digests and support counts before the only aggregate score. Do not open prior validation answers.

## Transfer and replication

Start from the pre-existing 934-site screen. Exclude all 652 prior sites for the transfer panel. Screen hourly temperature alone using the joint screen's hourly-era rule. Use the span between the first and last years since 1996 with ≥90% accepted calendar hours, clipped to actual temperature support. Require ≥87,660 accepted hours, ≥90% coverage, no outage over 90 days and ≤5% of the span in outages ≥30 days. This selects 41 new sites across ten states. Include every one. Availability screening is retrospective.

Report five folds separately. **New station** (through 2018) and **new joint** (2022–2025) use only the 41 new sites. **Time** uses 2022–2025 at the original development stations. **Repeat station** and **repeat joint** use the earlier 118 reserved sites through 2018 and in 2022–2025. The repeat folds are replications on new dates at previously assessed sites. Omit 2019–2021 as in v1. Keep all v1 validation holes masked, including partial days, and exclude any overlap by local date. No development target falls in these station-period combinations.

Use the v1 availability-only sampler with the salt `sntl-temp-v2`. For each eligible station-year try one multiday gap (3, 7 or 30 days), a 24-hour gap and isolated gaps of 1, 2, 5, 12 and 23 hours on distinct complete days with visible anchors. Mask all targets and quality codes simultaneously. Use the original 534 development sites as the only possible donors. Apply the [S7 calibration cutoff](../20261229-snotel-temperature-validation/protocol.md) to every path including S8. Use visible pre-2022 history at the target, contemporary eligible peer observations and retrospective endpoints. No extrapolation.

## Decision

Use the S7 validation criteria without relaxing them. For each fold require complete forecast coverage, strictly lower equal-station mean daily extrema MAE versus S4, and pooled hourly MAE at most 0.05 °C higher than S4. Use unrounded results on verified hours (V) and complete all-V hidden days. Within each station average the absolute errors of sampled Tmin and Tmax equally over days. Report each of the five decisions. Require all five to pass for an unqualified recommendation. Missing primary support cannot pass. Show C and E separately and separate mixed-grade days. Compare S8 against S7 on ordered estimated-control dates, including rejections. Report errors over 10 °C, new and resolved crossings by grade, freeze crossings, widths and regions. Check fallback parity and the loss of native controls separately. No model changes after scoring.

New sites were outside all earlier temperature models. The time and repeat tests have fresh targets but share context with prior research. None establishes independence from reuse of observations in daily products, confirms that estimated extrema survive sensor failures, or measures cold-start performance.
