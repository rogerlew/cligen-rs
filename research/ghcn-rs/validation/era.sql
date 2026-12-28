SET threads=1;
CREATE TEMP TABLE pos AS FROM read_csv('positions',header=true);
CREATE TEMP TABLE grid AS
SELECT split_part(filename,'.',1) AS batch, coalesce(location_id,0) AS k, latitude,longitude, unnest(hourly.time)::TIMESTAMP AS t,unnest(hourly.temperature_2m)::DOUBLE AS temp
FROM read_json_auto('group-??.json',filename=true,maximum_object_size=50000000)
WHERE utc_offset_seconds=0 AND hourly_units.temperature_2m='°C';
CREATE TEMP TABLE valid AS SELECT station, datediff('hour',TIMESTAMP '2022-01-02 08:00',t)::INTEGER AS idx,temp
FROM grid JOIN pos USING(batch,k)
WHERE t>=TIMESTAMP '2022-01-02 08:00' AND t<TIMESTAMP '2025-01-02 08:00'
AND date_trunc('hour',t)=t AND abs(latitude-lat)<=0.126 AND abs(longitude-lon)<=0.126 AND temp BETWEEN -100 AND 65;
SELECT IF(count(*)=445*26304 AND count(DISTINCT (station,idx))=445*26304,'ok',error('donor ERA5 coverage')) AS era FROM valid;
COPY (FROM valid ORDER BY station,idx) TO 'era.parquet' (FORMAT parquet,compression zstd);
