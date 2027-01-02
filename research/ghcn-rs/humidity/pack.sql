SET threads=1;
CREATE TEMP TABLE obs AS FROM 'fixture/inputs/channels.parquet';
CREATE TEMP TABLE daily AS
SELECT name AS station,date::DATE AS d,"tdmean (degrees C)"::DOUBLE AS td
FROM read_csv('prism/tdmean-*.part',skip=10,header=true)
JOIN read_csv('sites.csv') ON name=station AND longitude=lon AND latitude=lat
WHERE d BETWEEN DATE '2019-01-01' AND DATE '2022-01-01' AND td BETWEEN -100 AND 65;
SELECT IF(count(*)=38*1097 AND count(distinct (station,d))=38*1097 AND count(distinct station)=38,'ok',error('PRISM keys')) FROM daily;
COPY (SELECT station,list(td ORDER BY d) AS td FROM daily GROUP BY station ORDER BY station)
TO 'fixture/inputs/prism.parquet' (FORMAT parquet,compression zstd);
CREATE TEMP TABLE td AS SELECT station,list_transform(tenths,lambda v: v::DOUBLE/10) AS dew FROM read_json_auto('transport/dew.ndjson',format='newline_delimited');
CREATE TEMP TABLE donor AS SELECT station,list(temp ORDER BY idx) AS tmp FROM '@FX@/inputs/temperature-v1/era.parquet' GROUP BY station
HAVING count(*)=26304 AND count(DISTINCT idx)=26304 AND min(idx)=0 AND max(idx)=26303;
SELECT IF(count(*)=312,'ok',error('donor time')) FROM donor;
CREATE TEMP TABLE target AS SELECT split_part(string_split(filename,'/')[-1],'.',1) AS station,
list(temperature_2m_c ORDER BY utc_hour) AS air, list(precipitation_mm ORDER BY utc_hour) AS precip
FROM read_parquet('@FX@/inputs/weather-v1/era5/*.parquet',filename=true) GROUP BY 1
HAVING count(*)=26304 AND count(DISTINCT utc_hour)=26304 AND min(utc_hour)=341888 AND max(utc_hour)=368191;
SELECT IF(count(*)=50,'ok',error('target time')) FROM target;
CREATE TEMP TABLE era AS SELECT station,coalesce(air,tmp) AS temp,dew,precip FROM td JOIN obs USING(station) LEFT JOIN target USING(station) LEFT JOIN donor USING(station);
SELECT IF(count(*)=319 AND count(distinct station)=319 AND bool_and(len(temp)=26304 AND list_count(temp)=26304 AND list_count(dew)=26304 AND len(dew)=26304) AND
 (SELECT count(*) FROM era JOIN 'sites.csv' USING(station) WHERE list_count(precip)=26304)=47,'ok',error('ERA5 keys')) FROM era;
COPY (FROM era ORDER BY station) TO 'fixture/inputs/era.parquet' (FORMAT parquet,compression zstd);
