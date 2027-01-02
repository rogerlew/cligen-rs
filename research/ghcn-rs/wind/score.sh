#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
shasum -a256 -c forecasts.sha256 >/dev/null
{
 sed '/^-- @ARMS@/,$d' "$src/score.sql"
 for arm in W0 W1 W2 W3 DEM TIME;do sed "s/@A@/$arm/g" "$src/arm.sql"; done
 sed '1,/^-- @ARMS@/d' "$src/score.sql"
} | duckdb -no-agent -csv -bail -readonly wind.duckdb
