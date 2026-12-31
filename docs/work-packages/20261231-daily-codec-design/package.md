# Daily climate codec study design

**EXECUTED-COMPLETE** · Design only · 2026-12-31 UTC · `feat/ghcn` from `e56f4f74`

## Scope

Plan historical replay of gap-filled station weather in wepp-forest-rs.
The [roadmap](../../ROADMAP.md#daily-climate-codec-for-historical-replay),
[study plan](../../exec-plans/20261231-daily-codec.md) and
[proposed interface](../../specifications/SPEC-DAILY-CODEC.md) define
the research questions. DC0 is the first study package. No scientific
run, new split, fitting, codec implementation or Forest change here.

## Research basis

- [WEPP technical documentation, chapter 2](https://www.ars.usda.gov/ARSUserFiles/50201000/WEPP/chap2.pdf#page=10)
  explains the compact double exponential and its restriction on the
  fraction delivered before the peak. D0–D2 test onset and shape separately.
- [Huff (1967)](https://doi.org/10.1029/WR003i004p01007) motivates
  normalized cumulative curves. D3–D5 test templates, times at depth
  fractions and adaptive breakpoints against the same chronology.
- [Hershenhorn and Woolhiser (1987)](https://www.tucson.ars.ag.gov/unit/publications/pdffiles/509.pdf)
  modeled event count and timing conditional on daily rain. Here the
  encoder has the chronology, so test the cost of preserving extra starts
  directly before considering any generated timing.
- [Zhang and Garbrecht (2003)](https://www.ars.usda.gov/ARSUserFiles/50201000/WEPP/EvalCligenPrecipParms.pdf)
  examine generated storm parameters and WEPP outcomes. Use separate
  controls for parameter generation and fitting a given observed event.
- [Chen et al.](https://research.fs.usda.gov/download/treesearch/81104.pdf)
  compare temporal representations for a Florida forest road. Pair
  long-term response with individual-event and surface-specific tests
  before generalizing to other conditions.

The earlier [I2 event decomposition](../20261229-hourly-peaks-i2/package.md)
and [A8 profile experiment](../20261230-station-alpha-a8/package.md)
provide development precedents. Regional patterns and timing estimates
from exploratory work are hypotheses. Recompute them with the new
eligibility and clock rules. No previous holdout becomes fresh by changing
the scoring rule.

## Evidence and disposition

**Ran.** Read the private B5 databases with [inventory.sh](inventory.sh).
The [aggregate inventory](artifacts/inventory.json) binds the two release
IDs. The counts below describe span, independently of observational status.

| Network | Stations | Hours | Dates with 24 hours | Partial dates |
|---|---:|---:|---:|---:|
| GHCN | 1,077 | 213,529,709 | 8,895,961 | 2,045 |
| SNOTEL | 652 | 111,898,266 | 4,662,393 | 77 |

Station spans, summed daily support and hourly row counts agree within
each network. Replay via the [concrete steps](../../exec-plans/20261231-daily-codec.md#concrete-steps).
Root formatting, Clippy with warnings denied and tests passed offline
using a temporary Cargo target (256 passed, 10 ignored). The inventory
replay matched byte for byte. All 29 local links in the changes resolved.
Removed the temporary target after the checks.

**Static.** Inspected Forest `43c919f9`, including
`docs/run-files/v1/hillslope.md` and `src/continuous/precipitation.rs`.
A dated breakpoint series and several explicit uniform events can
represent equal depth but have different winter source semantics.
The decoder must preserve source identity across subdivisions.
No consumer run or accuracy inference followed from this inspection.

Author reviewed the planning documents and metadata inventory. No
algorithm, numerical method, assigned grade, model or release changed.
Independent review applies when the scientific packages execute.
