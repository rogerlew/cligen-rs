#!/bin/bash
set -euo pipefail
p=$PWD/docs/work-packages/20261228-solar-validation
run=$(realpath "$1")
a=$p/artifacts
(cd "$p/raw/fixture"; shasum -a256 -c "$a/inputs.sha256" "$a/reference.sha256" >/dev/null)
(cd "$run"; shasum -a256 -c "$a/forecasts.sha256" >/dev/null)
sed -e "s|@ROOT@|$p/raw|g;s|@ART@|$a|g;s|@FORECAST@|$run|g;s|@RUN@|$run|g" "$(dirname "$0")/score.sql" |
  duckdb -no-agent -csv -batch -bail :memory:
