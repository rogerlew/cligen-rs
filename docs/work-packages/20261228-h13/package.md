# H13 humidity transition test

Freeze the recommendation from [H12](../20261228-h12/results.md) at
base `0dfdc75`. Keep H9 on PRISM. Without PRISM, interpolate the two
resolved dew points at the common T13 air estimate. Within a bracketed
gap use H9 through distance three hours from the nearest visible
moisture anchor, then taper its weight to zero at seven hours. For
u = clamp((distance − 3) / 4, 0, 1) use 1 − 3u² + 2u³. This preserves
H12 on all bracketed runs up to six hours and reaches pure H6 beyond
the six-hour boundary region. Keep H6 on unbracketed gaps. Resolve the
state once more to preserve direct observations and derive consistent
RH and vapor pressure. No smoothing of observations or independent
mixing of derived fields. Use no test block lengths during inference.

## Before selection

Use the Gregorian UTC window [2003-01-01 08Z, 2006-01-01 08Z), 26,304
hours including 2004-02-29. Retain the H12 support, masking, neighbor,
time zone, air forecast and complete-day rules. Keep the original 64
temperature validation and regional development targets excluded. Give
first priority to unused continental test sites, then fill up to 48 with
previously tested stations on these new dates. Use up to 16 supplemental
Alaska and Hawaii development sites. Within each priority sort by SHA-256
of station ID. Report first-time targets separately from returning sites.
Keep targets out of the donor pool. Do not replace sites after selection.

The primary endpoint is equal-station hourly RH MAE versus H12 on the
first-time continental targets with PRISM fully withheld. Require a
negative point difference and the upper 95% paired station bootstrap
limit below zero for strong support. Compare H11 and the other controls
on the same masks. Check Td, daily means, saturation and gap position.
For continuity, measure error of the signed hourly change at consecutive
hidden pairs where H13's H9 weight changes inside a bracketed run.
Report MAE and the 95th percentile of absolute changes versus observed,
plus hourly change error at the outer observed boundaries. Require no
increase in RH change MAE versus H12 at the blend transitions for a
positive continuity finding. Report the same checks for Td. Measure
overall accuracy and continuity separately. Use 10,000 bootstrap draws
of paired stations, SHA-256 counters seeded 20261228. All other analyses
are descriptive.

Freeze membership, implementation and sandboxed forecasts in Git before
projecting any selected answers. No re-tuning, external comparison,
production defaults or changes to the temperature or storm estimates.
Retire these windows afterwards. Published grids can contain target data.

## Pre-score record

The independent reviewer asked which continuity estimate would decide
the result. Use the same primary group and equal weighting of stations
as for the level error. Compare H13 and H12 on consecutive hidden
same-channel hours with different H9 weights in the same bracketed run.
An outer pair includes a visible report of that channel at the adjacent
anchor. Omit censored runs from both continuity comparisons. Pool pairs
for the observed and predicted absolute-change percentiles. Compare
saturation by the fraction of misclassified RH ≥99% hours.

The calendar preflight caught a substitution that rewrote part of the
start hour. We corrected it and repeated selection before accessing
answers. Two returning stations changed. UTC hour indices are 201632
through 227935 inclusive from 1980-01-01. The script verifies both
endpoints and leap day. Each target spans the window with at least 85%
visible air and RH. Eligibility uses actual masks over the full window,
with no month or year completeness assumption. Daily scores require
24 reports including restored hidden references and use fixed standard
time. The [audit](artifacts/audit.csv) includes 70,148 blocked hours
per variable. Only observed hidden RH and Td enter scoring.

| Channel | Visible | Hidden | Natural gaps |
|---|---:|---:|---:|
| Air | 1,582,527 | 70,055 | 30,874 |
| RH | 1,584,658 | 70,008 | 28,790 |
| Td | 1,581,093 | 69,972 | 32,391 |

Among 113 eligible continental test stations, all 18 first-time targets
contribute 19,548 RH and 19,534 Td hours. The 30 returning sites add
32,930 and 32,911. No continental target served as a prior donor. The
13 Alaska and three Hawaii sites return from development, 14 as prior
donors. No remaining outside test site has both air and RH. Use 464
links to 339 distinct development donors. All 403 locations have
valid terrain. As in H12, acquire masked GHCNh air, RH and Td,
ERA5 air and Td plus target precipitation, and continental PRISM
daily extrema and mean Td. Withhold all PRISM channels in the outage
arm. Keep grids, forecasts and individual observations locally.

Independent reviewer `humidity_review` checked the pre-score changes
against `0dfdc75`, including selection, the transition rule and signed
changes. The weighting clarification above resolves the review comment.
The synthetic constant-label test assigns H6 a one-unit error and H9
zero. It checks zero H13 error at outer boundaries, the expected
transition change distribution, and the direction of the level contrast.

One- and ten-worker forecasts were byte-identical. The blind SQL
audit confirmed 819,440 policy rows with zero mismatches, including
204,860 H13 states of which 8,710 used intermediate weights. The
full scoring pipeline also passed with constant synthetic labels
on the frozen predictions. See [routes](artifacts/routes.csv) for
H10–H12 branch numbers and H13 weights.
