# Partial-day precipitation conditioned on visible reports

IN PROGRESS · feat/ghcn at 9a440078 · 2026-12-30

## Question and test boundary

Can known rain before, after and elsewhere on the affected day improve a missing run without daily totals? Keep the [earlier fallback](../20261230-ghcn-rain-confirm/package.md) and production unchanged. No access to legacy reserved answers, no new weather downloads. Use the original 698 stations and their masked station inputs, ERA5 and disjoint development gauges. Split evenly by station within USC and USW using a tagged SHA-256 ordering. Use the earlier 1-, 6- and 12-hour partial blocks at 349 development stations. For the other 349 stations hide **fresh** blocks exclusively on dates untouched by the earlier masks. Leave all earlier outages unavailable. Never open previous answers at these validation stations. This is independent model selection for these new candidates. The sites contributed to the preceding study of the baselines.

Use fixed local standard dates inside the prior accepted spans, 29,737,056 hourly slots, leap dates included, original interval-start alignment. Every new test interval stays within the record. Rotate within-day 1, 6 and 12 hour masks and 6 and 12 hour masks across local midnight. Select by calendar alone. Treat missing context as missing. Require every answer in the intended block for primary scores and every original hour on a touched date for completed-day statistics. Score midnight blocks once across both dates and evaluate each completed date separately. Preserve direct observations. Pin support before fits. Keep independently stored answers inaccessible to fitting.

## Frozen experiment

Compare raw ERA5 and the existing F4 gauge blend with local historical analogues. C0 uses forcing only. C1 adds adjacent reports, C2 also compares the visible portions of affected dates. C3 applies a short decaying correction from both boundaries directly to ERA5. C4 equally blends C2 and raw ERA5. Fit only on visible data within the same site. All models use matching outages and must be finite and nonnegative.

For selection use the mean of candidate-to-ERA5 absolute error ratios for missing hours, block depth and the completed daily peak. Weight each network and each within-day duration equally. Report the leading observation-conditioned method and freeze it before validation. Show bias, wet occurrence, the observed-heavy subset and the largest hidden rate separately. Check paired changes by resampling stations. Do not promote on lower average error alone if water balance, false rain or peak recovery suffers. Avoid any per-event routing on withheld values.
