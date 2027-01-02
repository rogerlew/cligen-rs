# Independent SNOTEL solar validation

Start at `b8472ce7` on `feat/ghcn`. Freeze the [development](../20261229-snotel-solar/package.md) L3 and L5 equations and compare each directly to L0. Keep the nominal archive read-only. No new candidate, threshold search or shifts by station. Commit forecast, answer and input digests, the split, code and decision before joining either forecast to the answers.

## Independent targets

Use the 693-site S8 roster. Restrict both interpretations to identical physical readings inside the actual air and radiation records. AWDB `period − 87649` is the nominal hour start since 1980. The alternative starts one hour later at the recorded stamp. Retain hours fitting both. Preflight 289 source files, 5,249,825 screened hours, 71 clipped right-edge readings and 111 measured sites. Check the screen by station, calendar ends and leap day. Match the ERA5 flux ending at the next UTC hour on each fixed local clock. No inference of completeness by month or year.

Use five disjoint sets of target hours. Keep 2019–21 out of targets, including the pilot. The early fold uses reserved SRADV stations through 2018. For 2022–25 split SRADV into reserved stations and development stations with prior radiation. Split SWINV into reserved stations and newly instrumented development air stations. The roster and availability have been screened. No target flux from these folds selected L3, L5 or the timing hypothesis.

Draw blocks once with the development sampler and eligible dates only. Include partial days with six or more accepted hours. Shift the blocks and all context together for the second run. Remove targets and grades everywhere simultaneously. L3 is retrospective and uses local visible observations on both sides, including within the target years. L5 uses no target history. Predict from its air window, grid, coordinates, clock and other stations only. Verify exact L5 agreement when dropping the target from the donor set entirely. Both methods use only the 36 development radiation sites as potential peers, excluding self, same cell and distances outside 25–500 km. Fit L5 regional calibration bins on visible pre-2022 readings only. Concurrent peer readings remain eligible. Keep the original fault rules for visible context. No exclusions based on held flux or flags in the primary score.

## Decision

Require complete predictions and paired verified observations in all five folds. For each physical reading use the union of the clocks' positive 15-day, same-hour ERA5 envelopes as the common daylight sample. For each fold and clock compare L3 and L5 independently with same-clock ERA5. Require strictly lower station-mean MAE and station-mean RMSE before rounding. Average the within-station metrics equally. An unrestricted recommendation for a model and clock requires all five passes. Report narrower support by element and fold.

Compare clocks directly for each of L0, L3 and L5 within fold, using both all verified and common daylight hours. Recommend one clock for an element only if it improves both errors over the other for both L3 and L5 on both samples in every fold for that element. Otherwise report mixed or tied results. L0 is a clock diagnostic. These comparisons measure predictive skill and cannot certify instrument timestamp semantics. Keep original measurements and do not change the published clock here.

Report pooled error, bias, station wins, warnings, region, duration, peer availability, readings ≥800 W/m² and energy over identical 24-reading blocks. The latter are common nominal days, not necessarily midnight-to-midnight under the later clock.
