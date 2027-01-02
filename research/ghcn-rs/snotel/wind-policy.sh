#!/bin/bash
# Build from screened observations. Publish only on explicit request to a new file.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
cache="$packages/20261229-snotel-wind-policy/raw"
mkdir -p "$cache"
art="$packages/20261229-snotel-wind-hybrid/artifacts"
work="$packages/20261229-snotel/raw"
scr="$packages/20261229-snotel-screen/raw"
sca="$packages/20261229-snotel-screen/artifacts"
er="$packages/20261229-snotel-s8/raw"
ea="$packages/20261229-snotel-s8/artifacts"
wr="$packages/20261229-snotel-wind/raw"
wa="$packages/20261229-snotel-wind/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
if (( $# > 1 )); then echo "usage: $0 [new.duckdb]" >&2; exit 2; fi
dest=
if (( $# )); then
 dest="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
 if [[ -e "$dest" || -L "$dest" ]]; then echo "Refusing to replace $dest" >&2; exit 1; fi
fi
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root";shasum -a256 -c "$wa/freeze.sha256" >/dev/null;shasum -a256 -c "$art/freeze.sha256" >/dev/null)
parent=$cache
if [[ -n "$dest" ]]; then parent=$(dirname "$dest"); fi
stage=$(mktemp -d "$parent/.wind-policy.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$work" base
ln -s "$er/temperature.duckdb" air.duckdb
ln -s "$scr/station-screen.duckdb" screen.duckdb
(cd base;shasum -a256 -c catalog.sha256 >/dev/null;cd weather;shasum -a256 -c catalog.sha256 >/dev/null)
guard duckdb -readonly -list air.duckdb < "$src/s8-signature.sql" > air.csv
cmp air.csv "$ea/database.csv"
guard duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$sca/source.sha256"
guard duckdb -list preflight.duckdb < "$src/wind-input.sql"
shasum -a256 -c wind.sha256 >/dev/null
shasum -a256 -c "$wa/inputs.sha256"
ln -s "$wr/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$wa/grid.sha256"
for name in panel sensors metadata;do cmp "reports/$name.csv" "$wa/$name.csv";done
bash "$src/wind-policy-stage.sh"
mkdir fixture
(cd fixture
 ln -s ../grid grid
 guard duckdb -list < "$src/wind-policy-fixture.sql"
 bash "$src/wind-policy-stage.sh"
 guard duckdb -readonly -list policy.duckdb < "$src/wind-policy-fixture-check.sql")
guard duckdb -list policy.duckdb < "$src/wind-review.sql"
shasum -a256 -c "$wa/review/inputs.sha256"
shasum -a256 -c maxima.sha256 >/dev/null
guard duckdb -list policy.duckdb < "$src/wind-policy-check.sql"
for name in archive days;do cmp "reports/$name.csv" "$wa/$name.csv";done
guard duckdb -readonly -list policy.duckdb < "$src/wind-review-signature.sql" > reports/signature.csv
for f in "$wa/review/"*.csv;do cmp "$f" "reports/${f##*/}";done
cat reports/routes.csv
if [[ -n "$dest" ]];then
 chmod 400 policy.duckdb
 ln policy.duckdb "$dest"
fi
