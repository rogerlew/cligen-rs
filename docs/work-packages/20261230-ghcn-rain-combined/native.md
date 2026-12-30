# What the daily total adds on less complete records

The [matched comparison](results.md) is the primary benchmark. This larger experiment isolates the effects of the daily reports, C5 timing and reporting cutoff. Keep the existing daily screen and use C5 for the shorter gaps that lack a reliable daily constraint. **A daily total helps a lot when it is available. Very few of these stations pass the alignment screen.**

## What the models receive

We chose one five-year window per station from 1996–2025 with at least 20% and under 90% hourly coverage. The 1,496 windows occupy distinct ERA5 cells. The 464 stations also used in the previous confirmation have disjoint windows. The remaining 1,032 are new to that comparison. Selection uses hourly availability and a hash, with no requirement for a daily record. The [protocol](package.md) describes masking, eligibility and the separate answer files. All reconstructions are retrospective.

- **U5** uses C5 for gaps of up to 12 hours. It starts with ERA5, carries local observation errors into the gap with half the weight at each successive hour, then scales the depth using simulated gaps of that duration in visible history. When the local fit is too sparse it retains the unscaled estimate. Longer gaps use the calibrated nearby gauge and ERA5 blend F4.
- **D5** adds same-station GHCN-Daily totals on aligned dates. It subtracts the rain already measured and apportions the remainder over all missing hours according to U5. If those weights are dry, it tries ERA5, nearby gauges, then equal weights. When the total falls below retained rain, it preserves U5. No observed hour changes.
- **D0** and **D4** apply the same constraint to ERA5 and F4 respectively. **F0** is raw ERA5. **S5** is the exploratory reporting-time adjustment below.

The fitter sees actual runs of missing hours. A test gap next to an existing gap is part of one longer outage. Of 203,380 complete partial blocks, 202,533 remained short enough for the C5 route. Full-day D5 and D4 are identical by construction.

## Daily depth and timing

| Complete test blocks | Count | U5 gap MAE (mm) | D5 gap MAE (mm) | U5 daily peak MAE (mm/h) | D5 daily peak MAE (mm/h) |
|---|---:|---:|---:|---:|---:|
| Partial, constrained throughout | 6,906 | 0.612 | 0.084 | 0.204 | 0.103 |
| All partial | 203,380 | 0.747 | 0.728 | 0.198 | 0.195 |
| Full day, constrained | 1,474 | 1.734 | 0.108 | 1.015 | 0.364 |
| All full days | 39,715 | 2.096 | 2.035 | 1.039 | 1.015 |

A complete block has an accepted report at every hidden hour. Daily metrics additionally require 24 original reports on a touched date. Midnight gaps count once as blocks and can contribute two daily peaks. The [block table](artifacts/blocks.csv) reports the separate denominators, duration, crossing, coverage and network comparisons. The [support table](artifacts/support.csv) distinguishes the 522 partly constrained gaps from the 6,906 constrained throughout.

The daily constraint reduced partial gap depth MAE by **86.2%** where it covered the entire gap and by **2.5%** across all partial gaps. With equal weight per station, D5 reduced average depth MAE by 0.0194 mm (paired 95% interval 0.0140–0.0250). Of 64 stations receiving controls on partial gaps, 60 improved and four worsened. The other 1,432 had unchanged results. The [paired bootstrap](artifacts/paired.csv) resampled stations within each network 2,000 times. Shared storms can correlate nearby stations.

The improvement came mainly from the daily amount. On the 6,906 fully constrained partial gaps, D5's hourly MAE was 0.0946 mm/h versus 0.0980 for D0 and 0.1042 for D4. D4 recovered a higher average hidden maximum in the 62 heavy cases, 15.71 versus 11.92 mm/h for D5 and 17.91 reported. Daily depth alone cannot locate an intense burst.

## How often controls apply

Of 1,337 USC and 159 USW sites, 964 and 97 respectively had at least one daily value passing the flag checks. Only 16 USC and 48 USW stations passed the same-date alignment test for any source. The [source counts](artifacts/sources.csv) reflect the requirement for 30 informative dates with three consecutive days of visible hourly reports, 80% agreement and lower error than either neighboring date. The daily and hourly reports may originate from one gauge. This experiment measures recovery when the daily stream survives.

The constraint applied to 96,113 of 2,565,562 hidden answers (3.75%). Of the 29,228,967 [naturally missing or screened hours](artifacts/natural.csv), just 226,644 (0.78%) received the standard constraint under this mask. Those hours have no available truth. Artificial masks also reduce what is available for calibration. The shared control columns in the [hourly](artifacts/hourly.csv) and [completeness](artifacts/completeness.csv) tables identify D5 coverage on each comparison set, including rows for methods that ignore the control.

## Why complete blocks look easier

D5's total depth bias was −1.81% across 2,444,999 hours in complete gaps and −58.11% across 120,563 known hours in incomplete gaps. The latter observations are unusually wet. For USC stations the reported mean was 1.695 mm/h in incomplete blocks versus 0.117 in complete ones. An incomplete block can consist of isolated known rain reports amid long stretches of missing values. Never treat those missing values as observed zeros.

Five USW stations had hidden reports above 100 mm/h. We kept them in the scores. In a [post hoc sensitivity check](artifacts/sensitivity.csv), omitting all five lowered the 1,496-site D5 RMSE from 1.601 to 1.045 mm/h and changed depth bias from −18.73% to −17.20%. None of those five was in the 48-site external panel. The deficit extends beyond those reports.

## Reporting time

Allowing a different daily cutoff at sites without a passing source found 335 more stations. Across all 47,557 complete partial gaps at these stations, [S5 reduced depth MAE](artifacts/strata.csv) from 0.640 to 0.405 mm and reduced daily peak MAE from 0.185 to 0.160 mm/h. It **raised depth bias from −2.32% to +23.66%** and increased hourly MAE. We rejected 21,646 [shifted totals](artifacts/offsets.csv) below visible rain. This one-sided rejection can favor positive corrections. An inferred clock shift alone is insufficient for adoption. The next check should use reported observation times where available and measure conflict rates before accepting additional controls.
