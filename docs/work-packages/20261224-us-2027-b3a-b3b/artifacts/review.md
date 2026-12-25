# Independent review · 2026-12-24

A separate read-only reviewer used the public B1/B2 receipts, B3 derived
fit comparisons, application tables and synthetic fixtures. They did
not open B12-1 or reserved point records. The executor separately
verified input bytes, ran the daily extraction and replayed from scratch.

## Findings and corrections

1. Before scoring, the reviewer requested explicit limits on the 2015
   comparison, unavailable spread and missing fit evidence, and a break
   in the transition calculation at the half-record boundary. The
   contract includes these rules. Training receipts list actual blocks.
2. Alternating dry days and identical 0.3 mm wet depths exposed
   cancellation in the raw moments. Roundoff gave a positive SD and
   spurious skew. A new test reproduced the failure. Compare wet minima
   and maxima by calendar month, mark a constant sample as zero SD with
   undefined skew and reject the tuple under the original variance rule.
   The fit and catalog files before and after this fix were byte-identical.

## Independent reconstructions

* All 1,490 fit paths were exactly the three sampled grids, one allowed
  point and one legacy file per fit key. The reviewer recovered the
  assignment, season, support, date counts and relief for 48,589
  unique matched rows and reconstructed all 172 seasonal training
  lists and shifts with no held-out block in its training set.
* Mixing conditional central moments reproduced the 5,116 matched rain
  tuples to 1e-10. Independent scoring matched 454 score rows, 672 block
  rows and 256 joint strata. Rain won 40 of 42 blocks at each threshold.
  Gains of 10.6102% and 8.6435% passed. Temperature won 29 of 42 but
  gained only 0.7051%. The correction failed the frozen improvement rule.
* All 10,920 application paths were grid files or originals. Intersecting
  the native B1/B2 monthly masks matched every year bitmap in the 696,780
  detail rows. Reconstruction recovered 398,160 historical candidate
  values in comparison units to 1e-12. The reviewer checked eligibility,
  weights, linear estimates, errors and flags, including central-moment
  reconstruction for all 62,739 eligible rain tuples per version to 1e-10.
* Station summaries and the transition, pattern and diagnostic tables
  reconciled. There are 92 unresolved keys, 380,906 candidate estimates,
  4,006 historical retentions and 13,248 unresolved candidate slots.
  Grade changes include 995 improvements and 1,156 regressions.

No material finding remains. Independent review of these computations
does not supply independent weather observations.
