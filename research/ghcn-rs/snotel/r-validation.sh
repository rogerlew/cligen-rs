#!/bin/bash
# Reproduce the moisture panel and paired air conditions. No scoring or answer reads.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
old="$packages/20261229-snotel-temperature-validation"
raw="$packages/20261229-snotel-s8-validation/raw"
art="$packages/20261229-snotel-s8-validation/artifacts"
dev="$packages/20261229-snotel-humidity"
pkg="$packages/20261229-snotel-humidity-validation"
cache="$pkg/raw"
expected="$pkg/artifacts"
screen="$packages/20261229-snotel-screen"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
mkdir -p "$CARGO_TARGET_DIR" "$cache"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
run_limited() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root"; for dir in "$old/artifacts" "$art" "$expected";do shasum -a256 -c "$dir/freeze.sha256" >/dev/null;done)
stage=$(mktemp -d "$cache/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
mkdir model
cp -R "$src/src" "$src/Cargo.toml" "$src/Cargo.lock" model/
(cd model
 patch -p1 < "$src/s8-validation.patch"
 patch -p1 < "$src/r-validation-air.patch"
 cargo fmt
 sed -i '' 's/^name = "ghcn-snotel"$/name = "ghcn-r-validation"/' Cargo.toml Cargo.lock
 cargo build --locked --release)
bin="$CARGO_TARGET_DIR/release/ghcn-r-validation"

cargo build --locked --release --manifest-path "$src/Cargo.toml" --example humidity
exe="$CARGO_TARGET_DIR/release/examples/humidity"
ln -s "$packages/20261229-snotel/raw" base
ln -s "$screen/raw/station-screen.duckdb" screening.duckdb
ln -s "$packages/20261229-snotel-precip/raw/v1/fixture.duckdb" cohort.duckdb
ln -s "$dev/raw" history
ln -s "$dev/raw/humidity.duckdb" dev.duckdb
for dir in base base/weather;do
 (cd "$dir"; shasum -a256 -c catalog.sha256 >/dev/null)
done
(cd history;shasum -a256 grid/*.json | shasum -a256 | cmp - "$dev/artifacts/grid.sha256")
run_limited duckdb -readonly -list dev.duckdb < "$src/humidity-signature.sql" > dev.csv
cmp dev.csv "$dev/artifacts/database.csv"
run_limited duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$screen/artifacts/source.sha256"
run_limited duckdb -list preflight.duckdb < "$src/s8-validation-roster.sql"
shasum -a256 -c "$art/panel.sha256"
run_limited duckdb -list preflight.duckdb < "$src/r-validation-input.sql"
shasum -a256 -c moisture.sha256 >/dev/null
if [[ ! -d "$cache/grid" ]];then
 bash "$src/r-validation-fetch.sh" era
 run_limited "$exe" validate-grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$expected/grid.sha256"
 mv grid "$cache/"
fi
if [[ ! -d "$cache/prism" ]];then
 bash "$src/r-validation-fetch.sh" prism
 mv prism "$cache/"
fi
ln -s "$cache/prism" prism
ln -s "$cache/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$expected/grid.sha256"
mkdir thermal
(cd thermal
mkdir -p reports prior/{masked,targets,controls} grid
for name in stations.parquet windows base sites inputs;do ln -s "../$name" .;done
ln -s "$raw/extension" extension
while read -r r c;do
 ln -s "$raw/grid/${r}_$c.json" "$raw/grid/${r}_$c.parquet" grid/
done < ../cells
(cd "$old/raw";shasum -a256 grid/*.json | shasum -a256 | cmp - "$old/artifacts/grid.sha256";shasum -a256 -c "$old/artifacts/prism.sha256")
ln -s "$old/raw"/grid/* grid/
ln -s "$old/raw/prism/thermal.parquet" history.parquet
mkdir prism
run_limited duckdb -list <<'SQL'
.bail on
SET threads=1;
SET memory_limit='1450MB';
COPY (SELECT * EXCLUDE(fresh) FROM (SELECT false AS fresh,* FROM 'history.parquet' UNION ALL SELECT true AS fresh,* FROM 'extension/thermal.parquet') ORDER BY fresh,id,d)
 TO 'prism/thermal.parquet' (FORMAT parquet,compression zstd);
WITH ranked AS (SELECT id,lat,lon,d,file_row_number+1 AS pos
 FROM read_parquet('prism/thermal.parquet',file_row_number=true)),
ordered AS (SELECT *,row_number() OVER(ORDER BY sid) AS site FROM 'stations.parquet' WHERE state<>'AK')
SELECT if(count(*)=655*10958 AND countif(pos<>(site-1)*10958+1+(d-DATE '1996-01-01'))=0,
 'pass',error('PRISM calendar')) AS calendar FROM ranked JOIN ordered USING(id,lat,lon);
SQL
jq --arg sha "$(shasum -a256 prism/thermal.parquet|cut -d' ' -f1)" \
 --arg prior "$(jq -r .sha256 "$old/raw/prism/thermal.json")" \
 'del(.batches) | .extension_sha256=.sha256 | .prior_sha256=$prior | .sha256=$sha | .stations=655' \
 extension/thermal.json > prism/thermal.json
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
shasum -a256 -c "$art/prism.sha256"
time run_limited "$bin" thermal-validation-mask
for sid in {0..651};do ln "controls/$sid.parquet" prior/controls/;done
(cd prior;shasum -a256 masked/*.parquet controls/*.parquet targets/*.parquet | shasum -a256 | cmp - "$old/artifacts/masks.sha256")
rm -r prior/masked prior/controls
shasum -a256 masked/*.parquet controls/*.parquet targets/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
run_limited duckdb -list < "$src/s8-validation-mask.sql"
cmp reports/support.csv "$art/support.csv"
cmp reports/folds.csv "$art/folds.csv"
rm -r sealed
)
ln -s thermal/grid airgrid
run_limited duckdb -list < "$src/r-validation-panel.sql"
shasum -a256 -c "$expected/inputs.sha256"
mkdir -p joint/{masked,active,temperature} thermal/{active,temperature}
for name in grid controls prism stations.parquet;do ln -s "../thermal/$name" joint/;done
while read -r sid;do touch "thermal/active/$sid" "joint/active/$sid";done < active-sites
for file in thermal/masked/*.parquet;do
 name=${file##*/}
 if [[ ! -e "thermal/active/${name%.parquet}" ]];then ln -s "../../$file" "joint/masked/$name";fi
done
time run_limited "$exe" validate-mask
shasum -a256 masked/*.parquet blocks/*.parquet joint/masked/*.parquet | shasum -a256 | cmp - "$expected/masks.sha256"
for mode in observed joint;do
 dir=thermal
 if [[ "$mode" == joint ]];then dir=joint;fi
 (cd "$dir"; time run_limited "$bin" thermal-validation-predict)
 mkdir "$mode-output"
 (cd "$mode-output"
 for name in panel.parquet airgrid grid prism masked blocks;do ln -s "../$name" .;done
 ln -s "../$dir/temperature" temperature
 time run_limited "$exe" "validate-$mode")
done
shasum -a256 {observed,joint}-output/forecasts/*.parquet | shasum -a256 | cmp - "$expected/predictions.sha256"
run_limited duckdb -list < "$src/r-validation-check.sql"
cmp reports/support.csv "$expected/support.csv"
cmp reports/folds.csv "$expected/folds.csv"
echo "Verified R5/R6 validation forecasts without reading moisture answers."
