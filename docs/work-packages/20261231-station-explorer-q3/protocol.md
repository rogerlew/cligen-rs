# Q3 protocol · monthly parameter evidence

Frozen before applying any cutoffs, on feat/ghcn at 7ff4c3fa with the
[refreshed bundles](../20261231-station-explorer-refresh/package.md).
The published Q1 and Q2 summaries, definitions and route limitations
are known. This is an exploratory audit on the assembled release,
with no individual holdout access, rescoring or fitting. It can reject
a rule. It cannot create independent verification by reusing observations.

## Target and preflight

Would a station's grade for a given monthly parameter have a defensible
interpretation as reliability of the **assembled statistic**? Test separately
for every network and parameter. Count each station × calendar month once.
Count every field separately. Aggregated totals describe cells, even where
statistics share inputs.

Bind ghcn-v4-snotel-v3 and its [calendar](../20261231-station-explorer-refresh/artifacts/axis.csv)
and [boundary cases](../20261231-station-explorer-refresh/artifacts/boundaries.csv).
Use the refresh's fixed-offset-start-v1 axis, 1996–2025 within local endpoints.
Check 325,427,975 hours, the pinned raw and mask totals per channel, leap
dates, incomplete endpoints, and the Q1/Q2 one-to-one key set of 435,708.
Inherit Q1's complete 24-hour days, wet-day and consecutive antecedent
conditions (including cross-month predecessors), and complete calendar
months for peaks. Partial years can contribute eligible dates. A contributing
year need not be a full year. Keep missing estimates outside all support
classes, separating no sample from undefined statistics.

## Candidate rules

Try a binary high-support flag. Cutoffs are round design probes, with no
inferred accuracy or official status. Require **both** the statistical
and source tests below. Keep the Q2 status on a separate axis. Test whether
this flag could justify a reliability distinction.

| Test | Relaxed | Central | Strict |
|---|---:|---:|---:|
| Contributing years, all parameters | 5 | 10 | 20 |
| Sample of days for daily summaries including wet frequency | 100 | 200 | 400 |
| Wet amounts, wet SD, each transition's own antecedents | 25 | 50 | 100 |
| Wet skew | 50 | 100 | 200 |
| Each peak, complete months and also wet peak months | 5 | 10 | 20 |
| Source share | 80% | 90% | 95% |

Apply inclusive cutoffs to integer counts, without rounding. Use the
following proxies. They deliberately capture different kinds of support.

- For daily precipitation, wet frequency, wet amounts and their moments,
  and temperature extrema including SD, take the larger of the share of
  complete days with 24 unmarked hours and the share of accepted daily
  controls on eligible dates where Q1 supplies control grades. Count
  estimated, corrected and verified controls. Never sum overlapping
  sets. Treat missing metadata as unavailable, never as a failed control.
- For transitions use only the current date's unmarked day share.
  Predecessor support is absent from this Q1 count. Preserve the Q2
  caveat. This proxy alone cannot establish support for the pair.
- For RH and dew point use the share of days with 24 unmarked hours.
  For wind use unmarked vector hours divided by eligible hours, a
  conservative proxy for scalar speed. For solar statistics use unmarked
  daylight hours divided by daylight hours.
- For both peak rates use the share of wet months with unmarked peak
  hours. Never infer hourly timing from a daily control or half-hour
  intensity from the timing test. A zero source denominator cannot pass.

Unmarked means neither filled nor outside the sensor span. It can include
recovered, revised or agency-estimated inputs. Record overlapping reviews
and absence of sensor history separately. No deductions for either.

## Sensitivity and decision

Report counts by network and parameter. Show central support versus Q2
status, with reviews and no-local-history counts. Compare the full relaxed
and strict alternatives with central. Also change sample cutoffs and
share cutoff separately. At central cutoffs remove the control proxy
entirely and separately exclude agency-estimated daily controls. Check
monotonicity, missing samples and short records. Include examples covering
a single source, no source, unsupported route, mixed support and missing
statistic. Do not interpret baseline differences as errors.

Require independent evidence of error in the **same monthly target**
separated by proposed class, with comparable network, use of controls,
model routes and sampling conditions. At minimum the high class would
need smaller held-out absolute error than its complement with uncertainty
that accounts for repeated station observations. Inspect the scope of every
Q2 result. A component score, a complete record or an observed-only subset
cannot satisfy this test. If the required contrasts are missing, close
Q3 with descriptive evidence only for the affected parameters. Require a
separate review of implementation and decision before adoption.
