#!/bin/bash
set -euo pipefail
p=$PWD/docs/work-packages/20261228-solar
run=$(realpath "$1")
(cd "$p/raw/fixture" && shasum -a256 -c "$p/artifacts/fixture.sha256" >/dev/null)
(cd "$run/forecasts" && shasum -a256 -c "$p/artifacts/forecasts.sha256" >/dev/null)
sed -e "s|@ROOT@|$p/raw|g" -e "s|@RUN@|$run|g" "$(dirname "$0")/score.sql" |
  duckdb -no-agent -csv -batch -bail :memory:
