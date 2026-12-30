#!/bin/bash
# Freeze only the offline recipes and checksums. No earlier station data.
set -euo pipefail
g=research/ghcn-rs
sn=$g/snotel
pk=docs/work-packages
cl=$pk/20261230-snotel-climate/artifacts
i7=$pk/20261230-snotel-i7/artifacts
dest=$1
mkdir -p "$dest"/{adapter,checks,station-national,snotel/climate/{i7,porter}}
cp "$sn"/{screen-{input,db,check},precip-{input,db},thermal-validation-input,validation-input}.sql "$dest/snotel/"
cp "$sn/climate/"{*.sql,publish.sh,receipts.sh} "$dest/snotel/climate/"
cp "$sn/climate/i7/"*.sql "$dest/snotel/climate/i7/"
cp "$sn/climate/porter/"{*.sql,aggregates.sh} "$dest/snotel/climate/porter/"
cp "$g/station-national/publish.sql" "$dest/station-national/"
cp "$pk/20261229-snotel-screen/artifacts/source.sha256" "$cl/"{panel,predictors}.sha256 "$i7/axis.sha256" "$dest/checks/"
(cd "$cl";shasum -a256 counts.csv) >"$dest/checks/counts.sha256"
(cd "$i7";shasum -a256 inputs.csv support.csv) >"$dest/checks/i7.sha256"
(cd "$i7";shasum -a256 factors.csv months.csv) >"$dest/checks/factors.sha256"
(cd "$pk/20261230-snotel-porter/artifacts";shasum -a256 actions.csv years.csv checks.txt scope.txt) >"$dest/checks/porter.sha256"
cp research/cligen-build/snotel/duckdb research/cligen-build/snotel/{dispatch,archive}.sh "$dest/adapter/"
# The original SNOTEL extractor starts at CREATE TABLE daily, skipping
# the single-thread setting on the preceding line of station-national.
# Preserve that setting for all summary reductions. Hourly batches stay parallel.
recipe="$dest/snotel/climate/publish.sh"
sed -i '' "s/^ echo 'CHECKPOINT;'$/ echo 'CHECKPOINT; SET threads=1;'/" "$recipe"
grep -qx " echo 'CHECKPOINT; SET threads=1;'" "$recipe"
