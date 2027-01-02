-- Keep station identity with each nearest-cell point series.
WITH points AS (
 SELECT split_part(filename,'.',1) AS station,
        unnest(hourly.time)::timestamp AS stamp,
        unnest(hourly.temperature_2m)::double AS temp_c
 FROM read_json_auto('USW*.json', filename=true)
 WHERE utc_offset_seconds=0 AND hourly_units.temperature_2m='°C'
)
SELECT station,date_diff('hour',timestamp '1980-01-01',stamp) AS t,temp_c
FROM points
WHERE stamp>=timestamp '2019-01-01 08:00:00' AND stamp<timestamp '2022-01-01 08:00:00'
ORDER BY station,t;
