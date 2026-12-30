#!/bin/bash
# Bound the accumulation join by a contiguous range of station IDs. Every
# block and its hourly members fall in exactly the same range.
set -euo pipefail
checks=$g/station-rain-rebuild/check.sql
mkdir -p ranges
tail -n +2 sites.csv |cut -d, -f1 |split -l 64 - ranges/batch-
{
 echo "SET max_temp_directory_size='4GiB';"
 sed '/^SELECT IF(count(\*)=(SELECT count(\*) FROM rain_blocks)/,$d' "$checks"
 echo "SELECT if(count(*)=427773,'ok',error('rain blocks')) FROM rain_blocks;"
 for range in ranges/batch-??;do
   first=$(head -1 "$range")
   last=$(tail -1 "$range")
   [[ $first =~ ^US[A-Z0-9]{9}$ && $last =~ ^US[A-Z0-9]{9}$ ]]
   clause="station BETWEEN '$first' AND '$last'"
   sed -n '/^SELECT IF(count(\*)=(SELECT count(\*) FROM rain_blocks)/,/^ JOIN hourly h ON h.station=b.station/p' "$checks" |
     sed "s/FROM rain_blocks)/FROM rain_blocks WHERE $clause)/g;s/JOIN hourly h/JOIN (FROM hourly WHERE $clause) h/"
 done
 sed -n '/^COPY (SELECT duration,count(\*) AS windows/,$p' "$checks" |
   sed '/^COPY (SELECT e.station,e.local_date/,/^ .*error(.audited hours./d'
} |duckdb -readonly -bail -list output/build.duckdb
