# Independent promotion review of 2027.b6.7

**Recommend the existing B3.8 candidate for provisional, opt-in use for
1996–2025 normals. Keep public distribution on hold until the publication
items below are resolved. Retain the 2015 default.** The review found no
reason to change the candidate files, weights or grades.

The candidate is already the recommended updated-period snapshot in the
[notebook](../../../../tools/pages/static/releases.html#L23-L36). The
[roadmap](../../../ROADMAP.md#L123-L133) leaves hosted publication open.
No independent calibration or stochastic generator promotion follows.

## Before publishing

1. **Give users a replay path that works for this version.**
   [Versions](../../../../tools/pages/static/releases.html#L226-L239)
   still links to f26595c, whose adapter recognizes only the first three
   snapshots. The [current adapter](../../../../tools/us2027_b6/project.py#L14-L28)
   recognizes all eight and requires the exact pinned executable. Document
   how to obtain and verify it and the packages. Repeat a clean consumer
   replay using the instructions users will receive.
2. **Qualify the actual publication path.** The
   [old deployment instructions](../../20261224-us-2027-b5a-b6/artifacts/replay.md#main-only-publication)
   describe two archives. The [build](../../../../tools/pages/notebook.py#L219-L256)
   expects eight. Reconcile the [recorded distribution scope](../../20261224-us-2027-b5a-b6/artifacts/rights.md)
   with the exact current exports and added site summaries. Keep the
   comparison data and reference ranges in the private review build.
   Use the [main-only workflow](../../../../.github/workflows/pages.yml)
   and verify all eight downloads, station routes and clean replay.
   [Run 51812569499](https://github.com/rogerlew/cligen-rs/actions/runs/51812569499)
   passed the public check on main at 5866257. Its build and deployment
   jobs were skipped. The repository API returned no matching ready
   variable or isolated runner on 25 December 2026.
3. **Correct the description of regional coverage.**
   [Regional normals](../../../../tools/pages/static/regions.html#L97-L118)
   describes common daily dates. The current product summaries instead
   use [complete native months](../../../../tools/us2027_b310/native_series.py#L43-L58)
   and [product-specific exposure](../../../../tools/us2027_b310/available.py).
   The earlier and updated comparisons share stations. Explain the
   restricted geographic sample, especially in California and Nevada.
4. **State what changed for fire applications.** Next to the release
   recommendation, identify the twelve updated parameters and the
   continued historical half-hour intensity, time-to-peak and wind inputs.
   Keep the [single-source and historical distinctions](../../20261225-us-2027-single-source/package.md).
   Explain that a 30-year window does not guarantee 30 overlapping valid
   years at every cell. Users should examine individual months, parameters
   and location warnings at their fire site.

The [station registry](../../../specifications/SPEC-STATION-DB.md#L154-L163)
has a separate decision. Bare sync selects all registered collections.
Adding this snapshot there would require a crate release and an explicit
solution for opt-in selection.

## Scientific evidence

### Regional normals

The climate reviewer reconstructed all 1,040 regional and national
monthly and annual candidate values for .2 and .7 to 0.00005 display
units. The [paired comparison](../../../../tools/us2027_b310/regions.py#L61-L113)
answers a narrower question than a summary of all currently usable sites.

| Station selection | Stations | Mean annual precipitation | Mean annual wet days |
|---|---:|---:|---:|
| Paired contiguous US | 2,416 | 893.68 mm | — |
| Current complete contiguous US | 2,618 | 862.52 mm | — |
| Paired California and Nevada | 30 | 396.64 mm | 71.62 |
| Current complete California and Nevada | 196 | 506.95 mm | 56.91 |

These are equally weighted site summaries. The differences above reflect
which stations enter the comparison. No trend or observational bias can be
inferred from them. Keep the paired view and disclose the regional counts.
The [B3.8 development result](../../20261224-us-2027-b38/artifacts/results.md)
belongs to the earlier fit study. Its +12.21 mm annual precipitation error
and 6.76% increase in the upper tail of wet-day mean error above zero do
not describe the current window. The [B3.9 exposure review](../../20261224-us-2027-b39/artifacts/results.md)
precludes independent validation claims from the existing split.

### Dew point and station selection

The [41 development sites](../../20261225-us-2027-dew-point/package.md#L32-L55)
have 10–19 qualifying years per calendar month. The new blend reduced
mean absolute error from 0.927 °C to 0.236 °C versus .6. PRISM alone
achieved 0.208 °C. The blend had smaller absolute bias and lower RMSE
than PRISM alone. Removing a comparator can narrow the spread, so
825 station grade improvements do not measure gains in accuracy.

The [coverage record](../../20261225-us-2027-dew-point/artifacts/coverage.json)
shows 383,945 of 384,753 estimated cells with 30 overlapping years.
The 808 exceptions include 448 temperature and 360 solar cells with
27–29 years. Of 2,765 records, 92 lack a resolved export, 51 are
single-source and one is entirely historical. The remaining 2,621
have station agreement grades.

Of 1,251 A stations, 1,160 have one or more F cells and 818 have
at least one F dew-point month. This follows the
[station rule](../../../specifications/SPEC-US-2027-AGREEMENT.md#station-grade),
which counts severe original screening flags. Review the month and
parameter for the fire site even at an A station.

## What the faithful generator produced

One 30-year, burn-zero sequence per packaged station yielded 29,288,061
daily records. The [aggregate diagnostic](transfer.json) weights all
2,673 exported stations equally, including single-source and historical
records. That population differs from both regional cohorts.

| Annual metric | Stationary target | Printed output | Mean difference | Mean absolute difference | P95 absolute difference |
|---|---:|---:|---:|---:|---:|
| Precipitation | 870.41 mm | 853.28 mm | −17.13 mm | 18.82 mm | 56.82 mm |
| Days above zero | 101.01 | 100.27 | −0.73 | 0.95 | 2.37 |

The precipitation departure was −1.97% of the mean target. The target
uses printed station parameters and each month's stationary wet fraction.
Month-to-month carryover, rounding and the random realization can affect
the difference. It cannot be combined with an earlier observational
comparison to cancel or confirm a bias.

The runs exhausted quality retries 18,476 times across 1,582 stations.
These warnings span all parameters. The earlier [ten-year check](../../20261225-us-2027-dew-point/artifacts/smoke.json)
used a shorter horizon. All current station files retain legacy storm
intensity, timing and wind inputs. Before claiming performance for
post-fire erosion, examine transfer across burns, wet and dry regions,
storm intensity and timing, then assess erosion sensitivity with appropriate
evidence. Keep the existing [A4d disposition](../../20261224-a4d-stochastic-evaluation/artifacts/results.md)
separate from this station decision.
