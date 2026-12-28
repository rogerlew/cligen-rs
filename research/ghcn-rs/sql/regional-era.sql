-- Run inside the 50-response cache with getvariable('sites') set.
CREATE TEMP TABLE sites AS FROM read_csv(getvariable('sites'));
CREATE TEMP TABLE points AS
SELECT split_part(filename,'.',1) AS station,latitude,longitude,
       unnest(hourly.time)::timestamp AS utc,
       unnest(hourly.temperature_2m)::double AS temp,
       unnest(hourly.precipitation)::double AS rain
FROM read_json_auto('USW*.json',filename=true)
WHERE utc_offset_seconds=0 AND hourly_units.temperature_2m='°C' AND hourly_units.precipitation='mm';
CREATE TEMP TABLE aligned AS
SELECT station,latitude,longitude,utc,temp,
       lead(utc) OVER (PARTITION BY station ORDER BY utc) AS next_utc,
       lead(rain) OVER (PARTITION BY station ORDER BY utc) AS rain
FROM points;
SELECT station,date_diff('hour',timestamp '1980-01-01',utc) AS t,temp,rain
FROM aligned JOIN sites USING(station)
WHERE utc>=timestamp '2019-01-01 08:00' AND utc<timestamp '2022-01-01 08:00'
  AND next_utc=utc+interval '1 hour'
  AND abs(latitude-lat)<=0.126 AND abs(longitude-lon)<=0.126
  AND isfinite(temp) AND isfinite(rain) AND rain>=0 AND date_trunc('hour',utc)=utc
ORDER BY station,t;
