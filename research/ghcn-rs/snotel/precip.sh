#!/bin/bash
# Build and validate the frozen SNTL precipitation fixture. No network calls.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-precip"
screen="$packages/20261229-snotel-screen"
base=$(cd "${CACHE:-$packages/20261229-snotel/raw}" && pwd)
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
[[ -s "$screen/raw/station-screen.duckdb" ]] || bash "$src/screen.sh"
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
mkdir -p "$pkg/raw"
stage=$(mktemp -d "$pkg/raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports publish
ln -s "$base" base
ln -s "$screen/raw/station-screen.duckdb" screening.duckdb
for dir in base base/weather;do
 (cd "$dir" && shasum -a256 -c catalog.sha256 >/dev/null)
done
duckdb -list preflight.duckdb <"$src/screen-input.sql"
shasum -a256 -c "$screen/artifacts/source.sha256"
duckdb -list preflight.duckdb <"$src/precip-input.sql"
head -1 "$pkg/artifacts/replay.sha256" | shasum -a256 -c -
time "$bin" precip
time duckdb -list fixture.duckdb <"$src/precip-db.sql"
duckdb -list development.duckdb -cmd "SET VARIABLE paths='dev/*.parquet';" <"$src/precip-key.sql"
time duckdb -list -readonly fixture.duckdb <"$src/precip-check.sql"
duckdb -list -readonly fixture.duckdb <"$src/precip-report.sql"
shasum -a256 -c "$pkg/artifacts/replay.sha256"
for expected in "$pkg/artifacts/"*.csv;do
 cmp "$expected" "reports/${expected##*/}"
done
dest="$pkg/raw/v1"
# Replays check the public mask and development key without replacing a sealed key.
if [[ -d "$dest" ]];then
 for file in fixture.duckdb development.duckdb reserved/answers.duckdb; do test -s "$dest/$file"; done
 echo "Verified replay against frozen evidence. Existing publication unchanged."
else
 mkdir publish/reserved
 duckdb -list publish/reserved/answers.duckdb -cmd "SET VARIABLE paths='sealed/*.parquet';" <"$src/precip-key.sql"
 mv fixture.duckdb development.duckdb publish/
 chmod 400 publish/{fixture,development}.duckdb publish/reserved/answers.duckdb
 mv publish "$dest"
fi
echo "$dest/fixture.duckdb"
