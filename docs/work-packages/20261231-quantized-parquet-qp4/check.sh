#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
pk=$(dirname "$here")
root=$(cd "$pk/../.." && pwd)
x=$root/research/ghcn-rs/station-explorer
db=${DUCKDB:-"$pk/20261226-ghcn/raw/hourly/national/bin/duckdb"}
cd "$1"
if [[ ! -L delivery ]]; then
  ln -s ../clean/delivery delivery
  ln -s ../clean/intake/g.duckdb g.duckdb
  ln -s ../clean/intake/s.duckdb s.duckdb
fi
cat ../clean/intake/attach.sql "$x/views.sql" "${@:2}" | "$db" -init /dev/null -bail -list :memory:
