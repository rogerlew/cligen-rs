#!/bin/bash
# Verification only. Recompute summaries from the frozen final hourly rows,
# with one reduction thread. This file is deliberately outside the build kit.
set -euo pipefail
ref=$(realpath "$1")
out=$2
[[ $ref != *"'"* && ! -e $out && ! -L $out && ! -e $out.json && ! -L $out.json ]]
b0=docs/work-packages/20261230-cligen-build-b0/artifacts/baseline.json
echo "$(jq -er .networks.snotel.artifact.sha256 "$b0")  $ref"|shasum -a256 -c -
g=research/ghcn-rs
[[ $(duckdb -no-agent -version | awk '{print $1,$NF}') == "v2.0.1 8d78114e90" ]]
recipes=(research/cligen-build/snotel/reference.sh "$g/station-national/publish.sql" "$g/snotel/climate/finish.sql")
recipe=$(shasum -a256 "${recipes[@]}"|shasum -a256|cut -d" " -f1)
{
cat <<SQL
ATTACH '$ref' AS frozen (READ_ONLY);
SET memory_limit='10GB';
SET max_temp_directory_size='4GiB';
SET preserve_insertion_order=true;
CREATE TEMP VIEW hourly AS FROM frozen.hourly;
CREATE TEMP VIEW stations AS FROM frozen.stations;
SQL
# Include the thread setting immediately before the daily aggregation.
sed -n '/^SET threads=1;$/,/^CREATE VIEW reviewed AS/p' "$g/station-national/publish.sql" |
  sed '/^CREATE VIEW reviewed AS/d;s/count(\*)=202 AND/count(*)=652 AND/;s/count(month_peak_mm) AS complete_months,/count(month_peak_mm) AS complete_months,avg(month_peak_mm) AS mx1_mm_h,/;s/complete_months,mx30_mm_h/complete_months,mx1_mm_h,mx30_mm_h/g'
cat <<'SQL'
UPDATE monthly m SET mx30_mm_h=m.mx1_mm_h*s.mx30_factor FROM stations s
 WHERE m.station=s.station AND s.mx30_method='I7' AND m.mx30_mm_h IS NULL;
-- The Porter correction recomputes the peak means on that one site's
-- year/month support. The small join has a different reduction order
-- from the national join. Derive all twelve from final hourly support.
CREATE TEMP TABLE porter_support AS FROM support
 WHERE station='2170:NV:SNTL' ORDER BY station,y,m;
CREATE TEMP TABLE porter_peaks AS
 SELECT station,m,count(month_peak_mm) AS complete_months,avg(month_peak_mm) AS mx1,
 avg(month_peak_mm)*fullhart_factor AS mx30
 FROM porter_support JOIN stations USING(station) GROUP BY station,m,fullhart_factor;
SELECT IF(count(*)=12 AND count(mx30)=12,'ok',error('Porter peak panel')) FROM porter_peaks;
UPDATE monthly a SET mx1_mm_h=b.mx1,mx30_mm_h=b.mx30 FROM porter_peaks b
 WHERE a.station=b.station AND a.month=b.m;
CREATE TABLE controls AS FROM frozen.controls;
SQL
sed -n '/^CREATE VIEW daily_controls AS/,/^CHECKPOINT;/p' "$g/snotel/climate/finish.sql"
} |duckdb -bail -list "$out"
test ! -e "$out.wal"
test "$recipe" = "$(shasum -a256 "${recipes[@]}"|shasum -a256|cut -d" " -f1)"
jq -n --arg source "$(jq -er .networks.snotel.artifact.sha256 "$b0")" \
 --arg output "$(shasum -a256 "$out"|cut -d' ' -f1)" --arg recipe "$recipe" \
 '{source_sha256:$source,output_sha256:$output,recipe_sha256:$recipe}' > "$out.json"
