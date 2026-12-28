# Validate S2 on new stations and years

Freeze the [development candidates](../20261228-solar/package.md)
from 150307f on feat/ghcn. This is an independent **solar** test.
Do not tune, select by error, open national GHCNh answers, change
the production generator or run external comparators.

## Protocol before station selection and scoring

Use every national mask site marked CRN in the station catalog with
annual NOAA hourly02 products in 2015–2018. Exclude the regional
development sites, the temperature validation cohort and all H10–H13
validation targets. Match file names to the catalog and verify WBAN
and coordinates. Require original national masks with a block in the
window, consistent local standard clock, visible endpoints and 85%
visible radiation after masking. No substitutions. Use the original
development and test **block locations only**, never their answers.
Both strata supply new USCRN solar channels. Report them separately
as well as jointly. Prior exposure to other variables as a donor is
possible. No donor station data enter these models.

Use hourly UTC [2015-01-01 08Z, 2018-01-01 08Z), hours [306824,333128)
since 1980, exactly 26,304 including February 29, 2016. Check every
timestamp and interval endpoint. Match quality and unit rules to
development. Keep all accepted hidden hours. Do not score missing
truth or substitute it from ERA5. No month or year eligibility filter.
Only score daily energy for 24 distinct hidden accepted hours in a
local standard day. Before scoring, pin counts and masked inputs,
run frozen S0, S1 and S2 in isolation, then pin forecasts.

Primary metric is the equally weighted station mean of daylight MAE
(S2 minus S0). Test the incremental contribution of adjacent hours
with S2 minus S1. Use the original light proxy >20 W/m². Require a
negative difference and upper paired 95% percentile limit below zero
for clear improvement. Resample whole stations with replacement
10,000 times using deterministic SHA-256 counters seeded 20261228.
Report pooled errors, bias, RMSE, original gap widths, daily energy,
low light and site wins. Report the number of sites contributing to
each contrast. Station resampling does not account for spatial
dependence. This evaluates retrospective interior fills at measured
sites. It cannot validate a forcing product for unmeasured sites.

## Lock before prediction

[Preflight](artifacts/preflight.csv) selected 71 sites (64 dev-mask,
7 test-mask) from 94 candidates. Axis size 1,867,584, accepted
1,864,357. There are 70,727 blocked rows and 70,715 accepted
hidden cases. The 12 missing answers stay unscored. Lock
[inputs](artifacts/inputs.sha256) separately from the
[reference](artifacts/reference.sha256). Use 2015–2018 annual
shortwave strips. The last strip contributes only its first nine hours.
No change to estimator arithmetic. Predict with S0–S2 only.

## Disposition

EXECUTED-COMPLETE. [Results and independent review](results.md).
Both daylight contrasts cleared the planned criterion. Keep S2 as the
preferred retrospective estimator on measured channels. Retire this
cohort and window from further independent comparisons on the same
answers. There is no production configuration change. A separate
experiment is needed for stations without any recorded solar radiation.
