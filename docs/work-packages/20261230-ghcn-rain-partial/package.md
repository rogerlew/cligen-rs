# Partial-day precipitation conditioned on visible reports

IN PROGRESS · feat/ghcn at 9a440078 · 2026-12-30

## Question and test boundary

Can known rain before, after and elsewhere on the affected day improve a missing run without daily totals? Keep the [earlier fallback](../20261230-ghcn-rain-confirm/package.md) and production unchanged. No access to legacy reserved answers, no new weather downloads. Use the original 698 stations and their masked station inputs, ERA5 and disjoint development gauges. Split evenly by station within USC and USW using a tagged SHA-256 ordering. Use the earlier 1-, 6- and 12-hour partial blocks at 349 development stations. For the other 349 stations hide **fresh** blocks exclusively on dates untouched by the earlier masks. Leave all earlier outages unavailable. Never open previous answers at these validation stations. This is independent model selection for these new candidates. The sites contributed to the preceding study of the baselines.

Use fixed local standard dates inside the prior accepted spans, 29,737,056 hourly slots, leap dates included, original interval-start alignment. Every new test interval stays within the record. Rotate within-day 1, 6 and 12 hour masks and 6 and 12 hour masks across local midnight. Select by calendar alone. Treat missing context as missing. Require every answer in the intended block for primary scores and every original hour on a touched date for completed-day statistics. Score midnight blocks once across both dates and evaluate each completed date separately. Preserve direct observations. Pin support before fits. Keep independently stored answers inaccessible to fitting.

## Frozen experiment

Compare raw ERA5 and the existing F4 gauge blend with local historical analogues. C0 uses forcing only. C1 adds adjacent reports, C2 also compares the visible portions of affected dates. C3 applies a short decaying correction from both boundaries directly to ERA5. C4 equally blends C2 and raw ERA5. Fit only on visible data within the same site. All models use matching outages and must be finite and nonnegative.

For selection use the mean of candidate-to-ERA5 absolute error ratios for missing hours, block depth and the completed daily peak. Weight each network and each within-day duration equally. Report the leading observation-conditioned method and freeze it before validation. Show bias, wet occurrence, the observed-heavy subset and the largest hidden rate separately. Check paired changes by resampling stations. Do not promote on lower average error alone if water balance, false rain or peak recovery suffers. Avoid any per-event routing on withheld values.

## Preflight

Development has 14,917,320 slots, 10,500,717 visible hours and 743,394 held answers across 124,487 intended blocks, 116,641 complete. Validation has 14,819,736 slots, 9,150,230 visible and 1,264,630 new answers across 181,610 intended blocks, 169,430 complete. Unknown hours stay missing. Pair consecutive previously unmasked dates greedily, skipping dates with a previous mask. Cycle the five validation cases by station and pair index. The schedule uses no rain amount.

Use 24 nearest fully observed windows from other days at the same local hour and length, with the same midnight geometry. Require visible day coverage and both boundary hours for each training example. Use log-transformed hourly and accumulated forcing, then adjacent and remaining-day observations for C1 and C2. Apply no event selector based on truth. At a boundary with missing context omit the unavailable feature. Fall back to ERA5 if fewer than 24 analogues qualify. Report sparse evidence and bias separately.

## Development decision before validation

Freeze **C2**. Its normalized score is 0.815226 across the six within-day network × duration groups, ahead of C1 at 0.827661. The pooled development depth bias of −11.64% already cautions against deployment. Evaluate the frozen set once, with C2 the only selected candidate. For each network and midnight status, compare station-average MAEs with F0, F4, C0 and C1 using a paired station bootstrap. Report the pooled diagnostics separately. Define heavy as a hidden observed maximum above 10 mm/h and wet as positive block depth. A wet boundary requires at least one positive adjacent report. Both adjacent reports must be present zeros for a dry boundary. Only complete blocks contribute, including for daily statistics.

## Supplemental midnight check, after the primary run

All 72,652 intended midnight gaps fell back to F0 for C0–C2 in the original validation. The schedule consumed every intact pair of days. Keep those results. Repeat the same 6 and 12 hour midnight targets alone, leaving the within-day test dates in their previously visible state. Do not change the candidates, touch earlier masks, score those restored dates or pool these results into the primary test. Compare the paired midnight targets against the original identities and observed totals. This diagnostic is exploratory. Also break down missing volume by observed intensity to distinguish lost heavy rain from excess light rain.
