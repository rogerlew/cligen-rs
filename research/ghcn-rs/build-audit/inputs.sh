#!/bin/bash
set -euo pipefail
pk=docs/work-packages
b=$pk/20261226-ghcn/raw
s=$pk/20261229-snotel/raw
w=$pk/20261230-ghcn-multivariate/raw
v=$pk/20261230-ghcn-climate/raw
g=$pk/20261230-ghcn-rain-rebuild/raw
a=$pk/20261230-snotel-climate/raw
e=$pk/20261229-hourly-peaks/raw
cat <<LIST
ghcn.hourly $b/hourly/parquet
ghcn.catalog $b/hourly/manifest.csv $b/hourly/receipts.csv $b/hourly/ghcnh-station-list.txt
ghcn.daily $b/us-1980-2025.duckdb
ghcn.metadata $b/ghcnd-version.txt $b/ghcnd-inventory.txt $b/ghcnd-stations.txt $b/ghcnd-states.txt $b/ghcnd-countries.txt $b/SHA256SUMS
terrain.ned $b/ned1/2024/tiles $b/ned1/2024/ned1-2024.vrt $b/ned1/2024/tiles.txt $b/ned1/2024/manifest.csv $b/ned1/2024/SHA256SUMS
ghcn.reference $g/output/climate.duckdb
snotel.reference $pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb
snotel.catalog $s/catalog $s/roster.parquet $s/sensors.parquet $s/queue $s/weather/queue
snotel.primary $s/parquet $s/partial
snotel.supplement $s/weather/parquet $s/weather/partial
LIST
x=$pk/20261229-hourly-peaks-i6/raw/locked/stage
r=$pk/20261229-snotel-validation/raw
t=$pk/20261229-snotel-temperature-validation/raw
d=$pk/20261230-ghcn-eligibility/raw
rs=research/ghcn-rs
cat <<LIST
common.i7 $x/hourly $x/reference $x/events.csv
common.climate $e/kg.bin $e/kg.hdr $rs/intensity/factors.csv
ghcn.factors $e/factors.json $e/factors.parquet
ghcn.terrain $w/dem
ghcn.era $w/grid $w/era/targets $w/era/neighbors
ghcn.prism $w/prism $w/tail.parquet $w/tail.json
ghcn.solar $w/sun/packed $w/sun/roster $w/sun/queue $w/sun/years $w/solar/donors.parquet
ghcn.donors $w/dev_ids
ghcn.clocks $w/grading/offsets.csv
ghcn.obstime $v/cache $v/ids
ghcn.crn $w/sun/noaa
ghcn.bookkeeping $w/expected.csv $w/spans.parquet $w/station-records.csv $g/fits.csv $g/windows.csv $g/blocks.csv $g/i7/donors.sha256 $g/i7/factors.csv $g/i7/months.csv $g/i7/mask.csv $g/code/Cargo.toml
common.calibration $pk/20261229-hourly-peaks-i2/artifacts/paired.sha256 $pk/20261229-hourly-peaks-i2/artifacts/events.csv $pk/20261230-snotel-i7/artifacts/model.sha256
ghcn.provenance $v/reported.parquet $w/inputs.csv $g/inputs.csv $w/code/src $g/code/src $g/extract $g/control.parquet $g/alignment.parquet $g/sites.csv $g/edges.csv
ghcn.exceptions $rs/station-expanded/sensor-review.csv $v/excluded.csv $pk/20261230-ghcn-climate/artifacts/clusters.csv $pk/20261230-ghcn-climate/artifacts/extremes.csv
ghcn.population $d/hourly-candidates.csv $d/daily-candidates.csv $w/grading/base.csv $w/sites.csv $w/edges.csv $w/reports.csv $g/files.csv
ghcn.screen $b/hourly/national/panels.duckdb $b/hourly/national/screen-31a49834528e258e
ghcn.weather $w/output/weather.duckdb
ghcn.v3 $v/output/climate.duckdb $v/alignment.parquet $v/daily.parquet $v/donors.parquet
ghcn.stage $w/obs $w/vectors $w/thermal $g/ingested $g/rain
snotel.thermal $t/grid $t/prism
snotel.precip $r/grid $r/prism $pk/20261229-snotel-prism/raw/prism
snotel.forcing $a/cache $a/dew
snotel.screen $pk/20261229-snotel-screen/raw/station-screen.duckdb
snotel.cohort $pk/20261229-snotel-precip/raw/v1/fixture.duckdb
snotel.v1 $a/snotel-climate.duckdb
snotel.v2 $pk/20261230-snotel-i7/raw/snotel-climate-i7.duckdb
snotel.porter $pk/20261230-snotel-porter/artifacts/awdb.sha256 $pk/20261230-snotel-porter/artifacts/grids.sha256 $pk/20261230-snotel-porter/artifacts/clock.csv
tools.legacy $w/code/Cargo.toml $e/node_modules/geo-tz/package.json $b/hourly/national/bin/duckdb
tools.locks $rs/Cargo.lock $rs/snotel/Cargo.lock $w/code/Cargo.lock $g/code/Cargo.lock $w/national/era/package-lock.json
LIST
# Replay scripts and SQL covered by the GHCN provenance tables.
echo tools.recipes "$rs"/station-expanded/*.{sql,rs,sh,mjs} "$rs"/station-national/*.{sql,rs,sh,patch,sha256} "$rs"/station-reconstruction/{*.sh,kernels.sha256} "$rs"/station-rain-rebuild/*.{sh,sql,rs} "$rs"/station-climate/preflight.sql "$rs"/snotel/climate/i7/support.sql "$rs"/temperature-terrain.sh "$rs"/Cargo.toml
