#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
national="$src/../../station-national/publish.sql"
test ! -e candidate.duckdb
{
 cat "$src/schema.sql"
 for ((i=0;i<652;i+=16));do
  echo "SET VARIABLE batch_start=$i;"
  cat "$src/hourly.sql"
  echo "SELECT $i AS batch;"
 done
 echo 'CHECKPOINT;'
 sed -n '/^CREATE TABLE daily AS/,/^DETACH base;/p' "$national" | sed '/^DETACH base;/d;s/count(\*)=202 AND/count(*)=652 AND/;s/count(month_peak_mm) AS complete_months,/count(month_peak_mm) AS complete_months,avg(month_peak_mm) AS mx1_mm_h,/;s/complete_months,mx30_mm_h/complete_months,mx1_mm_h,mx30_mm_h/g'
 cat "$src/finish.sql"
} | duckdb -list candidate.duckdb
