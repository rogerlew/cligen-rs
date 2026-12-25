# US 2015 station elevations

In progress · 25 December 2026 · fix/us-station-elevations

Reconcile the 79 resolved elevation warnings selected by the US 2027
audit with terrain and station metadata. Keep the four unresolved sites
outside this correction. Use the same verified station records in the
producer, WEPPpy and the versioned cligen-rs collection. Preserve the
original download and the separate US legacy collection. See the
[execution plan](../../exec-plans/20261225-us-2015-elevations.md).

## Evidence before correction

The [comparison](artifacts/locations.csv) covers records marked elevation
in the B1 table whose 2027.b6.4 grade is resolved. Use the audit from
cligen-rs 249fdbe under docs/work-packages/20261224-us-2027-b1-b2/artifacts
(stations.csv and epochs.csv) and the 20261225-us-2027-positive-events
revision.csv. An epoch is a NOAA Historical Observing Metadata Repository
(HOMR) entry in the audited time window. The table lists every distinct
nonempty epoch ground height in feet. A match means that at least one
entry equals the parameter header. GHCN is NOAA's daily station inventory.

NED is the WEPPpy 2024 USGS one arc-second terrain mosaic. Verified the
cached 36 by 36 tile digests and containing pixel indices against the
mosaic transform for all 79 records. The range columns cover the rounding
box around the catalog point. The terrain height in feet is the central
pixel divided by 0.3048 and rounded to the nearest foot. This describes
terrain at a location, without establishing a historical gauge height.

Of 79, 25 match an epoch exactly and 60 are within 25 m of GHCN.
65 have a location offset warning. For example, Bright Angel's 8,400 ft
agrees with several recorded epochs. Ottertail's 980 ft is far below
both recorded heights and the terrain at its catalog point.

The original 2,765 parameter files match in both source repositories.
The producer database matches the 2026.07 archive. WEPPpy has its own
state codes, annual precipitation and a different longitude for an
unrelated record (va446475.par). Compare each database to its own
baseline and retain all unrelated values.

## Baseline checks

Ran cargo fmt --check, cargo clippy --all-targets -- -D warnings and
cargo test at 329953b (256 passed and 10 ignored). At WEPPpy 5f882a015,
wctl run-pytest --profile python -- tests/climates/test_cligen_station_search.py
tests/climates/test_cligen_station_catalog_isolation.py
tests/climates/test_cligen_geojson_export.py -q passed 18 tests.
Loaded every affected station through CligenStationsManager and ran one
year each using the WEPPpy production binary. The staged files matched
their sources and all 79 climate headers showed the catalog coordinates
and height within 1 m. This is a propagation check, not a reference
binary parity claim.

For a diagnostic of the grading policy, hold 2027.b6.4 model output
fixed. In its parameters.parquet, take all listed stations and exclude
flag E. All 11,232 estimated fields have flag D. Of these, 1,668 have
score above 2. One has no comparison score. Counting only scores above
2 in the numerator of tools/pages/agreement.py station() gives 18 A,
17 B, 23 C, 13 D and 8 F. These are not revised grades. Replacing
elevations also changes temperature adjustments and requires recalculation.

## Correction rule

Use operator-selected NOAA GHCN-Daily inventory elevation for the matched
station, falling back to NED at the existing coordinates only if the NOAA
elevation is unavailable. Round once to the nearest whole foot for both
surfaces. Preserve station keys, coordinates, weather parameters and the
entire unrelated US legacy collection. Check for changes by comparing
each file byte and all database fields against each repository's baseline.
Verify propagation into WEPPpy and cligen-rs generated climates.

## Coordinate follow-up

The operator added coordinate offsets to the scope. The [initial
review](artifacts/offset-review.csv) covers the 79 original elevation
warnings, 65 of which also carry the offset flag. Check the matched
NOAA coordinate against the original 2026.07 catalog and round to the
nearest 0.01 degree with ties away from zero. Apply only to offset
warnings. Each catalog point and its parameter header must agree.

All 79 heights are present in NOAA GHCN-Daily 3.35-upd-2026122318
(ghcnd-stations.txt SHA-256
c0269123866a93632092b211a78aa8263a48ebcf8636e361b80351d1b6822056).
The initial pass changes 68 elevations and 65 coordinates in 78 records.
For each of the 79 the final inventory separation is below 1 km.
35 of the 65 are still at least 1 km from a historical site. This is
a different check from distance to the inventory point.

Verified the original group through WEPPpy and the Rust CLI. In paired
one-year faithful Rust simulations starting at year 1 with burn zero
and no interpolation, six daily solar radiation entries changed across
five stations. All other daily fields matched. The latitude is a model
input even when the monthly parameter arrays stay byte-identical.
