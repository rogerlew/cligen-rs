# Input lineage and limits

Accessed 2026-12-24 UTC. See [snapshot digests](sources.json),
[replay](replay.md) and the [field contract](../../../specifications/SPEC-US-2027-EVIDENCE.md).
Only derived support and audit results are public. This work makes no
redistribution decision for the eventual database.

## Location and history

The manifest-pinned US 2015 archive (2026.07) is authoritative for
catalog identity and legacy bytes. NOAA's [Enhanced Master Station
History Report](https://www.ncei.noaa.gov/access/homr/reports)
(202609, MMS rows) supplies administrative epochs and network aliases.
GHCN and station-file coordinates can name different sites or times.
Historical datum and precision codes survive in epochs.csv. Assume
the decimal catalog coordinate is WGS84 for querying, with no station
move, datum adjustment or elevation correction. Treat an apparent change
as a metadata difference. Rounding, resurvey and physical relocation can
all produce it. Neither the date range of an alias nor the CLIGEN YEARS
count establishes a parameter estimation period.

The corrected WEPPpy ned1/2024 mosaic uses NAD83, one arcsecond Float32
cells and USGS current tiles. Use its affine transform and nodata mask.
The 36 × 36 window includes pixel centers in the half-open rounding box.
At the target take the containing pixel. The [WEPPpy alignment
audit](https://github.com/rogerlew/wepppy/tree/5cadfcc7e043dbe95c93381aa0b4c00e4d65f077/docs/work-packages/20260205_ned1_vrt_alignment)
explains the source geometry. The VRT digest pins the index, while the
individual .npy digests pin the actual sampled windows. Tiles may change.
Historical vertical datums are unresolved. Compare elevation in metres
without inferring a geodetic correction.

## Daily sources

**B3.9 clarification, 24 December 2026.** AN91d below records the
Explorer response label. PRISM documents the predictor transition in
January 2021. See the [historical predictor and daily input audit](../../20261224-us-2027-b39/artifacts/results.md)
for the 1991–2020 study window. This clarification preserves the
original source bytes, release receipts and station estimates.

| Source | Support, date and units | Version evidence |
|---|---|---|
| [PRISM Group, Oregon State University](https://prism.oregonstate.edu/explorer/bulk.php) | AN91d, containing NAD83 30″ cell, no interpolation. Day ends at 12 UTC on the given date. SI and horizontal solar. Preserve returned cell elevation. | Seven [release inventories](prism_releases.csv) and [annual jobs](prism_files.csv). Credit and [PRISM terms](https://prism.oregonstate.edu/terms/). |
| [gridMET, John Abatzoglou](https://doi.org/10.1002/joc.3413) | WGS84 nearest 1/24° center within half a cell on both axes. Nominal midnight MST to midnight MST (07 UTC). Annual NetCDF packing and matching [grid elevation](https://thredds.northwestknowledge.net/thredds/catalog/MET/elev/catalog.html). | [180 file digests, packing and vintage flags](grid_files.csv). Use the [annual archive](https://www.northwestknowledge.net/metdata/data/). |
| [Daymet V4 R1, Thornton et al., ORNL DAAC](https://doi.org/10.3334/ORNLDAAC/2129) | 1 km nominal pixel, native local-day labels, no inferred UTC boundary. Single-pixel query reports projected target and elevation. Convert daylight flux using day length. | [Response digests](daymet_support.csv), [service](https://daymet.ornl.gov/web_services) and [NA lattice sample](lattice.json). Regional island tiles have query coordinates only. |
| [GHCN-Daily, Menne et al., NOAA NCEI](https://doi.org/10.7289/V5D21VHZ) | Point observations at station-specific reporting boundaries. Keep native labels. Read [fixed columns and flags](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt). | 3.35-upd-2026122318 inventory snapshot and [individual .dly digests](ghcn_support.csv). No reconstruction of missing weather from station files. |

The [Daymet calendar](../../../specifications/a10-daymet-calendar-profile-v1.json)
takes precedence over legacy A5 sensitivity calendars. Pixel centers
for the NA domain use the Lambert conformal grid in the local 1991
precipitation file. As a geometry check, compare January 1, April 1,
July 1 and October 1 at all NA queries to that file, allowing 0.0051 mm
for two-decimal display and float storage. All 10,908 comparisons matched.
The [check](lattice.py) pins each full daily plane as little-endian
float32 with nodata −9999. It does not replace V4 R1 values with V4.

## Which references are independent?

* [gridMET methods](https://www.climatologylab.org/gridmet.html) describe
  a blend with PRISM spatial information and NLDAS-2 temporal information.
  Do not count agreement between these two grids as independent replication.
* [PRISM normal station inputs](normal_inputs.csv) come from the archived
  February 2024 snapshot of 1991–2020 normals. Match the COOP number,
  historical COOP aliases, WBAN number and ICAO identifier in ASOS by
  network and exact text. Report months per field. [File digests](normal_files.csv)
  distinguish M4 precipitation, M5 temperature and moisture and M3 solar.
  A match is an exposure warning. The lists cannot identify individual
  station-day weights in AN91d. A nonmatch cannot prove exclusion.
* [Daymet's station inputs and cross-validation](https://doi.org/10.3334/ORNLDAAC/2132)
  would help resolve field-year participation. The 1991 NA precipitation
  metadata request for stnxvalmeta_prcp_na_1991.txt returned HTTP 401.
  No protected records were obtained. Treat GHCN station inputs as
  potentially shared. Neither derived humidity nor solar provides a
  second independent measurement of the input weather.
* The three [A4d development sites](https://github.com/rogerlew/cligen-rs/blob/7056ce826c31092fd1785a0f6a35fff767a0f1ad/docs/work-packages/20261224-a4d-stochastic-evaluation/artifacts/results.md)
  remain outside withheld roles. NASA POWER is a different gridded estimate.
  Reserved USCRN confirmation objects, historical campaign targets and
  the A4d holdout were not used. Roles here only govern this station study.

This leaves no point series certified independent of all products.
Independent validation would require a demonstrably withheld network
or station-excluded estimates across the relevant products and dates,
with auditable siting and field definitions. Single-product cross-validation
cannot remove dependence on the other inputs.

The seven PRISM release inventories matched byte for byte during the
bulk run and after its last job. This check cannot establish daily
station inclusion or guarantee future responses. The independence
column records the audit decision for this snapshot. Zero counts
mean no site has affirmative exclusion evidence. They are neither
estimates of correlation nor counts of proven daily assimilation.
