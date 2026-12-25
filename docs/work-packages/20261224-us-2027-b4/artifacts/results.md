# B4 results · US 2027 provisional station archive

**Ready for B5 geographic transfer work under a new prospective plan.**
B4 provides stable identities, both B3 passes and fixed comparison rules.
No new point evidence was acquired. The independence and A4d-STOCH holds
remain in force. No deployment or generator integration occurred.

[Local preview and replay](replay.md) · [Independent review](review.md) ·
[Agreement reference](../../../specifications/SPEC-US-2027-AGREEMENT.md) ·
[Contract](../../../specifications/SPEC-US-2027-B4.md)

## What changed

The selected B3.1 pass halves gridMET's share of the PRISM/gridMET
rain family from one half to one quarter. It leaves Daymet's family
mass and the temperature, solar and dew-point rules unchanged.
Agreement uses the same 2027 reference on both passes. C denotes
typical discrepancy for the selected reference. No filtering or
re-ranking determines these grades.

| Grade | Stations first | Stations selected | Field-months first | Field-months selected |
|---|---:|---:|---:|---:|
| A | 306 | 294 | 38,247 | 38,192 |
| B | 557 | 564 | 76,317 | 76,141 |
| C | 1,007 | 1,013 | 152,386 | 152,379 |
| D | 561 | 556 | 76,056 | 76,141 |
| F | 241 | 245 | 37,900 | 38,053 |
| E | 1 | 1 | 4,006 | 4,006 |
| U | 92 | 92 | 13,248 | 13,248 |
| Total | 2,765 | 2,765 | 398,160 | 398,160 |

[Station pairs and monthly codes](summary.csv) and [national comparisons](national.json)
include all 144 candidate slots for each exact filename. The station
grade uses the number of original D warnings divided by the number of
estimated slots. The median ratio was 11/72 among 2,672 selected-pass
stations with estimates. The heatmap instead compares each score to the
four fixed maxima for its field and month. The B3 screening flags use
separate absolute and support rules. A favorable relative grade can
coexist with a severe screening warning.

| Comparison | Promoted | Demoted | Same graded | Same E/U | Entered, left or changed E/U |
|---|---:|---:|---:|---:|---:|
| Station | 55 | 75 | 2,542 | 93 | 0 |
| Field-month | 3,089 | 3,761 | 374,056 | 17,254 | 0 |

No station denominator changed. The two passes share the same 380,906
eligible slots, year masks, source membership and diagnostic availability.
Both history-only and unresolved counts were preserved. The [B3 results](../../20261224-us-2027-b3a-b3b/artifacts/results.md)
report 995 improved and 1,156 worsened original screening flags. Those
figures answer a separate question from the 3,089 and 3,761 above.

### Where the changes occur

All movement occurs in precipitation. The table aggregates the 12
monthly groups per field. Each mean uses the number of matched slots
as the weight for its monthly mean. Scores are dimensionless. The last
two columns use absolute fit errors in mm, skew or probability fractions.

| Field | Promotions | Demotions | Score first | Score selected | Fit MAE first | Fit MAE selected |
|---|---:|---:|---:|---:|---:|---:|
| Wet mean | 291 | 315 | 1.932 | 1.934 | 0.6754 | 0.5905 |
| Wet SD | 953 | 824 | 1.265 | 1.262 | 1.4962 | 1.3385 |
| Wet skew | 703 | 1,179 | 1.437 | 1.451 | 0.3469 | 0.3295 |
| Wet after wet | 856 | 853 | 2.243 | 2.240 | 0.0514 | 0.0425 |
| Wet after dry | 286 | 590 | 1.215 | 1.220 | 0.0135 | 0.0130 |

The 2,581 fit comparisons per field and the 31,414 estimated catalog
slots per field describe different populations. The score can increase
as fit MAE falls. For instance, mean absolute split-period skew changes
rose from 0.7501 to 0.7660 over 31,403 paired slots, while fit MAE
decreased. The score uses the largest available scaled discrepancy and
also reflects product disagreement. These movements do not establish
independent accuracy or uncertainty coverage.

## Evidence and handoff

* [Verification](verification.json) confirms all 144 sample counts
  and 576 exact cutoffs from the selected pass. Each inclusive cut
  matched one score per group. Boundary tests cover equality and
  immediately adjacent binary64 values, the 29/144 station tie,
  malformed scores, altered tables, E/U changes and a future improvement
  with three promotions and no demotions.
* [Replay](replay.json) matched all 16 DuckDB tables, including 696,780
  detailed rows, 218,435 historical rows and 2,765 station documents.
  Separate builds had different physical file hashes. Verify the exact
  archive using its own detached identity. Rebuilding both sites from
  one archive produced identical files.
* [Full parity](parity.log) covers every primary slot on each station
  page. [Local full](site.log) and [summary](public.log) browser
  exercises passed. The map includes 2,757 markers. Eight Pacific
  locations with hemisphere conflicts remain searchable with warnings.
  No unsupported correction was made.
* B5 can freeze transfer and simulation designs. Keep the 76 calibration
  and 35 evaluation point series sealed until separately authorized.
  Roster overlap, unresolved siting, missing diagnostics and sparse
  matched records remain material. Before independent calibration
  require qualified references and prospective interval coverage,
  maximum useful width and absolute error criteria. Keep generator
  error and simulation variability separate. B6 still owns distribution
  review, deployment, compatible exports and project replay.
