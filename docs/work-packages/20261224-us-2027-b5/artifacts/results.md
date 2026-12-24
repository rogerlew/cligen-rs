# B5 · Geographic transfer and paired climate simulations

**B6 can start compatibility engineering and redistribution review.
Keep the targets provisional.** The rain correction improved mean
performance in all five contributing evaluation blocks but failed
the prespecified skew regression limit on both thresholds and both
date comparisons. No weights, station grades or generation settings
were changed in response.

[Geographic evidence](transfer.md) · [Protocol](../../../specifications/SPEC-US-2027-B5.md) ·
[Verification and replay](replay.md) · [Access](access.md) · [Review](review.md)

## Which errors are being measured?

1. The [station comparison](errors.csv) measures differences between
   monthly estimates and eligible point measurements. All 35 evaluation
   identifiers overlap upstream PRISM rosters. Only 26 supported rain
   comparisons. Missing observations and location history still matter.
2. [Generated departures](departure.csv) compare each simulated climate
   with its own effective input using the existing quality report.
   These are errors in reproducing targets, including text precision,
   conditioning and finite sample effects.
3. Variation across burns is the sample standard deviation across three
   runs for the same station, horizon, collection and measure, averaged
   over matched cells. It measures sensitivity to the burn. Overlapping
   streams, paired inputs and shared horizons preclude independent
   replication or a confidence statement.

## What went into the generator?

The [private adapter](../../../../tools/us2027_b5/adapter.py) preserved
the original bytes except for 380,906 updated fixed-column fields.
It retained 4,006 historical candidate values plus all other records.
Of 92 unresolved stations, 67 had large point separation alone, eight
also lacked terrain, 14 had identity conflicts, two had duplicate codes
and one had a header conflict. The other 2,673 stations include one
unchanged historical control. Its two inputs, climates, quality reports
and provenance matched byte for byte at all six settings.

The [receipt](simulation.json) separates conversion precision from
generator behavior. Across updated fields, the largest absolute
readback changes stayed below 0.0013 mm for precipitation amounts,
0.0028 °C for temperatures, 0.00022 MJ/m²/day for solar and 0.000051
for transition probabilities. The generator separately clamps wet
skew to ±4.5 in 1,708 legacy and 906 selected months and substitutes
0.01 for zero in one month per arm. Wet fraction here is the stationary
probability implied by transitions. The station comparison uses empirical
frequency. The quality report uses sample SD and adjusted skew while
B3 estimates use population moments. The fixed-column files are private
research transports. B4 research documents are never runtime inputs.

## Run accounting and diagnostics

All **32,076 runs** completed with full year counts. The generator
reached its QC retry cap 532,515 times across 20,828 runs. The [warning
table](qc.csv) counts affected runs separately from events. At 100 years,
5,519 of 8,019 historical runs and 5,146 of 8,019 selected runs had a
give-up. Successful completion does not imply that every monthly batch
met its conditioning criterion. No run was discarded for a QC warning.

The run was interrupted twice. Both [checkpoints](restart.json) matched
the final measurements. Incomplete stations restarted with identical
burns. The 28-station replay matched 336 runs, including climate, quality
and provenance hashes. Both complete-summary calculations matched exactly.
The two arms use the same burn counts. Identical subsequent draws are
not guaranteed as climate inputs can change generator control flow.

For each measure, the denominator starts at 32,076 station-months per
horizon. If a target or generated statistic is missing in either arm
for any burn, the whole station-month is omitted for that measure only.
At 30 years this excludes 43 cells each for wet mean, SD, skew and
wet-after-wet. At 100 years the respective exclusions are 33, 37, 41
and 3. No other measured endpoint lost a paired cell. Solar SD has no
group A convergence statistic. The wind target is historical in both arms.

## How well did the generator reproduce its inputs?

Mean absolute departure over matched station-month-burn cells. The last
column is the selected arm's mean within-cell SD across burns at 100
years. See [all fields](departure.csv) for bias, p95, both SDs and the
absolute departure remaining after averaging the three replicates.

