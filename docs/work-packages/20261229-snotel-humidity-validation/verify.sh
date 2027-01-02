#!/bin/bash
# Rebuild forecasts and visible-only quality diagnostics. No scoring.
set -euo pipefail
dir=$(cd "$(dirname "$0")" && pwd)
driver="$dir/../../../research/ghcn-rs/snotel/r-validation.sh"
bash -c '
 source "$0"
 run_limited duckdb -list < "$pkg/visible.sql"
 cmp reports/visible.csv "$expected/visible.csv"
 for name in width duration grades pooled decision primary;do
   ln -s "$expected/$name.csv" .
 done
 run_limited duckdb -list < "$pkg/diagnostics.sql"
 cmp diagnostics.csv "$expected/diagnostics.csv"
 echo "Verified visible zero runs and aggregate comparisons."
' "$driver"
