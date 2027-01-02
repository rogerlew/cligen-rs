#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
receipts=$PWD/docs/work-packages/20261228-wind/artifacts
prior=$(cd "$1" && pwd)
(cd "$prior"
 grep -E '  (sites|blocks)\.csv$' "$receipts/source.sha256" | shasum -a256 -c -
 grep -E '  (fold/G/inputs/|cache/)' "$receipts/inputs.sha256" | shasum -a256 -c - >/dev/null)
parent=$prior/fold/G/inputs/training.parquet
visible=3677732 calms=280687 leap=3566 salt=''
if [[ $# -eq 3 ]];then
 old=$(cd "$3" && pwd)
 (cd "$old/fixture";shasum -a256 -c "$receipts/../../20261228-wind-hybrid/artifacts/inputs.sha256" >/dev/null)
 parent=$old/fixture/inputs/training.parquet
 visible=3024817 calms=231356 leap=2776 salt='guard-'
fi
cd "$2"
mkdir -p fixture/inputs
cp "$prior"/{sites,blocks}.csv .
cp "$parent" parent.parquet
cp "$prior/fold/G/inputs/roles" fixture/inputs/
cp -R "$prior/cache" fixture/inputs/
{
 sed '/^-- @WIDTHS@/,$d' "$here/stage.sql"
 for pair in 720:1 168:2 24:6 6:24 1:48;do
  sed "s/@W@/${pair%:*}/g;s/@N@/${pair#*:}/g" "$here/allocate.sql"
 done
 sed '1,/^-- @WIDTHS@/d' "$here/stage.sql"
} | sed "s/@VISIBLE@/$visible/g;s/@CALMS@/$calms/g;s/@LEAP@/$leap/g;s/@SALT@/$salt/g" |
 duckdb -no-agent -csv -bail hybrid.duckdb
if [[ -n $salt ]];then
 duckdb -no-agent -bail -csv -readonly hybrid.duckdb "
 WITH old AS (SELECT station,unnest(range(begin_hr,begin_hr+width)) AS hr FROM '$old/schedule.csv')
 SELECT if(count(*)=0,'ok',error('old answers present')) AS disjoint FROM available JOIN old USING(station,hr)"
fi
(cd fixture;shasum -a256 inputs/{training.parquet,roles} inputs/cache/*) >inputs.sha256
shasum -a256 schedule.csv coverage.csv >mask.sha256
cat coverage.csv
