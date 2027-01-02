#!/bin/bash
# Build target lists from the exact scored keys. No predictions in runtime inputs.
set -euo pipefail
export LC_ALL=C
w=$(cd "$(dirname "$0")/../../../docs/work-packages" && pwd)
cd "${1:?path to scratch containing sn}"
art=$w/20261231-snotel-daily-benchmarks/artifacts
(cd sn && bash "$w/../../research/ghcn-rs/snotel/daily-benchmarks/identity.sh" | cmp - "$art/fixture.sha256")
for panel in wind solar; do
  pkg=$w/20261228-$panel-comparison
  (cd "$pkg/raw/data"; grep -E '  (masked.parquet|keys.csv|sites.csv|native.parquet)$' "$pkg/artifacts/fixture.sha256" | shasum -a256 -c -)
  ln -sfn "$pkg/raw/data" "$panel"
done
pkg=$w/20261228-thermo-comparison
ln -sfn "$pkg/raw/replay-YyywWf" thermo
(cd thermo; grep -E '  (masked.parquet|keys.csv|native.parquet)$' "$pkg/artifacts/fixture.sha256" | shasum -a256 -c -)
ln -sfn "$w/20261228-ghcnh-imputation/artifacts/temperature-offsets.csv" offsets.csv
ln -sfn "$w/20261228-solar-comparison/artifacts/other-counts.csv" seven.csv
(cd "$w/20261228-wind-hybrid/raw/guard/fixture";shasum -a256 -c ../../../artifacts/guard/inputs.sha256 >/dev/null)
(cd "$w/20261228-solar/raw/fixture";grep '  inputs/' ../../artifacts/fixture.sha256 | shasum -a256 -c - >/dev/null)
(cd "$w/20261228-humidity/raw/fixture/inputs";grep -v "  temperature\." ../../../artifacts/input.sha256 | shasum -a256 -c - >/dev/null)
(cd "$w/20261228-ghcnh-imputation/raw/final/inputs/temperature-v1";shasum -a256 -c ../../../../artifacts/temperature-cache.sha256 >/dev/null)
mkdir -p lists
duckdb -no-agent -bail -list :memory: <<'SQL'
SET threads=1;
CREATE TABLE wind AS SELECT station,count(wind_ms) n FROM 'wind/masked.parquet' GROUP BY station;
CREATE TABLE batches AS
 SELECT 'air' batch,station id,station code,date,offset_hours AS shift,true AS paired FROM 'thermo/keys.csv' JOIN 'offsets.csv' USING(station)
 UNION ALL SELECT 'sun',station,station,date,offset_hours,false FROM 'solar/keys.csv' JOIN 'solar/sites.csv' USING(station) JOIN 'seven.csv' USING(station)
 UNION ALL SELECT if(n>=280,'dense','sparse'),station,station,date,offset_hours,direction FROM 'wind/keys.csv' JOIN 'wind/sites.csv' USING(station) JOIN wind USING(station) WHERE n>=280 OR n<200
 UNION ALL SELECT panel,id,sid::VARCHAR,local_day,0,second_field FROM 'sn/keys.csv' JOIN 'sn/wind/stations.parquet' USING(id);
SELECT if(count(*)=38851 AND count(*)=count(DISTINCT(batch,id,date)) AND count(shift)=count(*) AND count(paired)=count(*)
 AND countif(date NOT BETWEEN '1996-01-01' AND '2021-12-31')=0,'ok',error('case identity')) FROM batches;
COPY (SELECT * FROM batches ORDER BY batch,id,date) TO 'batches.csv';
COPY (SELECT batch,count(DISTINCT id) AS sites,count(*) AS days,countif(paired) AS companion_days,
 min(date) AS first_date,max(date) AS last_date,countif(month(date)=2 AND day(date)=29) AS leap_days
 FROM batches GROUP BY batch ORDER BY batch) TO 'inventory.csv';
-- Frozen references are kept outside the inference directories.
COPY (WITH refs AS (
 SELECT 'air' batch,station id,date,tmin_c x,tmax_c y,td_c z FROM 'thermo/native.parquet'
 UNION ALL SELECT 'sun',station,date,solar_mj,NULL,NULL FROM 'solar/native.parquet' JOIN 'seven.csv' USING(station)
 UNION ALL SELECT if(n>=280,'dense','sparse'),station,date,wind_ms,wind_deg,NULL FROM 'wind/native.parquet' JOIN wind USING(station) WHERE n>=280 OR n<200
 UNION ALL SELECT panel,id,local_day,p,q,NULL FROM 'sn/native.csv')
 SELECT * FROM refs ORDER BY batch,id,date) TO 'reference.csv';
SQL
for batch in air sun dense sparse temperature wind solar; do
  awk -F, -v b="$batch" '$1==b {print $3}' batches.csv | sort -u > "lists/$batch"
  awk -F, -v b="$batch" 'NR==1||$1==b' batches.csv > "lists/$batch.csv"
done
for pair in air:thermo sun:solar dense:wind sparse:wind;do
  batch=${pair%:*}
  panel=${pair#*:}
  pin=fixture
  case $batch in sun) pin=other;;dense|sparse) pin=$batch;;esac
  awk -F, 'NR==FNR{keep[$1]=1;next}FNR==1||($1 in keep)' "lists/$batch" "$panel/keys.csv" > keys.csv
  grep '  keys.csv$' "$w/20261228-$panel-comparison/artifacts/$pin.sha256" | shasum -a256 -c -
  rm keys.csv
done
cat inventory.csv
