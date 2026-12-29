#!/bin/bash
# S8 development replay with pinned S7 inputs. No validation labels.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-temperature"
raw="$pkg/raw"
art="$pkg/artifacts"
s8="$packages/20261229-snotel-s8"
expected="$s8/artifacts"
screen="$packages/20261229-snotel-screen"
cohort="$packages/20261229-snotel-precip/raw/v1/fixture.duckdb"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
run_limited() { bash "$src/temperature-guard.sh" "$@"; }
test -s "$cohort" && test -s "$screen/raw/station-screen.duckdb" || {
 echo "Prepare screen.sh and precip.sh first." >&2
 exit 1
}
cargo build --locked --release --bins --example s8 --manifest-path "$src/Cargo.toml"
exe="$(cd "$CARGO_TARGET_DIR" && pwd)/release/examples/s8"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
mkdir -p "$s8/raw"
(cd "$raw"
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
 shasum -a256 -c "$art/prism.sha256"
)
stage=$(mktemp -d "$s8/raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$packages/20261229-snotel/raw" base
ln -s "$screen/raw/station-screen.duckdb" screening.duckdb
ln -s "$cohort" cohort.duckdb
ln -s "$raw/grid" grid
ln -s "$raw/prism" prism
for dir in base base/weather;do
 (cd "$dir"; shasum -a256 -c catalog.sha256 >/dev/null)
done
run_limited duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$screen/artifacts/source.sha256"
run_limited duckdb -list preflight.duckdb < "$src/temperature-input.sql"
shasum -a256 -c "$art/panel.sha256"
time run_limited "$bin" temperature-mask
shasum -a256 masked/*.parquet controls/*.parquet | shasum -a256 | cmp - "$art/mask.sha256"
time run_limited "$bin" temperature-predict
shasum -a256 pred/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
time run_limited "$exe" predict
time run_limited "$exe" challenge
(cd challenge
 for name in stations.parquet grid prism controls;do ln -s "../$name" .;done
 mkdir reports
 time run_limited "$bin" temperature-predict
 time run_limited "$exe" predict
)
shasum -a256 s8/*.parquet challenge/{masked,pred,s8}/*.parquet | shasum -a256 | cmp - "$expected/forecasts.sha256"
run_limited duckdb -list < "$src/s8-audit.sql"
run_limited duckdb -list -cmd "SET VARIABLE challenge=false" < "$src/s8-score.sql"
(cd challenge; run_limited duckdb -list -cmd "SET VARIABLE challenge=true" < "$src/s8-score.sql")
run_limited "$bin" temperature-restore
time run_limited "$bin" temperature-fill
shasum -a256 filled/*.parquet | shasum -a256 | cmp - "$art/filled.sha256"
mkdir natural
(cd natural
 ln -s ../observed masked
 for name in stations.parquet grid prism controls;do ln -s "../$name" .;done
 run_limited "$bin" temperature-predict
 time run_limited "$exe" predict
)
shasum -a256 natural/{pred,s8}/*.parquet | shasum -a256 | cmp - "$expected/natural.sha256"
run_limited duckdb -list -cmd "SET VARIABLE filled='filled/*.parquet'" < "$src/s8-diagnostics.sql"
(cd challenge;run_limited duckdb -list -cmd "SET VARIABLE filled='../filled/*.parquet'" < "$src/s8-diagnostics.sql")
run_limited duckdb -list temperature.duckdb < "$src/s8-db.sql"
run_limited duckdb -readonly -list temperature.duckdb < "$src/s8-signature.sql" > reports/database.csv
for file in "$expected/"*.csv;do
 name=${file##*/}
 case "$name" in
   challenge-*) cmp "$file" "challenge/reports/${name#challenge-}" ;;
   *) cmp "$file" "reports/$name" ;;
 esac
done
if [[ -e "$s8/raw/temperature.duckdb" ]];then
 run_limited duckdb -readonly -list "$s8/raw/temperature.duckdb" < "$src/s8-signature.sql" > existing.csv
 cmp reports/database.csv existing.csv
else
 chmod 400 temperature.duckdb
 mv temperature.duckdb "$s8/raw/"
fi
echo "Verified S8 development forecasts, reconstructed observations and paired scores."
