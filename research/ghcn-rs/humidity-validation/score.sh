#!/bin/bash
# Usage from repo root: score.sh STAGE RUN NEW_RESULT synthetic|locked
set -euo pipefail
r=$PWD/research/ghcn-rs/humidity-validation
a=$PWD/docs/work-packages/20261228-humidity-validation/artifacts
n=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/mask-1397b0e217b4e086
[[ $# == 4 && $1 = /* && $2 = /* && $3 = /* ]] || exit 2
if [[ $4 == locked ]];then
    shasum -a 256 -c "$a/implementation.sha256" >/dev/null
else
    [[ $4 == synthetic ]]
fi
"$r/blind.sh" "$1" "$2" "$3"
cmp "$3/routes.csv" "$a/routes.csv"
cd "$3"
if [[ $4 == synthetic ]];then
    echo "CREATE TEMP TABLE actual AS SELECT station,idx,element,IF(element='relative_humidity',55.,3.) AS actual FROM expected;" > project.sql
else
    files=$(awk -F, -v dir="$n" 'NR>1{printf "%s%c%s/%s/%s/answers.parquet%c",(NR>2?",":""),39,dir,$6,$1,39}' "$a/sites.csv")
    sed "s|@FILES@|$files|g" "$r/project.sql" > project.sql
fi
cat blind.sql project.sql "$r/score.sql" |duckdb -no-agent -batch -bail -csv :memory:
cmp routes.csv "$a/routes.csv"
