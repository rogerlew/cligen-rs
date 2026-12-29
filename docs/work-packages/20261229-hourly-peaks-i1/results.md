# I1 results · What survives hourly aggregation?

**The hourly record bounds the half-hour peak, but cannot determine
its magnitude or time.** The strongest example has exactly 10 mm in
each of two consecutive hours. The synthetic histories matching that
record produced nine distinct peak rates from 10 to 40 mm/h. This
ambiguity survives perfect hourly observations and an exact volume check.

Keep the complete hourly sequence as a constraint for event replay.
Use I2 to estimate how often each pattern occurs in measured storms.
Keep [Fullhart I0](../20261229-hourly-peaks/results.md) as a monthly
station benchmark. Applying one coefficient per event would leave the
timing unresolved.

## The same hourly rain, three different peaks

These [controls](artifacts/controls.csv) cross midnight from February 28
to leap day. All other hours are dry. Each character is five minutes.
The light and heavy marks denote 5 and 60 mm/h respectively.

```text
                         23:00        00:00        01:00
Steady                   |░░░░░░░░░░░░|░░░░░░░░░░░░|
Two bursts               |··██········|········██··|
One burst at midnight    |··········██|██··········|
```

| History | Maximum rolling 30 min | Maximum rolling 60 min | Peak 30-minute rate | Concentration | Alignment |
|---|---:|---:|---:|---:|---:|
| Steady | 5 mm | 10 mm | 10 mm/h | 1 | 1 |
| Two bursts | 10 mm | 10 mm | 20 mm/h | 2 | 1 |
| One burst at midnight | 20 mm | 20 mm | 40 mm/h | 2 | 2 |

The three examples and the separate six-hour control are excluded from
the sweep counts. The sweep itself contains [445 cases with those same two wet hours](artifacts/two-hours.csv).
Any single hourly-only point estimate must miss at least one of the
two extremes by 15 mm/h or more. This is a worst-case statement.

## Sharp bounds for a complete record

Let `h[i]` be nonnegative depths in mm for consecutive fixed hours with
dry margins, `H` their maximum and `A` the largest sum of two adjacent
hours. For the rolling 30-minute peak rate `I30` in mm/h,

```text
H / (1 h)  ≤  I30  ≤  A / (0.5 h)
```

At least one half of the wettest hour contains half its depth or more.
A half-hour window can draw from at most two adjacent hours. Both limits
are attainable when within-hour rates have no additional physical cap.
Spreading each hour uniformly gives the lower limit. Moving the wettest
pair's amounts to the last five minutes of the first hour and the first
five minutes of the second gives the upper limit. The Rust checks construct
both histories for every case in twelfths of a tick, preserving the
original hourly totals exactly. These are feasibility limits, not
confidence intervals. A bound derived from an imputed hour is conditional
on that estimate.

## Clock sensitivity

Shift a 20-minute rectangular pulse of 20 mm across the clock. Its
maximum rolling depths remain 20 mm for both windows. The
[phase sweep](artifacts/phase.csv) isolates what changes.

| Start | Depth before midnight | Depth after midnight | Peak half-hour rate / peak clock-hour rate |
|---|---:|---:|---:|
| 23:40 | 20 mm | 0 mm | 2.00 |
| 23:45 | 15 mm | 5 mm | 2.67 |
| 23:50 | 10 mm | 10 mm | 4.00 |
| 23:55 | 5 mm | 15 mm | 2.67 |

Across [110 templates](artifacts/templates.csv) shifted through 60 phases,
all rolling depths and peak offsets were invariant at one-minute resolution.
The wettest fixed hour [changed in 76 templates](artifacts/clock.csv).
The ratio exceeded two in 773 of 6,600 cases. A cap of two on the
fixed-hour correction would exclude valid boundary-crossing storms.

## Magnitude, timing and measurement resolution

Exact matching on every element of the 48-hour vector produced
[3,135 distinct sequences](artifacts/ambiguity.csv). Of these, 444
occurred more than once. The remaining sequences have one example in
this finite design and could still match other physical storms.

| Within an identical hourly sequence | 30-minute window | 60-minute window |
|---|---:|---:|
| Groups with differing maximum depths | 331 | 169 |
| Groups with differing earliest maximizing starts | 428 | 423 |
| Groups with no maximizing start common to every member | 219 | 118 |

The 331 groups with differing half-hour peaks cover 3,454 cases. Their
rate spreads range from 2.5 to 30 mm/h. To avoid confusing tie-breaking
with uncertainty, intersect the complete sets of maximizing window starts.
For 219 groups no choice works across all members, even allowing ties.
A rolling window start is distinct from the instant of peak intensity.

Recomputing the same windows on [five-minute boundaries](artifacts/grid.csv)
lowered the half-hour maximum in 1,476 cases. The largest reduction was
6.67%. All five-minute totals were conserved. I2 should retain native
one-minute references where available to isolate this sampling effect.

## Disposition

Proceed to paired gauge fixture design. These counts reflect deliberate
choices of shapes, phases, spacing and duration. They cannot estimate
real storm frequencies, regional correction factors, or erosion errors.
The experiment used neither atmospheric covariates nor observed storms.
No WEPP-Forest or CLIGEN model run was needed. See the
[protocol and verification](package.md).
