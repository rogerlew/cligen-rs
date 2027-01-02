.bail on
ATTACH 'docs/work-packages/20261229-station-national/raw/database/climate.duckdb' AS g (READ_ONLY);
ATTACH 'docs/work-packages/20261230-snotel-porter/raw/snotel-climate-v3.duckdb' AS s (READ_ONLY);
SELECT 'GHCN' AS network,schema_id,(SELECT count(*) FROM g.stations) AS stations,
 (SELECT count(*) FROM g.monthly) AS profiles,(SELECT count(*) FROM g.hourly) AS hours FROM g.identity
UNION ALL
SELECT 'SNOTEL',schema_id,(SELECT count(*) FROM s.stations),
 (SELECT count(*) FROM s.monthly),(SELECT count(*) FROM s.hourly) FROM s.identity ORDER BY network;
SELECT count(*) AS complete_days,
 countif(reported_precip_mm IS NOT NULL AND NOT pulse_rejected) AS accepted_daily_controls
 FROM s.daily_controls WHERE hours_in_span=24;
SELECT count(DISTINCT station) FILTER (rain_days>0) AS stations_with_complete_direct_rain_days,
 min(station) FILTER (rain_days>0) AS first_station FROM s.observed_monthly;
SELECT countif(action='uniform') AS uniform_residual_days FROM s.porter_daily;
SELECT station,name,latitude,longitude,elevation_m FROM g.stations WHERE station='USW00094075'
UNION ALL SELECT station,name,latitude,longitude,elevation_m FROM s.stations WHERE station='663:CO:SNTL'
ORDER BY station;
