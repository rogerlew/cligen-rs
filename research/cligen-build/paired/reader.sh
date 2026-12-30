#!/bin/bash
# Exercise the station explorer's view layer with only two immutable inputs.
# The historical site pins the smaller GHCN v2 roster. Adapt its old
# Fullhart-only projection and use v4's existing hourly peak column.
# Leave the historical site and its guard unchanged.
set -euo pipefail
g=$(realpath "$1")
s=$(realpath "$2")
duck=$(realpath "$(command -v duckdb)")
for p in "$g" "$s" "$duck";do
 [[ $p != *"'"* && $p != *'"'* && $p != *'\'* && $p != *$'\n'* && -f $p ]]
done
policy="(version 1)(allow default)(deny network*)(deny file-read* file-write*)
(allow file-read* (subpath \"/System\") (subpath \"/usr\") (subpath \"/dev\")
 (subpath \"/private/etc\") (subpath \"/private/var/db/timezone\") (subpath \"/Library/Apple\")
 (literal \"/\") (literal \"$g\") (literal \"$s\") (literal \"$duck\"))
(allow file-read-metadata)(allow file-write* (literal \"/dev/null\"))"
{
 cat <<SQL
SET threads=4;
SET memory_limit='4GB';
SET max_temp_directory_size='0B';
ATTACH '$g' AS g (READ_ONLY);
ATTACH '$s' AS s (READ_ONLY);
SQL
 sed -e "s/b.\*,p.mx1_mm_h/b.*/" -e "s/fullhart_factor AS mx30_factor,'Fullhart' AS mx30_method/mx30_factor,mx30_method/" research/ghcn-rs/station-explorer/views.sql
 cat <<'SQL'
WITH summary AS (
 SELECT network,count(*) AS stations,count(mx30_factor) AS factors,
 countif(mx30_method='I7') AS i7,sum(span_hours)::BIGINT AS hours
 FROM q0_stations GROUP BY network
), months AS (
 SELECT network,count(*) AS monthly,count(DISTINCT (station,month)) AS unique_months
 FROM q0_monthly GROUP BY network
), series AS (
 SELECT network,count(*) AS rows_read, count(precip_mm) AS rain_hours,
 count(temp_c) AS temp_hours FROM q0_hourly GROUP BY network
)
SELECT *,if(factors=stations AND monthly=12*stations AND monthly=unique_months
 AND hours=rows_read AND rain_hours=hours AND temp_hours=hours AND
 CASE network WHEN 'GHCN' THEN stations=1077 AND hours=213529709 AND i7=19 AND
 (SELECT schema_id FROM g.identity)='station-climate-v4'
 WHEN 'SNOTEL' THEN stations=652 AND hours=111898266 AND i7=139 AND
 (SELECT schema_id FROM s.identity)='snotel-climate-v3' ELSE false END,
 'pass',error('reader mismatch')) AS result
FROM summary JOIN months USING(network) JOIN series USING(network) ORDER BY network;
SQL
} | (cd /; /usr/bin/sandbox-exec -p "$policy" "$duck" -init /dev/null -no-agent -bail -json :memory:) |
 jq -e 'select(length==2 and .[0].network=="GHCN" and .[1].network=="SNOTEL" and all(.[].result; .=="pass"))'
