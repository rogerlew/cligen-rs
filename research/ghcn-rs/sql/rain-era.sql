-- Validate padded source clocks before shifting totals. Run from the ERA cache.
CREATE TEMP TABLE grid AS
SELECT split_part(filename,'.',1) AS id,
  unnest(hourly.time)::timestamp AS stamp,
  unnest(hourly.precipitation)::DOUBLE AS rain
FROM read_json_auto('USW*.json',filename=true)
WHERE utc_offset_seconds=0 AND hourly_units.precipitation='mm';
CREATE TEMP TABLE clock AS
SELECT id,count(*) AS rows, count(DISTINCT stamp) AS hours,
       countif(stamp=date_trunc('hour',stamp) AND rain>=0 AND isfinite(rain)) AS ok
FROM grid GROUP BY id HAVING rows=26328 AND hours=26328 AND ok=26328
  AND min(stamp)=timestamp '2019-01-01 00:00:00' AND max(stamp)=timestamp '2022-01-01 23:00:00';
SELECT id, date_diff('hour',timestamp '1980-01-01',stamp)-1 AS t,rain
FROM grid JOIN clock USING(id)
WHERE stamp>timestamp '2019-01-01 08:00:00' AND stamp<=timestamp '2022-01-01 08:00:00'
ORDER BY id,t;
