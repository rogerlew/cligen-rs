# R2 stability on earlier USCRN storms

On `feat/ghcn` at `3e74d78`, freeze the
[rate experiment](../20261229-burst-rate/package.md) as tested.
No optimization for rare extremes, new features, recalibration,
weather substitution or changes to generation. The operator prioritizes
rate over timing and stability over fitting the long tail.

## Independent period and preflight

Use the [2018 NOAA USCRN annual files](https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/2018/)
for the 118 development station IDs. The
[roster](artifacts/roster.txt) intersects I2 registry filenames with
the annual listing before scoring. US23583 has no file. Read 117
stations, validate WBAN, local standard offset, fixed UTC labels and
coordinates against the I2 registry. Retain all 105,120 five-minute
positions at each site. An end stamp 00:05 supplies [00:00,00:05).
The UTC axis starts 2018-01-01, contains 8,760 hours and ends before
2019-01-01. No leap day in 2018. Reject missing or duplicate support,
retain partial station spans, and do not impute or infer calendar
month or year eligibility. No panel used in I6 or the subsequent
diagnostics supplies test events.

Use the I2 six-hour observed dry margins, complete precipitation and
temperature above 3 °C at all samples in wet hours. Stop padded events
at least seven days before 2019. Retain events with a clock hour above
10 mm and a positive immediate neighbor of the earliest maximum.
Use the I4R complete-hour mean temperature and humidity screen, including
the antecedent, peak and dry margin anchors. A missing channel uses
R0 exactly. Inventory support and freeze hourly inputs separately
from five-minute reference traces before fitting.

## Frozen contrast and stability checks

Refit the existing R2 and R0 procedures once per test state on 2019–2022
development events only. Exclude that state and every training gauge
within 150 km of its development gauges. Apply identical exclusions to
I3. Use I3's original 64 nearest donors and 256 draws. Separate 2018
event keys from the training period. No shifted training or test clocks.
The year is fresh. This is a retrospective transfer test at known gauge
locations with their entire state held out during fitting. It cannot
establish transfer to another network.

Primary comparison R2 against I3. Secondary comparison against R0.
Use the existing 5% equal-site CRPS gain criterion, a positive paired
seven-day 95% lower limit, no pooled reversal, no worse equal-site
tail Brier score or absolute observed-tail bias above 28 mm/h, and
no more than one percentage point deterioration in absolute coverage
error from 90%. Check median MAE. Repeat 2,000 common time-block and
site resamples with 14-day blocks (seed 20261229) and omit each state
from the scores in turn. Count errors above 20 mm/h in both directions.
Tail outcomes remain diagnostics and guardrails only. Do not change a
model based on these answers. Freeze predictions before scoring.
