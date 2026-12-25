# B3.9 · Independent precipitation evidence screen

## Metadata only

A match to a normal roster alone cannot establish use by a daily run.
Check the B1/B2 298 fit, 76 calibration and 35 evaluation identities
against the PRISM Group at Oregon State University 800 m US daily
precipitation station inventories. Use the 15th of one month each year
1991–2020, cycling January through December starting in January 1991.
This is a deterministic search for evidence of exposure, never an
estimator of rates of use. Do not choose days by rainfall or add dates
based on results. Record release agreement with B12-1, hashes and
network-qualified matches using the same COOP, WBAN and ASOS aliases.
Use only station inventories and run metadata from the provider ZIPs.
A match flags a possible dependence even when no local weight is known.
A miss does not qualify a gauge. No inference about values or errors.

[Hirsch-Schantz et al.](https://doi.org/10.1002/jeq2.70236) identify
15 Riesel gauges outside grid development. Use Table 1 as published,
cross-check USDA descriptions and coordinates, look for in-window GHCN
precipitation inventory positions and PRISM precipitation inputs within
1 km (B1 threshold, a proximity warning only). Check all 12 archived
1991–2020 normal rosters plus the same daily sample. Count distinct
400 km blocks, distance to fit sites, proximity to other roles and
native cells. Preserve missing metadata and potential instrument or
location changes. Do not treat listed years as complete. Keep the
published results separate from any B3.8 outcome.

## Prospective qualification

Require documented identities, dated positions and instruments, source
time boundaries, units, trace flags, non-infilled days and affirmative
exclusion from the inputs of all three products and shared upstream
feeds for the relevant versions, fields and dates. Resolve aliases
and near matches. An inventory search alone cannot establish exclusion.
Review geographic overlap against the frozen B1/B2 assignments, including
the 50 km buffer. Do not add a gauge to a reserved partition.

Before any outcome access, pin a new eligible dataset, calendar receipt,
masks, coefficient artifact and scoring implementation. Freeze the two
B3.8 shifts per threshold on the existing development sample only,
never on new gauges. Use B3.5 as comparator. Use the [B3 masks and
scores](../../../specifications/SPEC-US-2027-B3.md) on 1991–2020 at the
documented point coordinates with matched complete source months.
Keep native date labels, Daymet leap-year December 31 omissions, no
pairs across gaps, and require ≥10 eligible instances per month, ≥30 wet
days, ≥30 transitions from each state and positive wet variance.
Report station exclusions and all seven errors. Annual diagnostics
require twelve months. No inferences from calendar coverage alone.

Retain [the B3.8 tests](../../20261224-us-2027-b38/artifacts/design.md)
at >0 and ≥1 mm before and after readback, requiring ≥10 independent
geographic blocks per endpoint, ≥2% combined improvement, majority of
blocks improved and no increases above 5% MAE or 10% p95 per endpoint.
One watershed can support a local diagnostic only. It cannot yield a
national pass. No tuning, station promotion or threshold changes based
on any qualifying outcomes. This screen cannot authorize data access.

## Supplemental metadata check

After reading the 30 package headers and before counting overlaps,
all 30 .info.txt files reported an81 and D2. The [provider's account,
AN daily](https://www.prism.oregonstate.edu/documents/PRISM_datasets.pdf)
places the switch to Norm91m predictors in January 2021. Check all
twelve archived [Norm81m precipitation inventories](https://data.prism.oregonstate.edu/archive/normals/us/1981-2010/800m/ppt/monthly/)
with the same criteria. Keep these separate from the original M4 check.
Do not change sampled dates or infer the exact vintage used in any cell.
