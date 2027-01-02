# Hourly precipitation benchmark on less complete records

**D5 recovered 86.6% of reported precipitation and WEPPCLIFF-Python MICE recovered 3.0%. MICE had lower hourly mean absolute error.** Their hourly root mean squared errors were almost identical. Neither beat a zero-rain prediction on those two error metrics. Preserving rainfall volume and locating it in the right hour are different problems.

## Matched system comparison

All systems were scored on the same 82,906 hidden hourly measurements at [48 stations](artifacts/panel.csv). Of these measurements, 6,223 were wet. We kept every accepted hidden report, including known hours in otherwise incomplete blocks. The sum of the reported hourly amounts across sites was 9,061.5 mm.

| System | MAE (mm/h) | RMSE (mm/h) | Bias (mm/h) | Estimated sum (mm) | Batch (s) |
|---|---:|---:|---:|---:|---:|
| WEPPCLIFF-Python 2.1.1 MICE | 0.11128 | 0.88717 | −0.10605 | 269.09 | 59.694 |
| Rust D5 | 0.12852 | 0.88684 | −0.01468 | 7,844.59 | 0.561 |
| Zero rain | 0.10930 | 0.87091 | −0.10930 | 0 | — |

[Matched metrics](artifacts/comparison.csv) · [MICE receipt](artifacts/receipts/60d2c567-bbad-4fa3-80d7-3d6f9c998fdd.json) · [Observed reference](artifacts/panel-reference.csv)

Each hour gets equal weight. Bias means prediction minus observation. The estimated sum follows directly from the reported sum plus bias times 82,906. A low-error estimate on this predominantly dry sample can still miss nearly all the water. The scorer requires complete dated output and checks visible wet-hour agreement. Missing output days fail validation. The receipt describes what happened on this panel and does not identify why MICE estimated so little rain.

The external system received the masked station series, site metadata and ERA5 daily non-rain weather. Rust additionally used gridded precipitation, nearby gauges and screened daily precipitation. The comparison measures each configured system. It cannot isolate the effect of the algorithm from the inputs.

WEPPCLIFF-Python PHIGI used the identical 48-site input digest, case list and frozen Rust comparator. Its [registered attempt](artifacts/receipts/65d8984b-0b2c-4db5-8cd2-04e428d57602.json) returned `run_failed`. The [47.538 seconds](artifacts/receipts/65d8984b-0b2c-4db5-8cd2-04e428d57602.timing.json) measure time spent attempting the job. No PHIGI prediction or score was released.

### Timing

At eight workers [MICE](artifacts/receipts/60d2c567-bbad-4fa3-80d7-3d6f9c998fdd.timing.json) took 59.694 s plus 2.910 s for independent scoring. The [native median](artifacts/native-timing.csv) covers three eight-worker prediction runs, each matching the frozen station outputs byte for byte. Native timing includes loading the cached inputs, generating the native comparison branches together and writing Parquet. MICE timing covers the isolated station batch. These are observed wall times with different invocation and output costs. Both exclude acquisition, dependency installation, staging and scoring.

## How far the result travels

We deliberately included 12 sites in each combination of USC or USW station prefix and passing or lacking a daily control source. Daily constraints covered 47.1% of panel answers. They covered only 3.75% across the full 1,496-station experiment. Do not extrapolate the 48-site benchmark to that larger population.

In the [full native evaluation](native.md), daily totals reduced partial-gap depth error from 0.612 to 0.084 mm where every missing hour could be constrained, and from 0.747 to 0.728 mm across all complete partial gaps. The unadjusted and adjusted paths use the same C5 estimates for runs up to 12 hours and F4 for longer runs. The standard constraint helped at 60 of 64 stations where it applied. The other 1,432 stations relied on the fallback.

**Recommendation.** Keep the screened daily constraint with C5 and F4 as the research configuration. Check actual reporting times before broadening daily coverage. Automatically fitting an offset introduced substantial positive bias. Keep incomplete outages in the evaluation because their observable hours had much larger errors. No production defaults, station grades or climate files changed.
