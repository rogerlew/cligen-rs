# Identifying bursts across the hour from ordinary observations

**Keep I3 for reconstruction. Carry C0 and C1 into the next diagnostic.**
Hourly rain alone identified much of the structure missing from the
I3 analog frequencies. Adding local temperature and humidity gave the
clearest further improvement in identifying bursts. Neither the added
weather signal nor the peak reconstruction passed its [decision rule](package.md).

## What changed

The experiment covered 2,761 wet pairs at 108 U.S. development gauges
where the maximum fixed-hour depth exceeded 10 mm. Each model assigned
probabilities to three observed patterns. The score for a pattern is
the sum of squared errors across those probabilities. The peak test
then changed the relative weights of the same 256 I3 trajectories for
each event. It kept every hourly accumulation intact.

The table gives equal weight to each gauge. A positive gain means a
lower score. The two Brier columns show absolute scores. Peak gains compare
with the original I3 ensemble. CRPS
measures the error in the distribution of the event's peak half-hour
rate. The last column counts individual events.

| Model | Three-class Brier | Burst Brier | Peak CRPS, mm/h | Peak gain | Underestimates >20 mm/h |
|---|---:|---:|---:|---:|---:|
| I3 analogs | 0.44522 | 0.11142 | 2.788 | — | 41 |
| C0 rain | 0.36593 | 0.10254 | 2.733 | 1.95% | 28 |
| C1 rain + temperature and humidity | 0.34771 | 0.09057 | 2.669 | 4.26% | 27 |
| C2 rain + wind and pressure | 0.36541 | 0.10272 | 2.731 | 2.02% | 29 |
| C3 rain + nearby rain | 0.36683 | 0.10285 | 2.731 | 2.02% | 29 |
| C4 rain + both weather groups | 0.34743 | 0.09116 | 2.670 | 4.21% | 29 |
| C5 all hourly fields | 0.34816 | 0.09146 | 2.667 | 4.31% | 26 |

- **Rain alone** reduced three-class Brier by 17.81% against I3
  (95% interval +9.98% to +22.84%). The smaller gain in peak CRPS
  ranged from −0.15% to +3.91%. C0 meets the classifier screen.
- **C5 versus C0**, the primary weather comparison, improved three-class
  Brier by 4.86% (−2.53% to +11.32%). C1 gained 4.98% (−2.03% to
  +11.40%) and C4 gained 5.06% (−2.20% to +11.69%). None has a
  positive lower limit. C1 gained 11.67% on burst Brier alone,
  also uncertain (−3.22% to +22.62%).
- **Peak reconstruction** improved by 4.31% for C5 against I3
  (+0.60% to +7.09%) and 4.26% for C1 (+0.59% to +7.14%).
  Both point estimates fall short of 5%. Fourteen-day blocks give the
  same decision. Dropping any one state from scoring leaves the C1
  gain between 3.53% and 4.72%.

See [paired intervals](artifacts/bootstrap.csv), [state omissions](artifacts/omissions.csv)
and [pooled and equal-site scores](artifacts/metrics.csv). The paired
intervals describe variation in the scored predictions. They do not
include refitting or an independent transfer test.

## Where the largest misses went

Of the 494 measured bursts, I3 underestimated 40 by more than 20 mm/h.
Only one of the remaining 2,267 pairs had such a large underestimate.
C1 reduced the average signed error on bursts from −8.70 to −7.21 mm/h.
It also raised their mean predicted burst probability from 23% to 38%.
That gain came at a cost. On the 1,955 connected and 312 separated
pairs, peak CRPS increased from 2.74 to 2.80 and 1.94 to 2.07 mm/h
respectively. These are [pooled observations by outcome](artifacts/patterns.csv).

C0 resolved 15 of I3's 41 large underestimates and introduced two.
C1 resolved 17 and introduced three. C5 resolved 19 and introduced
four. Large overestimates fell from 15 to 11 with C1 and to 13 with C5.
At a descriptive probability threshold of 0.5, C1 flagged 163 of the
494 bursts and 64 other pairs. C0 flagged 105 bursts and 52 other
pairs. This threshold plays no role in weighting.

Only ten observed bursts had no corresponding I3 burst member.
None of these ten accounted for an underestimate over 20 mm/h.
Thus for the largest misses, at least one trajectory crossed the boundary
with enough rain to qualify as a burst. Its peak could still be well
below the observed rate. [Paired miss counts](artifacts/misses.csv).

## How far this transfers

Leaving all other storms unchanged gives C1 a 1.62% CRPS gain over the
full 31,818-event record at 118 gauges. For observed peaks above
28 mm/h, equal-site bias improves from −1.76 to −1.40 mm/h. The
exceedance Brier score falls from 0.00694 to 0.00676. The central 90%
interval covers 92.87% compared with 92.73% for I3. This calculation
includes 296 heavy storms without a wet neighbor. No I6 panel was used.

Local hourly weather covered 2,701 pairs. The local observations are
complete hourly means, so performance with instantaneous airport reports
or imputed series remains unknown. Nearby rain covered 1,262 pairs at
41 sites. Even there C3 worsened three-class Brier by 0.98%. Only 205
pairs at eight sites had two wet neighbors and none had three. This
does not resolve whether denser networks could identify moving storms.

Wind speed and direction use independently selected hourly reports.
The turn feature is 1 − cos(change in bearing) with positive wind speed
and a valid bearing at all three hours. Of 1,149 such windows, 698 used
a different station for speed changes. Treat these as unsigned turns.
See [availability](artifacts/inventory.csv) and [matched comparisons](artifacts/support.csv).

**Next diagnostic.** For the same storms, compare the distribution of
half-hour peaks among I3 burst members with the observed peak. Repeat
with the clock shifted on the recorded five-minute traces. This would
test whether changing the odds of a burst can recover enough intensity
or whether the available profiles themselves limit recovery. Keep the
predictors hourly and obtain fresh confirmation before changing I3.

## Verification

Independent reviewer `continuity_review` checked the changes against
`f0667da`. The reviewer reproduced all labels and [266 folds](artifacts/folds.csv),
the 28 aggregate rows, the 1,642 exact fallbacks to C0, large miss counts
and both bootstrap intervals for the C1 and C5 primary comparisons.
No blockers. The wind pairing and sparse gauge limitations raised in
review are recorded above. The author tightened roster checks and
replayed the calendar and all 706,816 member summaries. Serial and
10-thread receipts matched. With cached inputs, Rust took 1.70 s on
10 threads and 6.40 s on one in the first verified run. The complete
replay including staging and both runs took 14.64 s with a warm build.
Formatting, Clippy with warnings denied and tests passed in both
workspaces. **EXECUTED-COMPLETE for development.** I3, Fullhart,
station parameters and generation are unchanged.
