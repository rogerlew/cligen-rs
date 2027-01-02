#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs/humidity-validation
a=$PWD/docs/work-packages/20261228-humidity-validation/artifacts
s=$1
run=$2
(cd "$s";shasum -a256 -c "$a/keys.sha256";cd base;shasum -a256 -c "$a/cache.sha256")
(cd "$run/10-1";shasum -a256 -c "$a/air.sha256" >/dev/null;shasum -a256 HV*/* |cmp - "$a/forecasts.sha256")
mkdir "$3"
cd "$3"
sed "s|@A@|$a|g;s|@S@|$s|g;s|@RUN@|$run|g" "$r/blind.sql" > blind.sql
duckdb -no-agent -batch -bail -csv :memory: < blind.sql