| Monthly target | 30 yr 2015 | 30 yr 2027 | 100 yr 2015 | 100 yr 2027 | 100 yr burn SD |
|---|---:|---:|---:|---:|---:|
| Wet depth, mm | 0.337 | 0.270 | 0.243 | 0.186 | 0.138 |
| Wet SD, mm | 0.989 | 0.746 | 0.660 | 0.487 | 0.391 |
| Wet skew | 0.559 | 0.495 | 0.400 | 0.348 | 0.360 |
| Wet fraction | 0.01238 | 0.01298 | 0.00567 | 0.00618 | 0.00701 |
| Wet after wet | 0.0250 | 0.0242 | 0.0138 | 0.0135 | 0.0140 |
| Mean high, °C | 0.0644 | 0.0605 | 0.0390 | 0.0368 | 0.0393 |
| Mean low, °C | 0.0598 | 0.0523 | 0.0371 | 0.0319 | 0.0319 |
| Solar, MJ/m²/day | 0.0229 | 0.0944 | 0.0169 | 0.0948 | 0.0316 |
| Dew point, °C | 0.1182 | 0.0845 | 0.0999 | 0.0677 | 0.0354 |

Two measures crossed both relative review limits (>5% MAE and >10%
p95). Solar did so at both horizons, with selected 100-year bias
−0.0875 MJ/m²/day and p95 absolute departure 0.2593. Averaging burns
still leaves 0.0885 MAE. The magnitude exceeds the conversion error
by orders of magnitude. Wet fraction at 100 years rose by 0.051
percentage points in MAE. The relative trigger here represents a small
absolute difference. These signals concern generator response to changed
inputs. Neither tells us which climate is closer to observed extremes.

## Totals and extremes

The [paired comparison](extremes.csv) weights stations and burns equally.
These are station averages, without geographic area weighting. Each
annual maximum is computed within the year. The final column is the
mean SD of paired changes across burns. Rain quantities use millimetres.

| 100-year statistic | 2015 | 2027 | Paired change | Change SD |
|---|---:|---:|---:|---:|
| Mean annual total | 812.47 | 881.06 | +68.59 | 5.93 |
| Interannual SD of total | 138.18 | 134.17 | −4.01 | 11.64 |
| Mean annual one-day maximum | 60.62 | 54.19 | −6.43 | 2.09 |
| Mean annual three-day maximum | 83.50 | 78.29 | −5.21 | 2.94 |
| Mean annual five-day maximum | 95.31 | 91.05 | −4.26 | 3.18 |
| Largest one-day amount in run | 159.11 | 134.94 | −24.17 | 37.23 |
| Mean annual longest wet spell, days | 6.44 | 7.53 | +1.09 | 0.14 |
| Mean annual longest dry spell, days | 28.89 | 28.61 | −0.28 | 0.38 |

At 30 years the average annual total rose by 69.20 mm and the mean
annual one-day maximum fell by 6.22 mm. Both horizons therefore show
more total precipitation alongside smaller daily maxima and longer wet
spells. Individual maxima are sensitive to the burn. These are simulations
under different station inputs. They establish neither a historical trend
nor observed return periods or erosion impacts.

## B6 handoff and correction priorities

1. Preserve both passes, the 92 unresolved reasons, all E retentions
   and B4 links. Require rights review, exact export lineage, precision
   tests, CLIGEN and WEPPpy readback and project replay before distribution.
   No publication, installation or change of defaults is authorized here.
2. Investigate wet-day skew, low depth variability and excess persistence
   together on development data. Inspect the one-block sensitivity without
   changing B5 block weights. Check nighttime temperature and its SD in
   western and high-relief development sites. Never fit on B5 outcomes.
3. Trace the solar departure through the generator's existing limits
   and quality controls, then review wet occurrence and cross-burn QC
   warnings. Acquire qualified radiation and event data before attributing
   errors or accepting a correction. Preserve the A4d-STOCH hold, including
   wind direction and humidity issues. Independent calibration requires
   qualified references with documented upstream exclusions. The 76
   calibration series and reserved confirmation evidence remain sealed.
