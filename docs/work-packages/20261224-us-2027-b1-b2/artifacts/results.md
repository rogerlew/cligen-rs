# Can B3 calibrate uncertainty independently?

**No. Use the harmonized records for development only.** All 76
calibration and 35 evaluation candidates match identifiers in PRISM's
precipitation and both temperature normal input rosters. Point coverage
is sparse even before considering that dependence. Geography can test
transfer across regions. It cannot establish that a withheld gauge was
absent from the predictors.

**Ran 2026-12-24 UTC** · [Reproduction](replay.md) ·
[Source evidence](sources.md) · [Independent review](review.md) ·
[Machine checks](verification.json)

## Station reconciliation

[All 2,765 rows](stations.csv) retain their catalog values, fixed-column
coordinates, file digests, NOAA linkage, terrain and disposition.
There are 2,764 distinct numeric codes. The state column contains
`..` throughout. Use the exact case-sensitive filename as key.

* Washington Reagan occurs under both DC and VA with code 448906.
  Both records are retained and excluded from independent partitions.
  Painter, VA has catalog longitude −75.82° and header −75.78°.
  The extraction uses the catalog. Angwin, CA agrees internally but
  lies 174.78 km from the NOAA point. All eight PI entries have a
  hemisphere conflict against NOAA, seven in longitude and Pago Pago
  in latitude. No coordinate was repaired.
* The reported duration is 40 years for 2,749 entries, 39 for ten,
  41 for five and 37 for one. None supplies the target period bounds.
  Use the 2015 parameters as historical references only.
* [19,555 dated history rows](epochs.csv) include 130 reverse links
  found through GHCN identifiers. Only 2,035 entries have continuous
  linked history over the window. There are 2,658 with multiple
  coordinate pairs and 1,510 spanning at least 1 km. Some differences
  reflect precision changes. They require review before pooling records.
  Sugar Land spans two IDs, retained separately. The duplicate Reagan
  alias and that split yield 2,766 links to 2,765 distinct point IDs.

### Terrain and grid support

[Summary statistics](summary.json) use absolute elevation differences
from reported feet converted by 0.3048. Grid counts include both
Reagan keys. Distances run from the catalog coordinate to the center.

| Source | Entries with elevation | Median distance, km | Median absolute Δ, m | 95th percentile absolute Δ, m | ≥100 m |
|---|---:|---:|---:|---:|---:|
| WEPPpy NED 1″ | 2,757 | point sample | 6.19 | 69.95 | 83 |
| [PRISM 30″](prism_support.csv) | 2,702 | 0.371 | 5.88 | 60.53 | 65 |
| [gridMET 1/24°](gridmet_support.csv) | 2,701 | 1.627 | 9.54 | 117.32 | 175 |
| [Daymet 1 km](daymet_support.csv) | 2,752 | 0.414 | 6.83 | 76.81 | 93 |

Every non-PI target has 1,296 valid NED pixels. Median local relief is
20.98 m and the 95th percentile is 176.63 m. Reported elevations fall
outside the rounding-box range at 858 sites. This scenario tests printed
precision only. It cannot bound unknown station relocations or datum
differences. The PI locations have zero valid pixels.

PRISM covers 2,701 distinct cells. gridMET covers 2,696, with Key West
outside the southern boundary. Daymet has 2,726 distinct inferred NA
centers for 2,727 entries. The 25 HI, PR and VI queries have elevations
but no verified cell centers and are omitted from the distance summary.
Five locations returned no Daymet tile. Keep the eight PI conflicts
unqueried for Daymet. No nearest-land substitution was made.

Mt Wilson illustrates the scale of the problem flagged by A4d. The
reported elevation is 1,740.41 m and the terrain window spans
1,293.54–1,742.61 m. The NED point is 1,707.76 m, PRISM 1,530 m,
gridMET 1,313.04 m and Daymet 1,636 m. This establishes different
support. It cannot attribute a humidity bias or repair the generator.

## Period and field coverage

[Per-field totals](fields.csv) count catalog keys for grids and distinct
GHCN IDs for observations. Joint requires valid precipitation, Tmin and
Tmax together. A complete year requires every expected date after flags
and physical checks. The 24-year column is descriptive.

