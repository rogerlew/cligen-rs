#!/bin/bash
# Restore development-only masks and forecasts. Stop before scoring.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
src=$(dirname "$here")
root=$(cd "$src/../../.." && pwd)
packages=$root/docs/work-packages
dev=$packages/20261229-snotel
out=${1:?supply a new absolute scratch directory}
[[ $out = /* ]]
mkdir "$out"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR="$root/target/ghcn-rs" CARGO_BUILD_JOBS=3
guard() { bash "$src/temperature-guard.sh" "$@"; }
digest() { local expected=$1; shift; shasum -a256 "$@" | shasum -a256 | cmp - "$expected"; }
cd "$root"
for file in "$dev"-{wind,solar}/artifacts/freeze.sha256 "$dev"-solar-v2/artifacts/build.sha256; do
 shasum -a256 -c "$file" >/dev/null
done
cargo build --release --locked --manifest-path "$src/Cargo.toml" --bins --example s8 --example wind --example solar
bin=$CARGO_TARGET_DIR/release
cd "$out"
ln -s "$dev/raw" base
for dir in base base/weather; do (cd "$dir"; shasum -a256 -c catalog.sha256 >/dev/null); done
guard duckdb -no-agent -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$dev-screen/artifacts/source.sha256"
guard duckdb -no-agent -readonly -list "$dev-s8/raw/temperature.duckdb" < "$src/s8-signature.sql" | cmp - "$dev-s8/artifacts/database.csv"
duckdb -no-agent -bail -list :memory: < "$here/calendar.sql"
for model in wind solar temperature; do
 mkdir "$model"
 (
 cd "$model"
 cache=$dev-$model/raw
 art=$dev-$model/artifacts
 ln -s ../base .
 ln -s "$cache/grid" .
 digest "$art/grid.sha256" grid/*.json
 mkdir reports
 if [[ $model = temperature ]]; then
  ln -s "$dev-screen/raw/station-screen.duckdb" screening.duckdb
  ln -s "$dev-precip/raw/v1/fixture.duckdb" cohort.duckdb
  ln -s ../sites ../inputs "$cache/prism" .
  shasum -a256 -c "$art/prism.sha256" >/dev/null
  guard duckdb -no-agent -list ../preflight.duckdb < "$src/temperature-input.sql"
  shasum -a256 -c "$art/panel.sha256"
  guard "$bin/ghcn-snotel" temperature-mask
  digest "$art/mask.sha256" masked/*.parquet controls/*.parquet
  guard "$bin/ghcn-snotel" temperature-predict
  digest "$art/predictions.sha256" pred/*.parquet
  guard "$bin/examples/s8" predict
  guard "$bin/examples/s8" challenge
  (cd challenge
   ln -s ../stations.parquet ../grid ../prism ../controls .
   guard "$bin/ghcn-snotel" temperature-predict
   guard "$bin/examples/s8" predict)
  digest "$dev-s8/artifacts/forecasts.sha256" s8/*.parquet challenge/{masked,pred,s8}/*.parquet
  guard duckdb -no-agent -list < "$src/s8-audit.sql"
  mkdir suppressed
  cd suppressed
  ln -s ../stations.parquet ../masked ../grid ../prism .
  guard duckdb -no-agent -list < "$here/controls.sql"
  mkdir controls
  for dir in cleaned/sid=*; do mv "$dir/data_0.parquet" "controls/${dir#*=}.parquet"; done
  guard "$bin/ghcn-snotel" temperature-predict
  guard "$bin/examples/s8" predict
 else
  exe=$bin/examples/$model
  ln -s "$dev-screen/raw/station-screen.duckdb" screen.duckdb
  ln -s "$dev-s8/raw/temperature.duckdb" air.duckdb
  guard duckdb -no-agent -list ../preflight.duckdb < "$src/$model-input.sql"
  shasum -a256 -c "$model.sha256" >/dev/null
  shasum -a256 -c "$art/inputs.sha256"
  guard "$exe" mask
  if [[ $model = wind ]]; then
   digest "$art/masks.sha256" masked/*.parquet blocks/*.parquet
   cmp reports/metadata.csv "$art/metadata.csv"
  else
   digest "$art/key.sha256" key/*.parquet
   digest "$art/masks.sha256" blocks/*.parquet masked/*.parquet
  fi
  guard duckdb -no-agent -list < "$src/$model-audit.sql"
  guard "$exe" predict
  guard duckdb -no-agent -list < "$src/$model-check.sql"
  if [[ $model = wind ]]; then
   digest "$art/predictions.sha256" pred/*.parquet
  else
   digest "$art/predictions.sha256" pred/*.parquet external/*.parquet
   mkdir shift
   (cd shift
    ln -s ../grid ../stations.parquet .
    guard duckdb -no-agent -list < "$src/solar-clock.sql"
    mkdir masked blocks
    for dir in visible/sid=*; do
     mv "$dir/data_0.parquet" "masked/${dir#*=}.parquet"
     mv "targets/${dir##*/}/data_0.parquet" "blocks/${dir#*=}.parquet"
    done
    guard "$exe" predict
    guard duckdb -no-agent -list < "$src/solar-check.sql")
   digest "$art/shift.sha256" shift/pred/*.parquet shift/external/*.parquet
   mkdir start
   cd start
   ln -s ../base ../screen.duckdb ../air.duckdb .
   mkdir reports
   cp "$src"/solar-{input,db}.sql .
   patch -p1 < "$src/solar-v2.patch"
   guard duckdb -no-agent -list ../../preflight.duckdb < solar-input.sql
   shasum -a256 -c "$dev-solar-v2/artifacts/inputs.sha256"
  fi
 fi
 echo "$model replay verified"
 )
done
