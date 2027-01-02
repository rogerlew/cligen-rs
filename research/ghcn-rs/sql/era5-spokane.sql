-- Run from the pinned ERA5 source directory. The CSV emitted on stdout
-- is the optional station feature file. Extra days pad local boundaries.
CREATE TEMP TABLE source AS
SELECT latitude, longitude, utc_offset_seconds, hourly_units,
       unnest(hourly.time)::timestamp AS stamp,
       unnest(hourly.temperature_2m)::double AS temp_c,
       unnest(hourly.precipitation)::double AS rain_mm
FROM read_json_auto('USW00004136-*.json');
CREATE TEMP TABLE hours AS
SELECT stamp, min(temp_c) AS temp_c, min(rain_mm) AS rain_mm
FROM source
GROUP BY stamp
HAVING bool_and(latitude=47.5 AND longitude=-117.5 AND utc_offset_seconds=0
       AND hourly_units.temperature_2m='°C' AND hourly_units.precipitation='mm')
  AND count(temp_c)=count(*) AND count(rain_mm)=count(*)
  AND min(temp_c)=max(temp_c) AND min(rain_mm)=max(rain_mm)
  AND isfinite(min(temp_c)) AND isfinite(min(rain_mm)) AND min(rain_mm)>=0;
CREATE TEMP TABLE aligned AS
SELECT date_diff('hour',timestamp '1980-01-01',h.stamp) AS t,
       h.temp_c, following.rain_mm
FROM hours h JOIN hours following ON following.stamp=h.stamp+interval '1 hour'
WHERE h.stamp>=timestamp '2019-01-01 08:00:00' AND h.stamp<timestamp '2022-01-01 08:00:00';
SELECT t,temp_c,rain_mm FROM aligned
WHERE IF((SELECT count(*) FROM aligned)=26304,true,error('ERA5 clock or value mismatch'))
ORDER BY t;
