# Do reported observation times make daily precipitation controls more reliable?

Protocol frozen before scoring · feat/ghcn from 22b48c64 · 2026-12-30

Use the [combined development fixture](../20261230-ghcn-rain-combined/package.md) unchanged. This is a follow-up on known data. Keep WEPPCLIFF-Python MICE as the operational baseline on the exact 48-station panel via its released aggregate receipt. Recheck the case counts, observed totals and native scores. Do not rerun the comparator or access its private predictions. Use D5 (same-date controls) and S5 (estimated offsets) to isolate clock effects on the larger native fixture.

## Inputs and calendar

Reuse the 1,496 five-year records with 20–<90% coverage inside the hourly station bounds in 1996–2025. Fixed local standard dates use 24 interval starts. UTC keys count hours since 1980-01-01. Check 65,568,840 slots, 36,339,874 accepted before the additional spike removal, 33,774,311 visible and 2,565,562 hidden measurements. Preserve natural gaps and the original 1/6/12/24-hour schedule. No month or year is required to have complete observations. For block scores require full hidden support, and for daily scores also require the original 24 measurements. Test leap days, overlaps and record boundaries. The fitter never reads the key files.

Join the 1,564,473 screened daily reports to [NOAA by-station data](https://www.ncei.noaa.gov/pub/data/ghcn/daily/by_station/) by station and date. Require identical tenths of a millimetre, measurement and source flags and clear quality flag. [NOAA defines OBS-TIME](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme-by_station.txt) from station history. It is a [local time](https://www.ncei.noaa.gov/pub/data/cdo/documentation/GHCND_documentation.pdf#page=3), with uncertainty about individual readings and daylight saving. Use the station's fixed clock as a hypothesis. Do not infer a time from TOBS, which measures temperature.

## Test and decision

Leave the 64 stations already passing D5 intact. At remaining sites test O5 using a whole-hour cutoff from 01 through 23 on the stated date. For example, 0700 covers the previous day's 07 through today's 06 inclusive. Ignore blank, ambiguous, fractional and midnight times for this extension. Require full in-record windows and exclude both overlapping candidate windows at changes of schedule. Group by station, source and cutoff. Use the same fully visible three-day spans as S5, ≥30 informative windows (rain in either series), ≥80% within max(1 mm, 10% of daily amount), and lower absolute error summed over all visible triples than the same-date total. O6 tests ≥95% agreement on the same comparisons as a sensitivity check.

Subtract visible rain and distribute the remainder with the existing C5/F4 estimates, then ERA5, gauges or uniform weights if needed. Preserve D5 when controls conflict with visible rain or are unavailable. Preserve all measurements. No correction crosses the five-year record boundary.

Compare mean station-level partial-block depth MAE against D5 and S5 at sites receiving O5 on any complete partial block. Resample stations within network 2,000 times. Report pooled hourly errors including incomplete blocks, bias, daily peaks, natural support and conflicts. Check whether reductions in depth error come at the cost of systematic excess rain, especially on short outages. No production or grade changes.

### Targeted panel amendment before inspecting errors

None of the original 48 sites received new controls. Preserve that check and add a separate operational comparison to WEPPCLIFF-Python 2.1.1 MICE for the affected population. Before examining the error tables, take the first 48 sites by SHA-256 of `obstime-panel-v1/` plus station ID among stations with a valid elevation and at least one accepted new window, including natural gaps. Use all original hidden measurements there. Freeze O5, identical masks and [combined predictor privileges and scoring](../20261230-ghcn-rain-combined/package.md) for the isolated request. Do not select sites using answer values, score or improvement.

### Exploratory response to short-gap errors

O5 increased absolute depth error for one-hour outages. It improved it for longer outages. Test a single O7 sensitivity on this same development fixture, without changing the frozen external request or selecting a threshold. On each accepted extra 24-hour window, mix O5 with the original D5 using weight m/24 on O5, where m counts **all** missing hours in the reporting window as seen by the fitter. Thus one missing hour receives 1/24 of the correction, and a wholly missing window receives the full correction. The rationale is to reduce the impact of uncertain daily totals when very little of the window needs reconstruction. This sacrifices exact conservation of the additional daily totals. The original aligned controls are unchanged. Evaluate depth, signed excess, daily peak and hourly errors, including the same one-hour subset. Treat this as exploration requiring separate confirmation, with no tuning on the result.
