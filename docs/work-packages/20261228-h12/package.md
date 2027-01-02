# H12 test of humidity gap duration

Base `150459e`. The H10 and H11 results both favor H9 at one and six
hours without PRISM. Gains at longer widths vary by region and period.
Test one rule. Keep H9 where PRISM is available. Else use H9 only on
a complete, bracketed interval of at most six consecutive missing
moisture anchors. Otherwise use H6. Six hours is the existing boundary
adjustment horizon. No threshold search or tuning on validation errors.

A visible anchor is a physically usable station Td or a dew point
derived from visible T and positive RH by the existing conversion.
Compute duration from the masked series only. A run at a window edge
is censored. Route all components together. Preserve observations and
do not output beyond support. Use the unchanged T14/T13 air policy.
Test H6, H9, H10 and H11 on the same inputs.

## Before selection and scoring

Use Gregorian UTC [2007-01-01 08Z,2010-01-01 08Z), 26,304 hours including
2008-02-29. Use the [H11](../20261228-h11/package.md) support, gap, daily
completeness, split and neighbor rules. Choose up to 48 continental
test stations by SHA-256 of station ID after excluding all prior H10,
H11, temperature validation and regional targets. Supplement with up
to 16 Alaska and Hawaii development stations excluding regional targets,
prioritizing previously untargeted sites, then the same hash. Report
prior exposure. No replacements after scoring. Never use a target as
a donor. Use the original national masks. Score every eligible hidden
RH and supported Td key. Never supply nominal mask width to the model.

Primary endpoint is equal-station hourly RH MAE on all hidden RH hours
of fresh continental sites with PRISM withheld, H12 minus H10. A negative
difference means point improvement. Require the 95% paired station
bootstrap upper limit below zero for strong evidence. Compare H11 on
the same hours before recommending a replacement. Report both daily
means, hourly Td, saturation, nominal widths, actual run lengths and
distance to a visible endpoint. Check both coverage regimes and the
supplemental region separately. Use 10,000 station resamples with SHA-256
counters seeded 20261228. Retire these windows after projection.

Run the masked predictors in the macOS sandbox, reconcile preflight,
routing and forecast hashes, review independently and commit the lock
before reading selected RH and Td answers. No external comparator,
production switch or change to temperature and storm methods. Published
ERA5 and PRISM products may incorporate withheld observations.

## Blind record

Of 66 eligible unconsumed continental targets, take 48 in SHA-256 order.
They have no prior donor overlap in the checked networks. The supplemental
16 of 19 sites are 14 Alaska and two Hawaii development stations, all
previous targets on disjoint dates and 14 prior donors. There are 463
links to 345 distinct development donors. Current targets are excluded
as donors. See [membership](artifacts/cohorts.csv) and [support](artifacts/audit.csv).

The 26,304 hourly positions at each station give 77,317 masked hours,
77,071 hidden RH reports and 77,068 hidden Td reports. All 64 stations
have Td support. The primary continental group contributes 58,032 RH
and 58,027 Td measurements. Use 2024 3DEP terrain and the [H11 weather
procedure](../20261228-h11/package.md) with 882 Copernicus ERA5 hourly
series from Open-Meteo and 52,656 PRISM AN91d keys per daily field.
The standard offsets from geo-tz 8.1.11 were checked each January.
Preserve the UTC window and the one-hour offset of rainfall totals.

The [independent routing audit](artifacts/routes.csv) reconstructs runs
in SQL from the masked station data and checks every field of 194,918
H12 states in the two grid scenarios. H10 and H11 undergo the same
checks. With all PRISM inputs removed, H12 assigns 3,365 continental
RH hours and 1,104 supplemental RH hours with truth to H9. For the rest
it selects H6. If an observed moisture anchor is available the original
conversion rules take precedence. The predictor never sees the nominal
block width. Count a long-gap edge when the nearest visible anchor is
one to six hours away and distinguish window-censored runs.

The [natural gap study](artifacts/natural.csv) uses RH missingness
metadata alone and counts hours within this window. A missing RH report
can still have a visible Td. Do not infer imputation errors or a
deployment-weighted score by substituting these frequencies.

Reviewer `humidity_review` checked the design against `150459e`, including
all anchor masks through length 14, station and donor separation, time
alignment, and scoring. The synthetic trial checked the direction and
magnitude of the short-gap contrast. Projection through 64 synthetic
station files passed with the frozen real forecasts and synthetic
answers. The pre-score lock covers the generated Rust bindings, input
hashes, forecast hashes and scoring protocol.
The reviewer also verified all 21 protocol digests, 584,754 routing
checks and the cross-arm forecast receipts. No pre-score blockers.
