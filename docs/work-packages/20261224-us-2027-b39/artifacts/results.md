# B3.9 · Independent precipitation qualification remains open

**No national score.** The [B3.8 gains](../../20261224-us-2027-b38/artifacts/results.md)
describe development performance. Every withheld candidate has a PRISM
precipitation exposure warning in the historical predictor inventories
or daily sample. A separate watershed offers a promising local test
once siting and upstream data paths are resolved. No gauge outcomes
were opened. B3.5 remains the development baseline.

## Correcting the predictor period

The B1/B2 Explorer export says AN91d. That is the service label, not a
record of which predictor climatology generated every historical day.
The [PRISM Group at Oregon State University, AN daily section](https://www.prism.oregonstate.edu/documents/PRISM_datasets.pdf)
places the transition to Norm91m predictors on 1 January 2021. All
30 sampled 800 m precipitation packages have an81 and D2 in their
run metadata. The 1991–2020 analysis window and extracted values remain
unchanged. The earlier M4 normal matches measure potential overlap with
the newer product. Do not cite them as direct use in the historical run.

## Which gauges might the grids already know?

| Role | Candidates | Norm81 | Norm91 | Sampled daily | Dated and nearby | Norm81 or sampled daily |
|---|---:|---:|---:|---:|---:|---:|
| Development | 298 | 296 | 294 | 269 | 268 | 298 |
| Calibration | 76 | 76 | 76 | 72 | 71 | 76 |
| Evaluation | 35 | 34 | 35 | 31 | 30 | 35 |

Each column counts distinct candidates with at least one match.
Use all twelve monthly precipitation rosters from the
[1981–2010 archive](https://data.prism.oregonstate.edu/archive/normals/us/1981-2010/800m/ppt/monthly/)
and all twelve pinned B1/B2 1991–2020 lists. [PRISM's inventory guide](https://prism.oregonstate.edu/faq/)
explains the run input lists. The daily sample uses one date per year,
rotating months as [specified before matching](design.md). The release
inventory matched the pinned B12-1 digest before and after retrieval.
The normal archives establish potential exposure, without establishing
a particular predictor build or local influence.

Match on exact text and network using catalog and historical COOP,
WBAN and ASOS identifiers. Across the older inventories 9,304 rows
lack keys. Keep those coordinates for proximity only. An independent
reverse join reproduced all 30 sets. The supplemental dated check
also requires an active NOAA metadata interval with a GHCN ID and a
position within 1 km on the roster date. Of 111 withheld candidates,
103 have daily matches and 101 pass the stricter screen. All eight
with no sampled daily match occur in the older normal inventories.
No match proves a local weight. A nonmatch cannot prove exclusion.

## An alternative at Riesel, Texas

[Hirsch-Schantz et al. (2026), Table 1](https://doi.org/10.1002/jeq2.70236)
report 15 gauges outside gridded product development. At their published
coordinates the nearest precipitation point in the in-window NOAA
inventory is 16.23 km away. The nearest listed PRISM input in the
sampled daily and two normal collections is 13.41 km away. Neither
coordinate set has a 1 km warning. The minimum distances to a B1/B2
fit, calibration and evaluation location are 140, 250 and 453 km
respectively using paper coordinates and the closer of each catalog
or gauge position. These screens do not rule out undocumented feeds.

| Grid | Cells at paper positions | Cells at USDA positions | Gauges changing cell |
|---|---:|---:|---|
| PRISM | 7 | 8 | RG PLT, RG70, WXYRD |
| Daymet | 7 | 8 | RG PLT, WXYRD |
| gridMET | 3 | 2 | RG PLT |

The [USDA index](https://www.ars.usda.gov/plains-area/temple-tx/grassland-soil-and-water-research-laboratory/docs/riesel-rainfall-subdaily-data/)
links 69 with the weather yard and W9 with the plots. Treat those
as proposed crosswalks. The coordinate differences are 183 m at WXYRD,
538 m at RG PLT and 62 m at RG70. They could reflect different equipment,
epochs, rounding or an incorrect pairing. Do not choose by model fit.
Use the B1/B2 geometry, treating both sets as WGS84 scenarios pending
datum confirmation. All sites are in block −1/2, shared with three
development candidates, under either scenario. The watershed supplies
no new geographic block. Even a confirmed independent gauge here could
only support a local diagnostic. For a future local test lock the existing
B3.8 fold excluding that block before accessing outcomes. Report the
prior model selection on the same development geography.

The study describes a shift to automated measurements in 2001. ARS
flags [84A in 2011–2013](https://www.ars.usda.gov/plains-area/temple-tx/grassland-soil-and-water-research-laboratory/docs/rainfall-records-for-raingauge-84a/).
All 15 year-link lists stop before 2020. These links describe availability
of files, not completeness of daily observations. [USDA points to STEWARDS](https://www.ars.usda.gov/plains-area/temple-tx/grassland-soil-and-water-research-laboratory/docs/riesel-metadata/)
for site history. That service was unreachable during this audit.

## What could change the decision?

Obtain the [metadata listed here](request.md) before opening outcomes.
Trace [gridMET](https://www.climatologylab.org/gridmet.html) through
PRISM and [NLDAS-2 gauge and radar inputs](https://ldas.gsfc.nasa.gov/faq/NLDAS).
Check [Daymet precipitation station inputs](https://doi.org/10.3334/ORNLDAAC/2132)
for the relevant version and aliases. The paper is evidence in favor
of local independence. It does not document all upstream paths for our
specific vintages. National qualification requires at least ten eligible
blocks per endpoint and the unchanged [prospective tests](design.md).
No role, grade, archive or fitted parameter changed.

[Metadata and masks](screen.json) · [Dated check](dated.json) · [Reproduction](replay.md)
