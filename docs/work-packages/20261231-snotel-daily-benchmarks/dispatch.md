# D1 external follow-up, 31 December 2026

The operator clarified the coordinator and fresh runners are ephemeral
for cligen-rs development. Use the project's one-use launch handle and
strict runner instructions. Agent tools share host access. Limit every
real runner to submitting the one registered handle, and sandbox each
station process separately. Never inspect comparator source, historical
invocations, private logs, results or traceback text. No nested development
roles. Use a fresh synthetic agent for each method and panel with the
approved public CLI only. This supersedes the previous isolation hold for
this dispatch. Preserve its record.

Keep every D1 key, metric, tolerance, mask and forecast hash fixed.
For each panel try the whole sample first. If an entire batch fails,
predeclare four disjoint groups by fraction of complete visible station
days (ascending NTILE(4), ties by station ID). Use identical inputs and
the same acceptance conditions in every group. No further divisions.
No prediction-based exclusions.

Use the D1 calendar and visible fields, metadata and the other weather
channels from the cached ERA5 cells. Never supply the target grid, controls,
station aliases or RH. Supply gridded mean dew point, rain and non-target
fields among temperature extrema, solar energy and wind. Match fixed offsets,
temperature and dew point at hour start, precipitation already shifted from
interval end, solar at the following hour and average wind components at both
ends. Require 24 distinct hours. Synthetic preflights use the same daily
units. Only the station-sourced fields are outcomes. Benchmark access
differs from Rust including hourly context and gridded target access.

Run up to ten processes with 300 seconds per station. Record public request
identities before launch and keep unsuccessful attempts. Record wall time
including launch, conversion and station I/O, median and nearest-rank p95
and separate scorer time. Use full chronological output checks and the D1
gate. Only publish successful matched cohorts.

## Calendar availability amendment, before scoring

The first full temperature run failed before scoring. The public
[weather input guide](https://ryanpmcg.github.io/WEPPCLIFF-Python/03-preparing-your-own-weather-data.html)
documents a complete-year convention. The D1 panel includes partial
endpoint years. Before any subgroup scoring, retain the four availability
groups and split each by whether the first and last calendar dates are
January 1 and December 31. Record the complete-calendar batches as 1–4
and remaining batches as 5–8. Preserve every original day and all nonempty
strata. Do not assume any particular cause for a failed batch. The first
registration also serialized the second field count as a string. Use
integer counts in all subsequent requests. No change to the score.

## D2 full-calendar transport, before scoring new batches

The D1 full solar attempt reached scoring but its output failed the
calendar or format check. For a fresh full-panel attempt, use the
documented daily CLI format with calendar years from January 1 of
each site's first year through December 31 of its last year. Blank
every station field outside the original record. Supply only the same
ERA5 auxiliary fields for padding. No scored key, station observation,
native forecast or station support changes. Require exact output on
the entire padded calendar. Retain D1 availability group membership.
Use D2 for further subgroup runs if a full attempt still fails. The
initial failed temperature group is retained separately.
