# SPEC-US-2027-AGREEMENT · Fixed B3.1 reference

## Scope and authority

The B4 database builder assigns agreement grades. The static explorer and
revision reports consume those grades and their evidence. Use the same
`us-2027-agreement-v1` reference throughout the 2027 series. C denotes
typical discrepancy in the selected B3.1 pass. Lower discrepancy is better.
Grades describe agreement, including changes between periods. They cannot
establish accuracy, independence, confidence bounds or generator acceptance.

Keep the [B3 screening flags](SPEC-US-2027-B3.md#descriptive-flags) and
scores unchanged in separate columns. Label the two measures distinctly.
Grade each pass independently against the same fixed boundaries. Never
recalculate percentiles on a later revision, filtered set or map viewport.

## Reference population

Use commit `ceb97eb219ae3998be0b6f256638c5fda132628a` and the selected
pass (`final`) in the [B3.1 handoff](../work-packages/20261224-us-2027-b3a-b3b/artifacts/replay.md).
Check the [catalog receipt](../work-packages/20261224-us-2027-b3a-b3b/artifacts/coverage.json)
before reading private catalog data. Use exact case-sensitive filenames.
Select `record > 0` and `threshold != 'mm1'` from `details.parquet`.
Require one row per filename, candidate field and calendar month. Exclude
auxiliary diagnostics, sensitivity runs and the 67 historical-only rows
from the grade calculation. Of 398,160 slots, 380,906 carry estimates,
4,006 retain history and 13,248 are unresolved.

The one-time reference calculation sorts eligible discrepancies ascending.
For p in 10, 30, 70 and 90, take one-based rank `ceil(p × n / 100)`.
Use the first inclusive upper boundary that matches. Equal values always
receive the same grade. The approximate 10/20/40/20/10 split applies only
to the reference population. No quotas apply to any version.

## Station grade

For each filename count the original B3 flags across the 144 primary slots.
Let n count A, B, C and D flags and d count D flags. The discrepancy is
d/n. Compare by integer cross multiplication. Percentages below are for
display only. Never count D grades from the new heatmap in this calculation.

| Agreement | Exact upper bound | Display | B3.1 stations |
|---|---:|---:|---:|
| A | 1/16 | 6.25% | 294 |
| B | 1/9 | 11.11% | 564 |
| C | 29/144 | 20.14% | 1,013 |
| D | 13/48 | 27.08% | 556 |
| F | 1 | 100% | 245 |
| E | Historical only | — | 1 |
| U | Unresolved | — | 92 |

Preserve a station-level unresolved disposition as U. With no estimates,
use E only when historical values are available and the station is resolved.
Show d, n and E/U counts with every station grade. The median among 2,672
graded stations is 11/72 (C). The [reference flags](../work-packages/20261224-us-2027-b3a-b3b/artifacts/flags.csv)
have SHA-256 `8d9001ff1f524a34226650e3a7abf4de8700e5a3803119051fed2eec1e8b8c8d`.

## Parameter and month grade

Use the [144 frozen rows](us-2027-agreement-v1.csv) keyed by B3 field
and month 1–12. Each row contains the reference sample size and four
inclusive maxima for A, B, C and D. Higher scores receive F. The table
uses the selected pass's finite dimensionless `final_score` for B3 flags
A–D, sorted separately for each field and month. Read scores and boundaries
as binary64 without display rounding. Table SHA-256 is
`efbbb493159bfd53cdd8078be402a40ebbbf324515a5ceeefa12d6442607992e`.

Apply the table to `first_score` and `final_score` respectively. Later
reconciliation algorithms must retain the B3 discrepancy definition,
units, scales and missingness rules for comparisons. Pass through E and U.
Reject missing, duplicate or altered boundaries and malformed eligible
scores. Missing diagnostics must remain visible. Never manufacture a score
from missing evidence. In particular, a zero adjustment alone provides
no evidence of agreement. Show source count, location warnings and the
original elevation override alongside the grade. A good relative grade
can coexist with a large absolute discrepancy or a single source.

## Comparisons and verification

Pin the grading identifier, reference commit, threshold digest, source
manifest and reconciliation revision in the [database identity](SPEC-US-2027-B3.md#immutable-identities).
Each revision must show the national distribution and paired changes by
station and field-month. Compare A, B, C, D, F in that order. Report changes
to or from E/U separately. Flag changed support or denominators and show
changes on common slots alongside absolute diagnostic changes. Keep coverage
changes distinct from improvements attributable to an algorithm.

Verify exact ties and both sides of all boundaries, including equality
at 29/144. Reproduce the station counts above and, from B3a to the selected
pass, 55 station promotions, 75 demotions and 2,542 unchanged graded stations.
The 93 E/U dispositions remain unchanged. Independently regenerate the
144 reference rows from the pinned source for verification only. Confirm
that an improved future fixture can promote multiple stations without
demoting others. Versions and filters must leave the boundary bytes intact.

## Single-source disposition from 2027.b6.6

An estimate with only one direct source receives S (Single source).
Count available finite field-month estimates, using the direct continuation
inputs for wet after wet. Dew point compares direct PRISM dew point,
gridMET specific-humidity and Daymet vapor-pressure estimates. Use the
range of the available products before weighting. Only A, B, C, D and F
enter the original D-flag numerator and denominator. Preserve screening
flags for inspection. A derived placeholder without a direct comparator
gets a dash and stays outside both counts. Never interpret a missing range
or a zero terrain adjustment as evidence of agreement.

Use S for a resolved station with single-source estimates and no comparable
estimates. Mixed stations use comparable slots only. Keep E for retained
historical values and U only for unresolved identity or location. S is
a coverage change in a comparison with an earlier grade. Preserve earlier
published grades, the fixed B3.1 reference and station boundaries.

### Dew point from 2027.b6.7

The two contributing sources are PRISM and gridMET. Use their absolute
difference on the existing scale. A single contributing source, including
a Daymet fallback, receives S. A displayed comparison line alone does not
make a source eligible. Keep all other fields and thresholds unchanged.
