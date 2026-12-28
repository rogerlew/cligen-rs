#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$1"
case "$2" in
 hybrid) pred=1416086 scored=652915 short=90262 calm=49331 leap=790 arms=4 extra='' ;;
 hybrid-guard) pred=1942167 scored=526081 short=73744 calm=40343 leap=511 arms=5
   extra=',(W5G_s,W5G_d,W5G_r) AS W5G' ;;
 *) exit 2 ;;
esac
shasum -a256 -c forecasts.sha256 >/dev/null
sed "s/@PRED@/$pred/g;s/@SCORED@/$scored/g;s/@SHORT@/$short/g;s/@CALM@/$calm/g;s/@LEAP@/$leap/g;s/@ARMS@/$arms/g;s/@GUARD@/$extra/g" "$here/score.sql" |
 duckdb -no-agent -csv -bail -readonly hybrid.duckdb
