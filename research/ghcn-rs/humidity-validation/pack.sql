SET threads=1;
CREATE TEMP TABLE sites AS FROM 'sites.csv';
CREATE TEMP TABLE points AS FROM read_csv('locations',delim=' ',header=false,columns={'station':'VARCHAR','lat':'DOUBLE','lon':'DOUBLE'});
CREATE TEMP TABLE lows AS SELECT name station,longitude lon,latitude lat,date::DATE d,"tmin (degrees C)"::DOUBLE tmin FROM read_csv('prism/tmin-*.part',skip=10,header=true);
CREATE TEMP TABLE highs AS SELECT name station,longitude lon,latitude lat,date::DATE d,"tmax (degrees C)"::DOUBLE tmax FROM read_csv('prism/tmax-*.part',skip=10,header=true);
CREATE TEMP TABLE dew AS SELECT name station,longitude lon,latitude lat,date::DATE d,"tdmean (degrees C)"::DOUBLE td FROM read_csv('prism/tdmean-*.part',skip=10,header=true);
CREATE TEMP TABLE valid AS SELECT station,datediff('day',DATE '2015-01-01',d)::INTEGER AS idx,tmin,tmax,td
FROM lows JOIN highs USING(station,lon,lat,d) JOIN dew USING(station,lon,lat,d) JOIN sites USING(station,lat,lon)
WHERE role='test' AND d BETWEEN DATE '2015-01-01' AND DATE '2018-01-01' AND tmin BETWEEN -100 AND tmax AND tmax<=65 AND td BETWEEN -100 AND 65;
SELECT IF(count(*)=52656 AND count(DISTINCT (station,idx))=52656 AND (SELECT count(*) FROM lows)=52656 AND (SELECT count(*) FROM highs)=52656 AND (SELECT count(*) FROM dew)=52656,'ok',error('PRISM keys')) FROM valid;
COPY (SELECT station,idx,tmin,tmax FROM valid ORDER BY station,idx) TO 'base/daily.parquet' (format parquet,compression zstd);
COPY (SELECT station,list(td ORDER BY idx) AS td FROM valid GROUP BY station ORDER BY station) TO 'base/prism.parquet' (format parquet,compression zstd);
CREATE TEMP TABLE raw AS SELECT station,field,list_transform(tenths,lambda v:v::DOUBLE/10) AS x FROM read_json_auto('transport/series.ndjson',format='newline_delimited') JOIN points USING(station);
SELECT IF(count(*)=890 AND count(DISTINCT (station,field))=890 AND bool_and(len(x)=26304 AND list_count(x)=26304 AND (field<>'precipitation' OR station IN (SELECT station FROM sites))),'ok',error('ERA5 keys')) FROM raw;
CREATE TEMP TABLE grid AS SELECT station,first(x) FILTER(field='temperature_2m') AS temp,first(x) FILTER(field='dew_point_2m') AS dew,first(x) FILTER(field='precipitation') AS precip FROM raw GROUP BY station;
COPY (FROM grid ORDER BY station) TO 'base/era.parquet' (format parquet,compression zstd);
COPY (SELECT station,(generate_subscripts(temp,1)-1)::INTEGER AS idx,unnest(temp) AS temp FROM grid ORDER BY station,idx) TO 'base/hourly.parquet' (format parquet,compression zstd);
COPY (SELECT station,t AS x FROM 'base/channels.parquet' ORDER BY station) TO 'base/stations.parquet' (format parquet,compression zstd);
