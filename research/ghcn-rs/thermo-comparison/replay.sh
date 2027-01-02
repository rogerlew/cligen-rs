#!/bin/bash
# Offline native replay only. All external dispatches require new isolated runners.
set -euo pipefail
r=$PWD/research/ghcn-rs/thermo-comparison
p=$PWD/docs/work-packages/20261228-thermo-comparison
a="$p/artifacts"
w=$(mktemp -d "$p/raw/replay-XXXXXX")
cd "$w"
cp "$p/raw/bulk"/weather.{parquet,json} .
grep '  weather\.' "$a/fixture.sha256" | shasum -a256 -c -
duckdb -no-agent -batch -bail -csv :memory: <<'SQL'
COPY (SELECT station,field,list(value ORDER BY utc) x FROM 'weather.parquet'
CROSS JOIN LATERAL (VALUES ('shortwave_radiation',sol),('wind_u_component_10m',u),
 ('wind_v_component_10m',v),('precipitation',precip)) AS a(field,value)
GROUP BY station,field ORDER BY station,field) TO 'weather.ndjson' (format json);
SQL
cd "$OLDPWD"
"$r/stage.sh" "$w"
cd "$w"
shasum -a256 -c "$a/fixture.sha256"
cmp counts.csv "$a/counts.csv"
sed -e '/^-- External/,/^CREATE TEMP TABLE scored AS/c\
CREATE TEMP TABLE predictions AS FROM native_source;\
CREATE TEMP TABLE scored AS
' -e 's|@FILE@|native.json|' "$r/score.sql" > replay.sql
{ echo "CREATE VIEW native_source AS FROM 'native.parquet';";cat replay.sql; } |duckdb -no-agent -batch -bail -csv :memory:
cmp native.json "$a/native.json"
rm weather.ndjson
rm -r bundle
