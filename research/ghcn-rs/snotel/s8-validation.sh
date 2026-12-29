#!/bin/bash
# Reproduce S8 validation forecasts without opening any temperature answer file.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
old="$packages/20261229-snotel-temperature-validation"
pkg="$packages/20261229-snotel-s8-validation"
raw="$pkg/raw"
art="$pkg/artifacts"
screen="$packages/20261229-snotel-screen"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
mkdir -p "$CARGO_TARGET_DIR" "$raw"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
run_limited() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root"; shasum -a256 -c "$old/artifacts/freeze.sha256" >/dev/null
 shasum -a256 -c "$art/freeze.sha256" >/dev/null)
stage=$(mktemp -d "$raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
# Only this scratch copy uses the new fixture counts and sampler version.
mkdir model
cp -R "$src/src" "$src/Cargo.toml" "$src/Cargo.lock" model/
(cd model
 patch -p1 < "$src/s8-validation.patch"
 sed -i '' 's/^name = "ghcn-snotel"$/name = "ghcn-s8-validation"/' Cargo.toml Cargo.lock
 cargo build --locked --release)
cargo build --manifest-path "$src/Cargo.toml" --locked --release --example s8
bin="$CARGO_TARGET_DIR/release/ghcn-s8-validation"
exe="$CARGO_TARGET_DIR/release/examples/s8"

mkdir -p reports prior/{masked,targets,controls}
ln -s "$packages/20261229-snotel/raw" base
ln -s "$screen/raw/station-screen.duckdb" screening.duckdb
ln -s "$packages/20261229-snotel-precip/raw/v1/fixture.duckdb" cohort.duckdb
for dir in base base/weather;do
 (cd "$dir"; shasum -a256 -c catalog.sha256 >/dev/null)
done
run_limited duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$screen/artifacts/source.sha256"
run_limited duckdb -list preflight.duckdb < "$src/s8-validation-roster.sql"
shasum -a256 -c "$art/panel.sha256"
if [[ ! -d "$raw/grid" ]];then
 bash "$src/s8-validation-fetch.sh" era
 run_limited "$bin" thermal-validation-grid
 mv grid "$raw/"
fi
if [[ ! -d "$raw/extension" ]];then
 bash "$src/s8-validation-fetch.sh" prism
 mv extension "$raw/"
fi
mkdir grid
ln -s "$raw/extension" extension
while read -r r c;do
 ln -s "$raw/grid/${r}_$c.json" "$raw/grid/${r}_$c.parquet" grid/
done < cells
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
time run_limited "$bin" thermal-validation-predict
time run_limited "$exe" validate
shasum -a256 pred/*.parquet s8/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
run_limited duckdb -list < "$src/s8-validation-check.sql"
echo "S8 validation masks and predictions verified. No answer key opened."
