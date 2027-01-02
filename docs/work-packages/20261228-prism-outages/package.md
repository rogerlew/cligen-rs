# Partial PRISM outage validation

Base `9d357b4`. Evaluate the proposed H13 and T14/T13 handoff on
1999-01-01 08Z through 2002-01-01 08Z exclusive. Use the H13 selection
and neighbor rules on 48 continental test targets only. Prefer sites
never used as humidity validation targets, then returning sites on
these separate dates. Require full channel support and at least 85%
visible air, RH and Td. Keep regional and temperature validation targets
excluded. No target replacements or further tuning.

Drop all three PRISM channels together for day labels 3–4, 13–19 and
26 modulo 32 starting at label zero. This deterministic stress test
covers repeated two-, seven- and one-day interruptions. All dates refer
to the 12Z PRISM day end. Neither station masks nor observations choose
outages. Compare intact, physically masked and completely omitted PRISM
on identical reports. Only fit daily T14 on complete local days of grid
coverage. Use T13 for the entire local standard day if either intersecting
PRISM label is missing. Skip masked PRISM values in all calibrations.
H13 uses its original taper for missing Td labels and H9 otherwise.
Include H11 for comparison. Preserve direct reports.

Primary safety checks are error in signed hourly change across air
switches for temperature and across moisture switches for RH, comparing
partial against all-off H13. Use consecutive hidden reference pairs
for the same variable. Average absolute errors within site then equally
across contributing sites. Report paired station bootstrap intervals
(10,000 draws seeded 20261228). A positive lower 95% limit flags a
penalty. An interval crossing zero leaves the direction unresolved.
Report both switch directions, Td, cross-channel changes, hourly
accuracy and complete local day Tmin, Tmax, RH and Td. Intact PRISM
provides a reference. Freeze all forecasts and code before reading
answers. Do not change production defaults or any historical lock.

## Before unblinding

Use national mask 1397b0e217b4e086 with the Gregorian UTC axis
[166568, 192872) from 1980-01-01. The calendar check covers both
endpoints and February 29, 2000. Each station has 26,304 hours within
the channel's observed support. The visibility screen applies over the
whole window, with no assumption of complete months or years. Complete
daily scores require all 24 local standard hours from reports or hidden
truth for that channel and at least one hidden report. Preserve the
original gaps. The [audit](artifacts/audit.csv) records 39,961 blocked
hours per channel.

| GHCNh channel | Visible | Scorable | Natural gaps |
|---|---:|---:|---:|
| Temperature | 1,192,876 | 39,922 | 29,794 |
| RH | 1,192,303 | 39,922 | 30,367 |
| Dew point | 1,191,685 | 39,908 | 30,999 |

Of 95 eligible continental sites, only one was a first-time humidity
target. The other 47 return on separate dates. None was a prior donor.
Use 384 links to 327 distinct donors. All 375 locations have valid
3DEP terrain. As for H13, retain GHCNh air, RH and Td, Open-Meteo
ERA5 air and Td at all sites and precipitation at targets, and PRISM
AN91d extrema and mean Td for continental targets. Full inputs and
masked inputs have separate pinned Parquet and JSON files. Individual
series, labels and forecasts remain ignored. Historical gridded fields
may incorporate target observations.

Per site 342 of 1,097 PRISM labels are missing in the partial arm.
This removes 8,208 hours of moisture coverage and 10,680 hours of
air coverage after accounting for local-day overlap. A partial day at
the window edge uses only the PRISM labels intersecting the window.
Both schedules change 206 times. The [routing table](artifacts/routes.csv)
uses the partial schedule for stratification across all arms, with
HV13 denoting no PRISM, HV14 intact and HV15 partial. Its weight is
the actual H13 contribution from H9. The two primary samples contain
299 air pairs at 44 sites and 312 RH pairs at 46 sites. Treat a
switch as a change of input availability even when both estimates
coincide. Use paired stations with at least one qualifying pair.

The Rust forecasts matched across three ten-worker runs and a single
one-worker run. Independent reviewer `humidity_review` verified the
rule, sample, time axis and 214,485 blind routing checks against base
`9d357b4`. After review we repeated the Td visibility check in
preflight as well as selection. The replay preserved the original
membership and masked inputs. The scoring dry run uses constant labels.
