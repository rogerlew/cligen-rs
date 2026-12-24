# B3.4 · Which grid makes rain persist?

**Daymet's effect depends on the wet-day definition.** Removing it
worsened wet-after-wet error above zero and improved it at ≥1 mm.
It met the [disproportionate contribution test](design.md) at ≥1 mm
only. Retain the provisional baseline. No archive, grade or generator
change follows.

## What we measured

P(W/W) is the chance of a wet day given that the previous day was wet.
P(W/D) uses a dry previous day. We compared the three grids and the
B3.1 blend with matched gauges in the existing development sample.
Above zero we used 2,581 station-months at 249 sites. At ≥1 mm we used
2,535 at 248 sites. Each comparison covers 42 geographic blocks.
We averaged station-month errors within each block, then gave every
block equal weight. Positive bias means a probability was too high.
All error values below are percentage points. MAE is mean absolute error.

## Rain after a wet day

| Source | >0 bias | >0 MAE | ≥1 bias | ≥1 MAE |
|---|---:|---:|---:|---:|
| PRISM | +2.74 | 4.38 | +3.73 | 4.48 |
| gridMET | +9.77 | 10.15 | +8.51 | 8.97 |
| Daymet | +1.66 | 3.93 | +8.06 | 8.33 |
| B3.1 | +3.48 | 4.41 | +6.70 | 6.91 |

The largest individual bias came from gridMET at both thresholds.
The largest contribution to the blend depends on how many days each
source classifies as wet. Multiply each source's starting mass by the
number of eligible pairs following a wet day and normalize to get its
effective share. Multiply this share by its signed error **before**
averaging. Removing a source redistributes its share to the remaining
two in their existing ratio, so the omission effect differs from its term.

| Threshold | Grid | Effective share | Contribution | MAE without | Blocks with lower MAE | Lower MAE and absolute bias |
|---|---|---:|---:|---:|---:|---:|
| >0 | PRISM | 38.78% | +1.11 | 4.87 | 8 | 8 |
| >0 | gridMET | 15.37% | +1.59 | 3.77 | 40 | 37 |
| >0 | Daymet | 45.85% | +0.78 | 5.59 | 3 | 3 |
| ≥1 | PRISM | 36.01–36.03% | +1.38–1.39 | 8.46 | 2 | 2 |
| ≥1 | gridMET | 13.60–13.63% | +1.21–1.22 | 6.60 | 34 | 34 |
| ≥1 | Daymet | 50.36–50.38% | +4.10–4.11 | 5.54 | 39 | 39 |

Above zero, excluding Daymet increased MAE by 1.175 points despite
its positive contribution. The two remaining grids were more biased.
At ≥1 mm, excluding it reduced MAE by 1.362 points. Daymet contributed
about 61% of the blend bias there, compared with 22% above zero.
The comparison holds dates fixed within each threshold. The thresholds
also change the eligible sample and the definition of a wet pair.

## Rain after a dry day

| Threshold | B3.1 MAE | Without PRISM | Without gridMET | Without Daymet |
|---|---:|---:|---:|---:|
| >0 | 1.39 | 1.83 | 1.52 | 1.64 |
| ≥1 | 1.06 | 1.35 | 1.03 | 1.13 |

Removing gridMET improved P(W/W) in 40 and 34 blocks, but above zero it
worsened P(W/D) in 36 blocks. The next bounded question is whether
changing only P(W/W) can improve persistence without damaging wet
frequency, daily depth or other fields. No decision about wet-day
amounts, source exclusion across fields or weighting follows from
this diagnostic. See [B3.3](../../20261224-us-2027-b33/artifacts/results.md)
for the failure of a monthly depth constraint alone.

## Verification and limitations

The [implementation](persistence.py) recovers relative conditioning counts
from four archived ratios using the smallest right singular vector of
the equations in the design. It checks identifiability, positivity and
reproduction of the pools. Removing Daymet reproduces B6's common-date
PRISM and gridMET estimate to within 1e−10. One ≥1 mm P(W/W) row had
three identical rates. It stays in every comparison. Omissions are
unchanged there, but the relative counts are unidentified. We bounded
each share and signed term by allocating none or all of that row and
rounded the bounds outward. The individual residual stays private.
Ranges reflect this ambiguity, not sampling uncertainty.

[Aggregate results](persistence.json) include both transitions, bias,
MAE, pooled absolute error p95, positive-bias blocks and omission effects.
Probability fields are fractions. Counts are integers. Terms and shares
are bounded where a tie occurred. The Daymet criterion applies to P(W/W).
Shared gauges and grid inputs limit interpretation. Source comparisons
on reused fit data cannot establish causation or independent accuracy.
