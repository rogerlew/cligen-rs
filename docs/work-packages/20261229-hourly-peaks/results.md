# I0 hourly intensity and prediction of Fullhart factors

**Keep I0 for supported stations as an external estimate. Leave the
predictor experimental.** The hourly concentration ratios help recover
some differences between published climate classes. They provide little
improvement across geographic blocks, and the result depends on weighting.
We have no independent observations of 30-minute intensity in this test.
No CLIGEN generation path or station database changed.

## Station coverage

The [lookup](artifacts/coverage.csv) assigned one of the 17 published
60-minute coefficients to 5,326 of 5,543 U.S. GHCNh IDs. A station's
coefficient is constant across all months. It comes directly from the
grid cell, regardless of whether the station has usable rain history.
Five unsupported land classes account for 93 stations, including 71 Dsb.
Another 124 coordinates fall in cells with map code 0, labeled water.
The coefficient and calibration gauge count are null for both groups.
Do not interpret station count as independent climate evidence. Some
coefficients came from just one gauge.

The [protocol](package.md) kept test weather and all answers sealed.
The development input contained 35,765,427 visible hours in the original
38,820,389-hour spans. There were 1,336,439 complete local days including
166,603 with at least 5 mm. The predictor used 198 stations, excluding
one Dsb station without a factor and three BWh stations with 60, 80 and
98 qualifying days.

For I0, 10,217 complete year-months contributed to 2,308 station/month
hourly means. Of these, 2,296 had a published correction, covering 201
stations. Only 137 stations had an estimate in all 12 months. The best
covered station/month had 13 years, so **none met the 24-of-30 screen**
on the masked inputs. See [support](artifacts/support.csv). This measures
coverage after artificial outages. Production normals would need a
separate pass with restored observations and evaluated reconstruction,
retaining the measured and imputed support separately.

Applying published slopes to all complete months, including dry zeroes,
uses our own support rule. It does not replicate the authors' calibration
sample. A maximum can be particularly sensitive to an erroneous positive
report, an incomplete airport accumulation or an imputed heavy storm.
The published correction cannot repair those errors.

## Held-out factors

MAE in dimensionless coefficient units. The two registered evaluations
use the first and last rows below. The other rows are a post-fit
sensitivity check on identical predictions with different scoring weights.

| Held out | Weight | Pooled 1.796 | Training mean | Ridge |
|---|---|---:|---:|---:|
| Climate class | Equal class | 0.15679 | 0.17169 | 0.12406 |
| Climate class | Equal station | 0.07253 | 0.10915 | 0.08845 |
| Geographic tile | Equal class | 0.15679 | 0.15744 | 0.12098 |
| Geographic tile | Equal station | 0.07253 | 0.07510 | 0.07091 |

[Registered scores](artifacts/scores.csv) · [Fold errors](artifacts/by-fold.csv) · [Weight sensitivity](artifacts/sensitivity.csv)

With equal class weight the predictor improved on 1.796 by 20.9% and
on the training-only mean by 27.7%. It beat 1.796 in eight of 14 classes.
With equal station weight it lost to 1.796 on the same class holdouts.
Cfa, Dfa and Dfb account for 116 of the 198 stations. All three factors
are within 0.020 of 1.796. Ridge did worse in each of these classes.
Across the 53 geographic tiles ridge beat 1.796 in 26, improving overall
station-weighted MAE by 2.2%. Adjacent tiles can share storm systems.

Each station in a climate class is assigned the same published
fitted slope. The labels contain no within-class station variation.
The pooled coefficient comes from the same paper and can reflect all
classes. Only the training mean and ridge exclude the held-out labels
when fitting. No test here establishes a physical correction in an
unrepresented region. For the next assessment, compare against independently
measured station ratios on aligned periods, especially in sparse classes
and outside the United States. Preserve I0 as a benchmark.

## Verification

Release Rust ran in 0.305 s using machine parallelism and 0.454 s with
one Rayon worker. Cached replay including staging, tests, scoring and
hash verification took 4.285 s and 4.841 s, respectively. Both matched
all four output Parquet hashes and every aggregate. Root and standalone
research formatting, Clippy with warnings denied, and tests passed.

Independent reviewer `peak_i0_review` examined the working changes against
018d405. Floating-point summation originally missed 260 days exactly at
5 mm. The corrected calculation checks source precision and sums integral
tenths. Added a threshold regression and regenerated predictions. The
reviewer reproduced all station day counts, 2,424 station/month rows,
396 predictions, 201 fold summaries, six scores and 12 sensitivity values.
The reviewer also verified the published coefficients and training
exclusions. No open findings.
