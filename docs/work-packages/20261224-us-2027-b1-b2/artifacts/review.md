# Independent review and corrections

**Ran on 2026-12-24.** A separate read-only reviewer inspected the
implementation and rederived checks from the pinned archive, NOAA files,
raster windows, gridMET NetCDF and source CSV. The reviewer used fit
sites for point-value checks. Full national replay is a separate check
by the package executor.

* The original COOP lookup missed 130 MMS rows for 48 codes. Follow
  in-window GHCN IDs back through COOP changes, including blank codes.
  Record the linkage route and count the union of linked dates. The
  reviewer reproduced all 19,555 rows and the 2,035 complete histories.
  The spatial role counts did not change.
* Acquire point files by historical identifiers. For example, the
  Canoga Park filename carries 041484 while the input is USC00049785.
  Keep the two Sugar Land series separate. Verify the unpacked archive
  and require both raster data and placement metadata when resuming.
  Independent comparisons matched all filenames, PAR hashes and NED
  window hashes, positions, centers and extrema.
* Brute-force haversine checks reproduced the 324 buffered entries and
  minimum distances of 81.906758 km (fit to calibration), 79.575491 km
  (fit to evaluation) and 104.370397 km (calibration to evaluation).
  Of the 409 spatial candidates, 384 have multiple coordinate pairs and
  63 lack continuous linked histories. Neither fact is hidden by a role.
* Expand NOAA coverage beyond rain and temperature. Include available
  dew point, RH, wind speed and sunshine duration. Retain flag F for
  two 12-hour totals. Keep unverified identity matches and island query
  locations distinct from confirmed gauge or cell identities. Reject
  Python optimization that would disable validation. Document PRISM
  recovery. The reviewer rechecked the corrections and independently
  decoded the additional GHCN fields at three fit sites.
* At Mt Wilson independent decoding recovered 8,061 precipitation,
  8,935 minimum and 8,682 maximum temperature days. The linked
  intersection had 7,486 days, 77 months and zero complete years.
  All six gridMET series at r364c161 matched independently decoded
  values within 1e-12. January 19, 2010 had 3.45 °C minimum and
  3.05 °C maximum, an actual reversal. All five Daymet fields matched
  to 1e-12 over 10,950 labels, with 1,136 wet days and 1,117 days
  reaching 1 mm. All seven PRISM fields at r1884c834 matched for
  1991 and 1992 to 1e-12. The PRISM elevation was 1,530 m.

## National verification

The reviewer confirmed the 180 PRISM jobs cover 29,597,558 unique
cell-days, including 2,014 inverted deficit pairs. Counting unique NOAA
IDs reproduced 4,947,996 precipitation measurement exclusions, all flag
P, and 243 series with at least 24 linked joint years, 84 with 30.

Independent reconstruction matched the geographic roles and all 409
candidate records. No sampled source key crosses active roles. Checks of
all 24,889 intersection rows found consistent month and year masks. The
reviewer derived the 13,825 grid-only month masks from source tables,
recomputed 2,682 fit-site daily mask digests and period counts from
Parquet using pandas calendar resampling and reproduced all 18 fit
comparisons within 1e-12. All 111 withheld candidates matched all
three primary PRISM normal rosters. Among candidates with ≥24 common
years, only one fit site and no withheld site also have a single reported
position and continuous history. This last comparison is descriptive.

Review caught a missing B12 setting in the synthetic test instructions.
Retesting with a nonexistent snapshot path passed. No material review
finding remains. Independent uncertainty calibration is still unsupported.
