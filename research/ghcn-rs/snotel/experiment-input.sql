.bail on
-- Run in the same session after baseline-input.sql.
COPY (SELECT r.sid,s.elevation_m,round((r.lat+90)*4)::INT||'_'||round((r.lon+180)*4)::INT AS cell
 FROM roster r JOIN stations s USING(id) ORDER BY sid) TO 'features.parquet';
SELECT if(count(*)=534 AND count(DISTINCT cell)=404 AND count(elevation_m)=534,
 'pass',error('development grid roster')) AS features FROM 'features.parquet';
