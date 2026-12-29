# 50-station CLIGEN parameter pilot

Start on `feat/ghcn` at `7134927`. The operator requested a pilot of
about 50 stations. Use exactly 50 development targets. The five
examples in the [record inventory](../20261229-station-records/package.md)
were too narrow a scope. Use actual station dates within 1996–2025
and never impute beyond the support of a station element.

## Selection before reconstruction

Use the national development precipitation IDs with joint rain and
temperature support. Require individual eligibility for both of those
fields, dew point, humidity and wind speed, plus a direction history.
For this pilot prefer a long overlap by requiring 20 whole local years
inside the six-element span. This is a sample design choice. Shorter
records remain valid candidates for other builds.

Take the 14 development sites passing the direction screen first.
Fill the remaining places in descending order of the fraction of hours
with both speed and direction present inside the six-element overlap.
Break ties by longer overlap, higher joint rain and temperature availability,
then station ID. Measure availability using the union of gap hours.
Retain the screen results, especially at stations where wind direction
requires review. Neither a missing direction nor an hourly coincidence
alone establishes a calm or a matched vector.

This is a feasibility sample. Do not use reserved measurements, answers
or station performance scores for selection. Keep the stations fixed
through reconstruction and report incomplete cases explicitly.

## Selected roster

The [50 pilot stations](artifacts/pilot.csv) span 28 states including
Alaska and Hawaii. The original five examples are included. The separate
[50-station weather experiment](../20261228-ghcnh-imputation/artifacts/regional-sites.csv)
shares 14 IDs with this roster. That earlier study chose stations for
rain and temperature. This pilot also needs enough information to
estimate monthly wind statistics.

Of the 202 joint targets, 159 are in the precipitation development set.
64 meet the five screens and have some recorded direction history. One
has fewer than 20 whole local years in the common span. Of the remaining
63, 50 enter the pilot. All 50 have a supported I0 Fullhart coefficient.
The six-element span matches the core precipitation and temperature
span for each selected station, with 20–28 whole calendar years. This
does not imply that any particular hour is complete.

The roster lists inclusive fixed local hour starts, offsets from UTC,
whole calendar years in each span and percentages of hours with observed
rain and temperature or with both wind fields. These are source coverage
counts before artificial masking. Shared wind availability ranges from
71.144% to 95.894%. Median availability is 85.893%. The direction screen
uses the full direction series and its own endpoints. The paired wind
percentage uses only the six-element overlap in the parameter window.

## Execution scope

- Use all 50 IDs when staging the pilot. Preserve the actual record dates,
  observed and reconstructed support and variable-specific masks. Keep
  solar forcing coverage separate from the six GHCNh elements.
- Fourteen stations pass every source screen. The other 36 fail only the
  original direction coverage threshold of 90%. Their direction series
  are absent from the standard screened inputs. Audit simultaneous
  reports, recorded calms, variable bearings and true gaps following the
  [wind study](../20261228-wind/package.md). Verify directional sample
  support by month before computing the 16 wind sectors. Keep failed
  cases visible in the pilot report.
- Run the [parameter workflow](../20261229-station-records/package.md#remaining-work-for-a-pilot)
  across the roster. Report each file's construction, readback and climate
  check separately. The current work selects the sample only.

## Replay

From the repository root run `bash research/ghcn-rs/station-records/pilot.sh`
with the national DuckDB metadata, the documented station records and
the [I0 cache](../20261229-hourly-peaks/package.md). The script verifies
the I0 receipts, selects development IDs, checks all support conditions
and compares the resulting roster byte for byte. It uses no meteorological
values from the masked series.

## Review

Independent reviewer `continuity_review` checked the selection against
`7134927` by merging gap intervals and reproducing all 50 ranks, record
dates, year counts and availability measures. No blockers. The author
verified roster replay and confirmed that the 36 review stations passed
the other national direction criteria. Formatting, Clippy with warnings
denied and tests passed in the root and research workspaces.
**Roster complete. Parameter construction remains open.**
