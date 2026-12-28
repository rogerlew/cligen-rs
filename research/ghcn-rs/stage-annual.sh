#!/bin/sh
# Run at the repository root after ghcn-impute export. Replays verify an existing cache.
set -eu
test "$#" -eq 1 || { echo 'usage: stage-annual.sh FIXTURE' >&2; exit 2; }
r=research/ghcn-rs
p=docs/work-packages/20261228-ghcnh-imputation
h=docs/work-packages/20261226-ghcn/raw/hourly
inputs=$(realpath "$1")/inputs
test -d "$inputs" && test ! -L "$inputs" || exit 2
bin=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-hourly
sql="$PWD/$r/sql"
cache="$PWD/$p/raw/rain-window/era"
work=$(mktemp -d "$PWD/$p/raw/annual-XXXXXX")
trap 'rm -rf "$work"' EXIT
cp "$inputs/roster.csv" "$work/"
(cd "$work" && shasum -a 256 -c <<'HASH'
d5f389353f1ec0e79333bf18f952d22ea458cf44ec4d6c77bb28692d0e33397b  roster.csv
HASH
duckdb -no-agent -batch -bail -list :memory: < "$sql/rain-window.sql")
(cd "$p/artifacts" && shasum -a 256 -c <<'HASH'
fdd674ce9024708f4d77fb599e0fcc44a203c7d079e71f6697bdd3391072c192  regional-sites.csv
HASH
)
"$r/fetch-rain-window.sh"
(cd "$cache" && duckdb -no-agent -batch -bail -csv :memory: < "$sql/rain-era.sql") > "$work/era.csv"
(cd "$work" && shasum -a 256 -c <<'HASH'
c8d25eacf84403f36c123796a0c96d90451f0891498b988ff1d6ec0620401377  accepted.csv
6f2451fba848f22ffac4cf622b50ce30cf5e5f3ab16ea23a0975cfa165eb3007  edges.csv
cc8b20120fe1938a271fd18316a8f27e00ed97c16db73a071be74e75c81db0df  era.csv
HASH
)
"$bin" "$h" "$work/annual" --annual-donors "$work/accepted.csv"
(cd "$work/annual" && shasum -a 256 -c <<'HASH'
ae85cf1221baa5271110ed8d52f1c9a6424381e625b394288f8374c71ce7cd3c  manifest.csv
HASH
)
mv "$work/edges.csv" "$work/era.csv" "$work/annual/"
test ! -L "$inputs/annual"
if test -e "$inputs/annual"; then
    diff -qr "$work/annual" "$inputs/annual"
else
    mv "$work/annual" "$inputs/annual"
fi
