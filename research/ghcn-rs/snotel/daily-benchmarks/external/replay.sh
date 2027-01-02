#!/bin/bash
# Run only in a fresh verified D1 staging directory. Does not launch a comparator.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
a=$(cd "$here/../../../../../docs/work-packages/20261231-snotel-daily-benchmarks/artifacts" && pwd)
bash "$here/../identity.sh" | cmp - "$a/fixture.sha256"
bash "$here/weather.sh"
shasum -a256 -c "$a/weather.sha256"
duckdb -no-agent -list :memory: < "$here/samples.sql"
cmp samples.json "$a/samples.json"
duckdb -no-agent -list :memory: < "$here/zero.sql"
cmp zero.json "$a/zero.json"
mkdir padded
cd padded
ln -s ../{temperature,solar,wind,rain,humidity,keys.csv,truth.csv,native.csv} .
duckdb -no-agent -list :memory: < "$here/pad.sql"
duckdb -no-agent -list :memory: < "$here/weather.sql"
# Keep the original unpadded availability classification. Inventory drives
# only the number of rows in each padded file.
cp ../groups.csv groups.csv
shasum -a256 -c "$a/padded.sha256"
node "$here/stage.mjs" "$PWD/data"
