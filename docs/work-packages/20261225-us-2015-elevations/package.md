# US 2015 station elevations

EXECUTED-COMPLETE · 25 December 2026 · fix/us-station-elevations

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
surfaces. Preserve station keys, weather parameters and the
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

## US 2015 revision 2026.07.1

[Producer 2b5f9215](https://github.com/rogerlew/jimf-cligen532/commit/2b5f9215)
and [WEPPpy PR 891](https://github.com/rogerlew/wepppy/pull/891) use the same
coordinates and heights on the 79 reviewed stations. Verified WEPPpy
b7ef9151829ab8e2dad7626cd7ec06499d8efd01 is an ancestor of master
43e2081d7654e1611847945c013cbfe1904d8017 at 08:40 UTC on 25 December.
The station paths match the tested head. The isolated tests passed again
(18 passed) and documentation lint passed.

For the US 2015 archive, use the Q2 recipe with the producer commit's
2015_par_files contents and 2015_stations.db at the root. Run GNU tar
with --sort=name --owner=0 --group=0 --numeric-owner
--mode='u=rwX,g=rwX,o=rX' --mtime='2026-07-10 00:00Z' -cf - .
inside the staging directory and pipe into gzip -n. Two builds matched.
The original tree rebuilt with these flags also matched its published hash.
Download both us-2015 versions from the [station
release](https://github.com/rogerlew/cligen-rs/releases/tag/station-db-2026.07)
and run the following from the repository root with Python 3.12.

```bash
python3 docs/work-packages/20261225-us-2015-elevations/artifacts/verify.py \
    us-2015-2026.07.tar.gz us-2015-2026.07.1.tar.gz
```

Verified 2,765 rows and files. No other columns or parameter bytes
changed. Installed into empty caches with tokenless stations sync us-2015
and with --from. Both trees matched. Checked all 79 nearest queries at
the final catalog coordinates and generated one-year climate files with
the expected headers, input and output hashes. The updated PRISM
selection receipt takes the registered source version from the same
manifest as the catalog. The previous hard-coded version first surfaced
in five failing cache and selection tests. No generator change.

The archived 2027.b6.4 research estimates and grades were produced at
their original coordinates. They remain frozen. A new model release
must resample moved grid cells before using new location metadata.
The comparison table's residual_m uses the original terrain pixel.
The offset review reports NED at the precise and rounded NOAA points,
which may differ from the retained catalog point for unflagged coordinates.

## Disposition

The maximum distance to the NOAA inventory among the 65 moved points
is 0.64 km. Using the revised heights and stored coordinates, 20 of 79
still differ from the terrain pixel by at least 100 m. At full NOAA
precision only two do (Mount Diablo Junction and Slide Mountain).
Keep the reported NOAA heights for these records and retain the
discrepancies in the audit. Do not interpret a location check as an
independent climate accuracy assessment.

Ran the repository gates on the revised manifest and source identity.
Formatting, Clippy with warnings denied, tests (256 passed, 10 ignored),
workspace LLVM coverage and CRAP passed (958 functions, none above 30).
The receipt function had 100 percent line coverage. A one-year PRISM
run with --station-id az021001.par at 36.21, -112.06 produced
registered:us-2015@2026.07.1:az021001.par and the installed archive digest.
[PR 13](https://github.com/rogerlew/cligen-rs/pull/13) records the merge
checks. This is a station collection revision. No crate was published.
