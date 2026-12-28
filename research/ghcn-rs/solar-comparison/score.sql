SET threads=1;
CREATE TEMP TABLE truth AS FROM 'truth.parquet';
SELECT IF(count(*)=1008 AND count(DISTINCT (station,date))=1008 AND count(DISTINCT station)=27
AND count(*)=(SELECT count(DISTINCT(station,date)) FROM 'keys.csv')
AND count(*)=(SELECT count(*) FROM 'keys.csv') AND count(*)=(SELECT count(*) FROM 'keys.csv' JOIN truth USING(station,date))
AND bool_and(solar_mj BETWEEN 0 AND 60),'ok',error('case mismatch')) FROM truth;
-- External calendar and visible-value check.
CREATE TEMP TABLE predictions AS SELECT string_split(filename,'/')[-2] AS station,* EXCLUDE(filename)
FROM read_csv('@OUT@/*/predictions.csv',filename=true,header=true,strict_mode=true,
columns={'date':'DATE','solar_mj':'DOUBLE'});
SELECT IF(count(*)=27*1096 AND count(*)=count(DISTINCT(station,date))
 AND bool_and(solar_mj IS NULL OR solar_mj BETWEEN 0 AND 60),'ok',error('bad forecasts')) FROM predictions;
CREATE TEMP TABLE checks AS
SELECT station,count(*) n,countif(abs(x.solar_mj-y.solar_mj)<=0.1)/count(x.solar_mj) agree
FROM 'masked.parquet' x JOIN predictions y USING(station,date) GROUP BY station;
SELECT IF(count(*)=27 AND bool_and(n=1096 AND agree>=0.98 AND isfinite(agree)),
'ok',error('calendar or units')) FROM checks;
CREATE TEMP TABLE scored AS
SELECT station,date,b.solar_mj-a.solar_mj err FROM truth a JOIN predictions b USING(station,date);
SELECT IF(count(*)=1008 AND count(err)=1008 AND bool_and(isfinite(err)),
'ok',error('incomplete predictions')) FROM scored;
COPY (SELECT count(DISTINCT station) sites,count(*) AS days,
 struct_pack(bias:=avg(err),mae:=avg(abs(err)),rmse:=sqrt(avg(err*err))) AS solar_mj
FROM scored) TO '@FILE@' (format json);
