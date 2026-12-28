# Daily PRISM constraints on hourly rain gaps

2026-12-28 · Evidence mode Ran · [Replay commands](../../../../research/ghcn-rs/README.md#daily-prism-constraints)

**The biggest improvement was in daily amounts.** Weighting station-corrected
PRISM by the fraction of hours missing reduced daily mean absolute error
from 0.711 to 0.332 mm. In 30-day gaps it reduced hourly MAE by 11.4%.
It still missed 562 of 808 complete wet spells at the primary wet threshold.
Keep PRISM optional for development. The reduction in daily error does
not establish accurate storm timing or independent predictive skill.

## Data and exposure

The [roster](regional-sites.csv) includes 41 stations in the contiguous
U.S., eight in Alaska and one in Hawaii. The last nine kept the frozen
[bridge estimates](storm-results.md). They contribute 9,292 withheld hours
to the 50-site replay. The tables below compare the 41 covered sites.

Data from the PRISM Climate Group, Oregon State University,
[Data Explorer](https://prism.oregonstate.edu/explorer/bulk.php),
downloaded December 28, 2026 UTC. We requested precipitation only in mm
from the 800 m AN91d grid at the station coordinates, interpolation off.
Four serial requests covered 2019, 2020, 2021 and January 1, 2022.
The [original download hashes](prism-downloads.sha256) identify this
retrieval. New responses can change generation dates. We pin the sorted,
normalized triples separately. All 1,097 Spokane totals matched the
older pilot extraction. Explorer reports requested coordinates. The
check verifies those coordinates and the interpolation setting.

PRISM uses station measurements. Synthetic masks do not remove those
measurements from the gridded product. Target exposure remains possible.
The 41 sites are a development subset and the same cases informed the
follow-up correction. No reserved answers or external benchmark were used.

## Calendar and accounting

The [PRISM day](https://prism.oregonstate.edu/calendar/) labeled D ends
at 12:00 UTC on D. A start at noon belongs to the next label. The
interval from 2019-01-01 08:00 to 2022-01-01 08:00 UTC, end exclusive,
includes leap day. The two partial grid days contain four and 20 hours.
We preserved their original estimates. The remaining 1,095 grid days
per station can be constrained. Local CLIGEN days may differ from these grid
days. No estimate crosses a station's observed support.

- The [audit](prism-audit.csv) reconciles 1,019,056 visible hours, 48,261
  hidden measurements and 11,147 natural gaps at covered sites. The
  hourly score includes every hidden measurement, even on incomplete
  days. Visible observations cannot receive an output row.
- Of 44,895 full grid days, 40,007 were completely observed after masking.
  The other 4,888 had gaps. On 287 of these the visible gauge already
  exceeded the uncorrected grid total. After station correction this count
  rose to 361. We assign zero remaining grid rain
  under the strict constraint and preserve all visible values.
- Daily scoring uses days containing hidden measurements with all 24
  reference hours available. It includes 47,536 hidden hours on 3,380
  days. The 725 remaining hidden hours fall on partial edge days (49)
  or days with natural gaps (676). Daily sums include visible rainfall.
  Hourly volume bias uses only hidden hours.

## Computation

The [first experiment](prism-plan.json) subtracts visible rain from the
grid total and floors the remainder at zero. Strict allocates the remainder
in proportion to the original expected amounts across all missing hours,
including natural gaps. Half gives equal weight to the grid remainder
and the original missing-hour total. Fraction gives the grid weight
equal to missing hours divided by 24. Each change in missing volume
multiplies the original wet odds by the same factor. This can move
hours across the 0.5 wet threshold. A daily total cannot identify the
within-day order of storms. The method preserves the original relative
amounts within a day whenever the new total is positive.

Strict overestimated hidden volume by 19.79%. For the [follow-up](prism-correction.json)
we multiplied each site's PRISM totals by the ratio of measured rain
to grid rain on days with 24 visible measurements. This occurs before
subtracting visible rain. Each site supplied at least 803 training days.
Factors ranged from 0.506 to 1.108 with a median of 0.965. Both the
bridge model and this correction use retrospective visible observations.

## Results on the same 41 stations

[Hourly results](prism-score.csv), [daily results](prism-daily.csv) and
[station comparisons](prism-pairs.csv) use identical keys across methods.

| Method | Hourly MAE mm | Hourly RMSE mm | Hidden volume bias | Daily MAE mm | Daily RMSE mm | Sites with lower hourly MAE |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bridge | 0.0822 | 0.5501 | −0.33% | 0.711 | 2.520 | — |
| Strict | 0.0834 | 0.5432 | +19.79% | 0.410 | 1.658 | 19 |
| Half | 0.0802 | 0.5196 | +9.73% | 0.489 | 1.587 | 24 |
| Fraction | 0.0797 | 0.5367 | +12.40% | 0.371 | 1.543 | 27 |
| Corrected half | 0.0775 | 0.5135 | +3.69% | 0.467 | 1.523 | 32 |
| Corrected fraction | 0.0761 | 0.5249 | +3.78% | 0.332 | 1.291 | 30 |

The small pooled bridge bias hides errors of opposite sign. Mean absolute
station volume error fell from 20.73 to 7.85 mm with corrected fraction.
It improved Brier score at 38 of 41 sites. Daily MAE fell from 1.173 to
0.425 mm on 1,468 wholly hidden days and from 0.356 to 0.260 mm on
1,912 days with some visible observations.

| [Gap length](prism-blocks.csv) | Hidden hours | Bridge hourly MAE mm | Corrected half | Corrected fraction |
| --- | ---: | ---: | ---: | ---: |
| 7 days | 16,754 | 0.0840 | 0.0819 | 0.0829 |
| 30 days | 21,723 | 0.0817 | 0.0755 | 0.0724 |

On 30-day gaps corrected fraction predicted 1,535.05 mm against
1,538.20 mm measured. On seven-day gaps it predicted 1,316.84 mm
against 1,249.80 mm. Corrected half came closer on seven-day gaps
at 1,256.23 mm and had the lowest overall hourly RMSE.

[Storm diagnostics](prism-events.csv) use the existing censoring rules.
Corrected fraction raised wet-hour recall from 51.98% to 52.61% and
precision from 77.39% to 78.51%. Missed complete spells fell from
569 to 562 while false spells increased from 25 to 32. The 99th
percentile on observed wet hours rose from 5.40 to 6.58 mm, still
below 11.40 mm observed. Pooled volume bias and the false spells
preclude adopting this as the default reconstruction.

## Reproducibility

[Timing trials](prism-timing.csv) on the Apple M4 with 10 Rayon workers
measured the sandboxed PRISM adjustment and hourly scoring, including
startup and file reads. Median time was 88 ms across five trials after
warm-up, ranging from 84 to 91 ms. The frozen bridge is cached. Acquisition,
bridge generation, staging, other diagnostics and compilation are separate.
One and ten workers reproduced the forecast manifest and all six reports.
The four initial methods reproduced exactly after adding both corrections.
The original storm, sampled and annual replays passed. Root and locked
release research formatting, Clippy and tests passed. The [source pins](prism-implementation.sha256)
cover this revision. Prior storm source pins describe revision `04bcdcb`.

Independent reviewer `annual_review` checked the tracked plans, code
and aggregate evidence at `20ca7b6` and `f25b255`, including the noon
calendar, masks, volume and fallback. The reviewer verified all 41
calibration factors, paired summaries, hourly and daily counts at
`af4c7be`, `96e7eba` and `1fb382e`. The reviewer flagged ambiguity
about raw and corrected conflicts. We added the corrected count in
`2d2b664` and the reviewer confirmed both totals and unchanged prior
columns. Both use a 1e-8 mm tolerance. No blocking findings. The author
verified live downloads, staging and replay.
