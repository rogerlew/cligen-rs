# Station record dates for the 1996–2025 parameter window

The operator accepts shorter station records with documented dates and
years of support. Treat 1996–2025 as the target window for station
parameters. Keep the 1980–2025 observed-run window separate. Preserve
each element's first and last accepted observation. Only fill internal
gaps. Never extend a station to reach a nominal year count.

On `feat/ghcn` from `fc85c97`, inventory the national GHCNh screen's
202 joint temperature and rain targets using only quality and gap
metadata. No holdout values, model fitting, data extraction for
generation or station issuance. Use the existing I0 convention of a
fixed January 2025 UTC offset per site. Clip to local hours starting
1996-01-01 00:00 through 2025-12-31 23:00. Include all leap days.
Report span, joint observation and complete-year counts separately.
A January–December span can still have internal gaps.

For each future station file, publish the actual dates used, whole
local years included, partial endpoint periods, observed and imputed
support by element and calendar month, source and method with the
station ID. Use record 2 of the [legacy format](../../specifications/SPEC-PAR.md)
for the count of whole local years supported by the final core record.
This counting convention leaves partial years available for supported
monthly statistics. Keep exact dates in the station inventory and
sidecar. Report different support for wind, solar, dew point and
intensity explicitly. The inventory here precedes reconstruction.
It cannot establish which years will ultimately be usable.

## What the current archive supports

[Station inventory](artifacts/station-records.csv) ·
[Element spans](artifacts/element-spans.csv). Timestamps are inclusive
hour starts in fixed local standard time. This is a metadata inventory
across the national screening roles. It does not authorize access to
reserved observations or promote a station to production.

Of 202 targets, 139 cover at least 20 whole local calendar years.
27 touch all 30 years, each with 28 whole years in the common span.
The earliest common start is April 26, 1996 at 23:00 local time.
118 targets have no completely observed joint year. Track
reconstruction explicitly and retain shorter
stations. Across all targets, 38,569,472 of 39,857,321 hours in the
shared spans have both measurements before artificial masking.

| Field | Meaning |
|---|---|
| `first_local`, `last_local` | Intersection of the accepted precipitation and temperature spans within the window |
| `first_joint_observation`, `last_joint_observation` | First and last actual hours with both measurements. At 11 sites a gap in one variable affects a boundary. |
| `years_touched` | Calendar years intersecting the span, including partial years |
| `years_with_joint_observations` | Years with at least one simultaneously measured hour |
| `whole_years_in_span` | Years with all expected hours inside the span, allowing internal gaps |
| `gap_free_observed_years` | Whole years with both measurements present every hour before filling |
| `missing_joint_hours` | Hours missing one or both measurements within the span. Count overlaps once. |
| `six_eligible` | All six GHCNh fields pass their individual screens. Solar radiation requires separate support. |

At 19 stations all six elements qualify individually. Nine cover
1997–2024 for all six. The development gauges at Youngstown–Warren,
Omaha, Kansas City, LaGuardia and Fargo are examples for a continental
pilot. These span checks do not certify complete observations, wind
direction sample sizes, solar coverage or monthly statistics.

## Remaining work for a pilot

Run the selected reconstruction routines together in Rust over each
station's supported period, preserving observed hours and the mask of
filled values. Check local-day grouping, including year boundaries.
Compute wet-day moments and transitions, temperature extremes, dew
point, solar energy and sector-specific wind statistics. Use the
[station peak decision](../20261229-hourly-peaks-i7/results.md) for
supported Fullhart coefficients. Flag experimental I3 TimePk estimates
and document the six-hour precipitation and storm-type sources.
Keep the [R2 event experiment](../20261229-rate-validation/results.md)
separate. Render fixed-width records in Rust, parse them back and
check a generated climate run before scaling up.

## Replay and review

From the repository root run `bash research/ghcn-rs/station-records/replay.sh`
with the [national archive](../../specifications/SPEC-GHCNH-NATIONAL.md)
and [I0](../20261229-hourly-peaks/package.md) timezone dependencies.
The script uses the national target list, the station metadata, quality
spans and gaps. It checks both published tables and leaves the annual
Parquet and JSON receipt under ignored `raw/`.

Independent reviewer `continuity_review` checked the inventory against
`fc85c97` by independently merging gap intervals and complementing
the covered hours. All 4,650 station-year rows and 202 station summaries
matched. No blockers.
The author verified both receipts. Formatting, Clippy with warnings denied and tests passed in the root and research workspaces. **EXECUTED-COMPLETE for inventory.**
