# B3.4 · Source diagnostic fixed before the new decomposition

Previously published B3 single-grid errors and B3.3 blend errors are
known. This is a descriptive comparison on reused development data.

Use only [B3 matched.parquet](../../20261224-us-2027-b3a-b3b/artifacts/fit_receipt.json)
and [B6 fit.parquet](../../20261224-us-2027-b5a-b6/artifacts/science.json)
with exact receipt hashes. No daily, application, calibration, evaluation
or confirmation reads for analysis. Retain all B3 precipitation fit rows
for wet after wet (primary) and wet after dry (context). Match block,
station, month, gauge values, masks, years and days to B6 baseline and
common. Require all three grids, 2,581 station-months at 249 sites above
0 mm and 2,535 at 248 sites at ≥1 mm in 42 blocks each. Keep the two
thresholds separate. Never interpret the difference as a paired effect.

Report probability differences in percentage points. Average within
each geographic block, then equally across blocks. Report bias, mean
absolute error, pooled absolute error p95 and blocks with positive bias.
Check against B3 and B3.3. Report signed contribution to blend bias, not
a partition of absolute error or a causal attribution.

For each row write r for each source probability and a for its number
of eligible pairs in the conditioning state. B3.1 starts with masses
m = (3,1,4)/8 for PRISM, gridMET and Daymet. Each effective share is
m*a / sum(m*a). Recover relative a from the archived pooled probabilities
R using sum((r − R)*mass*a) = 0 for equal, B3a family, B3.1 and the
common-date PRISM:gridMET 3:1 comparator. Normalize to unit sum. Require
positive shares and reproduction of all four pools to 1e−10. If all
rates tie, omission leaves the rate unchanged. Keep any tied blend bias
as an explicit unallocated term and bound each possible contribution
by assigning none or all of that signed term. Fail on other ambiguity.
Check the exact sum of effective share times (r − gauge) against B3.1.
Use the same identities for wet after dry with its own denominators.

For each grid separately omit its contribution and renormalize the two
remaining effective shares, preserving their relative masses. Verify the
Daymet omission against the archived common-date result. Report change
in signed bias and MAE, and number of blocks improving MAE. This is an
arithmetic sensitivity. No re-screening, reweighting search or candidate.
Treat Daymet as a consistently disproportionate contributor only if its
signed term exceeds half of positive B3.1 bias even at its lower bound,
and its omission reduces absolute bias and MAE in a majority of blocks
and overall at both thresholds. Report mixed outcomes explicitly.
Shared inputs and interpolation prevent independent validation.

Hand fixture in PRISM, gridMET, Daymet order has rates (0.2,0.4,0.6),
pair counts (100,200,150), point 0.3. B3.1 effective shares (3,2,6)/11,
pooled rate 5/11 and omission of Daymet 0.28. Test tied rates, two
equal rates, invalid and incompatible pools. Publish aggregates only.
