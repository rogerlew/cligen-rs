#!/bin/bash
# Standard archive API path for rebuilding without the original bulk strips.
set -euo pipefail
split -l 24 points group-
for group in group-??;do
  [[ -s "$group.json" ]] && continue
  lat=$(cut -d' ' -f2 "$group"|paste -sd, -)
  lon=$(cut -d' ' -f3 "$group"|paste -sd, -)
  elev=$(awk '{print "nan"}' "$group"|paste -sd, -)
  url="https://archive-api.open-meteo.com/v1/archive?latitude=$lat&longitude=$lon&models=era5&elevation=$elev&cell_selection=nearest&start_date=2019-01-01&end_date=2022-01-01&hourly=dew_point_2m&timezone=GMT"
  curl -fsS --retry 2 --max-time 120 "$url" -o "$group.tmp"
  jq -e 'type=="array"' "$group.tmp" >/dev/null
  mv "$group.tmp" "$group.json"
done
echo 'batch,k,station,lat,lon' > positions
awk '{print FILENAME","FNR-1","$1","$2","$3}' group-?? >> positions
duckdb -no-agent -batch -bail :memory: <<'SQL'
SET threads=1;
CREATE TEMP TABLE loc AS FROM read_csv('positions',header=true);
CREATE TEMP TABLE data AS SELECT split_part(filename,'.',1) AS batch,coalesce(location_id,0) AS k,
latitude,longitude,unnest(hourly.time)::TIMESTAMP AS utc,unnest(hourly.dew_point_2m)::double AS dew
FROM read_json_auto('group-??.json',filename=true,maximum_object_size=50000000)
WHERE utc_offset_seconds=0 AND hourly_units.dew_point_2m='°C';
CREATE TEMP TABLE valid AS SELECT station,list(round(dew*10)::int ORDER BY utc) AS tenths
FROM data JOIN loc USING(batch,k) WHERE abs(latitude-lat)<=0.126 AND abs(longitude-lon)<=0.126
AND utc>=TIMESTAMP '2019-01-01 08:00' AND utc<TIMESTAMP '2022-01-01 08:00'
AND date_trunc('hour',utc)=utc AND dew BETWEEN -100 AND 65
GROUP BY station HAVING count(*)=26304 AND count(distinct utc)=26304;
SELECT IF(count(*)=319,'ok',error('hourly coverage')) FROM valid;
COPY (FROM valid ORDER BY station) TO 'dew.ndjson' (format JSON);
SQL
