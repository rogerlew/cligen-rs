SET threads=1;
CREATE TEMP TABLE truth AS FROM 'truth.parquet';
SELECT IF(count(*)=615 AND count(DISTINCT (station,date))=615 AND count(DISTINCT station)=18
AND count(*)=(SELECT count(DISTINCT(station,date)) FROM 'keys.csv')
AND count(*)=(SELECT count(*) FROM 'keys.csv') AND count(*)= (SELECT count(*) FROM 'keys.csv' JOIN truth USING(station,date)),
'ok',error('case mismatch')) FROM truth;
-- External series must match the original calendar and known values.
CREATE TEMP TABLE predictions AS SELECT string_split(filename,'/')[-2] AS station,* EXCLUDE(filename)
FROM read_csv('@OUT@/*/predictions.csv',filename=true,header=true,strict_mode=true,
columns={'date':'DATE','tmin_c':'DOUBLE','tmax_c':'DOUBLE','td_c':'DOUBLE','rh_pct':'DOUBLE'});
SELECT IF(count(*)=18*1096 AND count(*)=count(DISTINCT(station,date)) AND count(rh_pct)=0
AND bool_and((td_c IS NULL OR td_c BETWEEN -110 AND 70) AND (tmin_c IS NULL OR tmin_c BETWEEN -100 AND 70)
 AND (tmax_c IS NULL OR tmax_c BETWEEN -100 AND 70)
 AND (tmin_c IS NULL OR tmax_c IS NULL OR tmin_c<=tmax_c)),'ok',error('bad forecasts')) FROM predictions;
CREATE TEMP TABLE checks AS
SELECT station,count(*) n,
 countif(abs(x.tmin_c-y.tmin_c)<=0.3)/count(x.tmin_c) lo,
 countif(abs(x.tmax_c-y.tmax_c)<=0.3)/count(x.tmax_c) hi,
 countif(abs(x.td_c-y.td_c)<=0.3)/count(x.td_c) dew
FROM 'masked.parquet' x JOIN predictions y USING(station,date) GROUP BY station;
SELECT IF(count(*)=18 AND bool_and(n=1096 AND least(lo,hi,dew)>=0.98 AND isfinite(lo+hi+dew)),
'ok',error('calendar or units')) FROM checks;
CREATE TEMP TABLE scored AS
SELECT station,date,b.tmin_c-a.tmin_c lo,b.tmax_c-a.tmax_c hi,b.td_c-a.td_c td
FROM truth a JOIN predictions b USING(station,date);
SELECT IF(count(*)=615 AND count(lo)=615 AND count(hi)=615 AND count(td)=615 AND bool_and(isfinite(lo+hi+td)),
'ok',error('incomplete predictions')) FROM scored;
COPY (SELECT count(DISTINCT station) sites,count(*) AS days,
 struct_pack(bias:=avg(lo),mae:=avg(abs(lo)),rmse:=sqrt(avg(lo*lo))) AS tmin_c,
 struct_pack(bias:=avg(hi),mae:=avg(abs(hi)),rmse:=sqrt(avg(hi*hi))) AS tmax_c,
 struct_pack(bias:=avg(td),mae:=avg(abs(td)),rmse:=sqrt(avg(td*td))) AS td_c
FROM scored) TO '@FILE@' (format json);