| Source | Any joint days | Eligible joint days | ≥24 complete years | 30 source years | 30 civil years |
|---|---:|---:|---:|---:|---:|
| [PRISM](prism_coverage.csv) | 2,702 | 29,608,516 | 2,702 | 2,702 | 2,702 |
| [gridMET](gridmet_coverage.csv) | 2,701 | 29,435,401 | 2,701 | 0 | 0 |
| [Daymet](daymet_coverage.csv) | 2,752 | 30,134,400 | 2,752 | 2,752 | 0 |
| [GHCN](ghcn_coverage.csv) | 2,765 | 22,637,696 | 245 | 85 | 85 |
| GHCN with dated linkage | 2,765 | 22,601,425 | 243 | 84 | 84 |

* PRISM supplied 180 annual batches, 29,597,558 unique cell-days and
  complete P/T, horizontal energy and mean dew point. Screen both
  endpoints of 2,014 inverted VPD pairs. Only 2,020 entries retain
  all 30 years for VPD. Mean dew point exceeds Tmin on 14,611,783
  catalog-days. Keep these readings. Daily extrema need not coincide.
* All six gridMET fields were supplied at each sampled location.
  Temperature extrema were reversed on 98 catalog-days. Five 2020
  files mark days after slice 306 as nonpermanent, including six
  early days. Exclude November 2 through December 31 for these fields.
  One reversal overlaps this exclusion. Solar has no such declared
  cutoff. Missing vintage metadata cannot prove final status.
* Daymet has 10,950 observations per sampled site. Preserve February 29
  and the eight unobserved December 31 labels. Each series has 352
  complete civil months and 22 complete civil years. December totals
  on the native mask omit one day in a leap year.
* [Point quality flags](ghcn_quality.csv) remove 24,471 precipitation,
  289,689 minimum and 194,933 maximum temperature readings on quality
  grounds. A further 4,947,996 precipitation readings across 2,433 IDs
  carry flag P, missing presumed zero. Excluding them can selectively
  remove dry days. Do not estimate wet frequencies from incomplete
  months without addressing that selection. Trace precipitation uses
  reported depth. Only 324 IDs contribute any dew point or RH. None
  has a full 30-year moisture record. Sunshine minutes and mean wind
  speed cannot supply radiation or directional storm parameters.

## What the comparisons support

[Intersections](common.csv) show 2,697 entries with simultaneous
three-grid P/T support, totaling 29,372,933 eligible catalog-days.
The maximum is 10,891 days per site because the final Daymet gap
overlaps gridMET's 2020 exclusion. Including linked observations
leaves 210 catalog entries with ≥24 jointly complete shared years
before location screening, representing 209 distinct point IDs.
No series has 30. These counts use Daymet's expected dates for
the shared window. Source labels do not align the hours of storms.

On the [298 fit sites](fit_differences.csv), the median gridMET minus
Daymet difference in wet-day frequency is +8.51 percentage points
at >0 mm and +1.63 points at ≥1 mm. Median PRISM minus gridMET rain
is +0.011 mm/day but the >0 mm frequency difference is −6.03 points.
The 95th percentile absolute gridMET minus Daymet solar difference
is 3.37 MJ/m²/day. These differences use station means on all three
grids' shared valid labels by field. They diagnose sensitivity to
amount, occurrence and support. They cannot rank products by accuracy.

## B3 handoff

[Spatial candidates](partitions.csv) use 400 km blocks, pilot blocks
assigned to fit and a 50 km buffer applied at catalog, NOAA and epoch
coordinates. The smallest observed cross-role distance is 79.58 km.
Of 2,765 entries, 63 are outside CONUS, 324 buffered and 1,969
quarantined after buffering. The remaining counts are below.

| Role | Sites | Blocks | Full history | Linked joint 30 years | Shared ≥24 years | Independent |
|---|---:|---:|---:|---:|---:|---:|
| Fit | 298 | 42 | 252 | 8 | 24 | 0 |
| Calibration | 76 | 17 | 64 | 1 | 2 | 0 |
| Evaluation | 35 | 6 | 30 | 2 | 4 | 0 |

For a given [calendar month](months.csv), 9–16 calibration and 5–8
evaluation sites have at least 24 complete instances with linked
observations and all grids. Region and terrain subdivisions will be
sparser. Preserve these groups for transfer diagnostics. The
[dependency audit](sources.md) leaves every independent claim unresolved.

B3 can design comparisons and inspect the fit subset. Before independent
calibration, secure evidence of exclusion from upstream products, obtain
station-excluded estimates or qualify a separate colocated network.
Reconcile location epochs, revisit nonpermanent slices and freeze
field-specific support and error rules before evaluating. No weights,
terrain correction, station replacements, generator changes, explorer
or release qualification were attempted. Preserve A4d's separate HOLD.
