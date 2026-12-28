# Validate the frozen temperature hybrid on new stations and dates

Base `7a0be20` on `feat/ghcn`. Separate confirmation package requested by
the operator. Scope is temperature only. No tuning, production change,
precipitation, external comparator or answer access by the predictor.

## Frozen design before inspecting cases

Apply T14 at contiguous U.S. sites and T13 at Alaska and Hawaii sites.
Use the [development methods](../20261228-ghcnh-imputation/artifacts/temperature-hybrid-plan.json)
unchanged. Compare T14 to T8 on the covered subset and T13 to T7 outside.
Also score T13 on all, T6 and T2 (grid-free) on all, T8 on covered.
Report the combined policy once per station. Use the untouched national
test masks only, independent of the 50-site selection and of all earlier
development targets and donors. Keep the rest sealed.

Use Gregorian UTC hour starts [2022-01-02 08Z, 2025-01-02 08Z), 26,304
hours including Feb 29, 2024. The first date leaves the last development
PRISM label behind. Require complete target support, >=85% visible,
at least one artificial block intersecting the window, valid U.S. state
and elevation, and a development temperature neighbor within 300 km.
Exclude test sites within 1 km of another temperature site in either split.
Use at most eight development-only masked temperature neighbors, nearest
first within 1–300 km with distinct sensors (>1 km between chosen donors).
Use the original static metadata, reject exact matching names in donor
selection and flag unresolved historical aliases. Deterministically take
up to 48 continental and 16 Alaska/Hawaii stations ordered by SHA-256
of station ID within each group. No replacements based on performance.
Keep all selected stations even if unscoreable and report failures.

Local dates use fixed winter offsets verified against zone rules.
No monthly or annual completeness filtering, aggregation or delivery.
Count complete local days with 24 distinct reference hours and a hidden
hour. Exclude natural gaps from truth. Retain all masked hours with truth
including those in day fragments. Never extrapolate. Fit station-local
statistics using only visible observations in the validation window.
No target trains any other target. This tests retrospective gap filling.

Primary measure is equal-station mean of daily Tmin and Tmax MAEs.
Require lower paired mean than the split-specific controls and no
increase in pooled hourly MAE to call a point improvement per subset.
Report paired station bootstrap 95% intervals (10,000 draws, fixed seed),
station wins, pooled hourly errors, fully hidden days, mask widths,
midnight changes, freeze and freeze-thaw disagreement and runtime.
Treat overlapping donor networks, spatial dependence, short cohorts and
unknown station contributions to PRISM and ERA5 as limits. Do not claim
independence from the input grids. T2 uses masked stations alone.

Only metadata, masked inputs and block boundaries are eligible for
preflight. Freeze models, inventory, case rules, code and predictions
before a separate scorer projects the selected test temperature answers.
No inspection of reserved observations by developers, no tuning or
post-score exclusions. Do not open the national reserved database.

## Pre-score lock

The [membership count](artifacts/membership.csv) uses gap metadata to
remove 65 already-missing hours from 69,752 blocked hours. The separate
[blind audit](artifacts/audit.csv) passed all 64 stations and 69,687
answer keys. The [forecast receipts](artifacts/forecasts.sha256) bind
all six methods before any test temperature was read. V14 routes to
T14/T13 and V8 to T8/T7 in the two strata. V2, V6, V7 and V13 use
their named methods everywhere. Compare against V8 in each stratum.
The bootstrap uses 10,000 paired station resamples, seed 20261228 and
percentile limits. Report direction and uncertainty separately.

Reviewer `validation_review` examined the split, sources, methods and
blind artifacts against `7a0be20`. Synthetic tests exposed repeated
resamples in a preliminary DuckDB hash and an awk path syntax error.
Hash one delimited seed, replicate and draw counter per sample instead,
and require over 9,900 distinct sorted resamples per cohort. Parenthesize
the conditional path separator for macOS awk. The reviewer verified
both fixes. The author ran the scoring projection through final summaries
using **synthetic temperatures only** and verified all prior development
forecast hashes. The held-out temperatures remain sealed at this lock.
