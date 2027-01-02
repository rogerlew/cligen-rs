#!/bin/bash
# Reuse the same definitions as climate/publish.sh on a station-only input.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
sed -n '/^CREATE TABLE daily AS/,/^ FROM support GROUP BY station,y ORDER BY station,y;/p
/^CREATE TEMP MACRO pop_skew/,/^ GROUP BY station,m,complete_months/p
/^CREATE TEMP TABLE original AS/,/^ FROM tagged LEFT JOIN peaks/p' "$src/../../../station-national/publish.sql" |
sed 's/^CREATE TABLE /CREATE TEMP TABLE new_/
s/FROM hourly GROUP BY/FROM hourly WHERE sid=155 GROUP BY/
s/FROM daily/FROM new_daily/g
s/FROM support/FROM new_support/g
s/count(month_peak_mm) AS complete_months,/count(month_peak_mm) AS complete_months,avg(month_peak_mm) AS mx1_mm_h,/
s/complete_months,mx30_mm_h/complete_months,mx1_mm_h,mx30_mm_h/g'
