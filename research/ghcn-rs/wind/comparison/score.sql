SET threads=1;
CREATE TEMP TABLE truth AS FROM 'truth.parquet';
SELECT IF(count(*)=7641 AND count(DISTINCT(station,date))=7641 AND count(DISTINCT station)=169
 AND count(wind_deg)=7598 AND count(wind_ms)=7641 AND (SELECT count(*) FROM 'keys.csv')=7641
 AND (SELECT count(DISTINCT(station,date)) FROM 'keys.csv')=7641
 AND (SELECT count(*) FROM truth JOIN 'keys.csv' USING(station,date) WHERE direction=(wind_deg IS NOT NULL))=7641
 AND bool_and(wind_ms BETWEEN 0 AND 100 AND (wind_deg IS NULL OR wind_deg BETWEEN 0 AND 360)),
 'ok',error('case mismatch')) FROM truth;
CREATE TEMP MACRO angle(v) AS ((v+540)%360)-180;
-- @BEGIN@
CREATE TEMP TABLE predictions AS SELECT string_split(filename,'/')[-2] AS station,* EXCLUDE(filename)
FROM read_csv('@OUT@/*/predictions.csv',filename=true,header=true,strict_mode=true,
 columns={'date':'DATE','wind_ms':'DOUBLE','wind_deg':'DOUBLE'});
SELECT IF(count(*)=169*1096 AND count(*)=count(DISTINCT(station,date))
 AND bool_and((wind_ms IS NULL OR wind_ms BETWEEN 0 AND 100) AND (wind_deg IS NULL OR wind_deg BETWEEN 0 AND 360)),
 'ok',error('bad forecasts')) FROM predictions;
CREATE TEMP TABLE checks AS
 SELECT station,count(*) n,countif(abs(x.wind_ms-y.wind_ms)<=0.100001)/count(x.wind_ms) speed,
 countif(abs(angle(x.wind_deg-y.wind_deg))<=1.000001)/count(x.wind_deg) dir
 FROM 'masked.parquet' x JOIN predictions y USING(station,date) GROUP BY station;
SELECT IF(count(*)=169 AND bool_and(n=1096 AND speed>=0.98 AND dir>=0.98 AND isfinite(speed+dir)),
 'ok',error('calendar or units')) FROM checks;
-- @END@
CREATE TEMP TABLE scored AS
 SELECT station,date,b.wind_ms-a.wind_ms s,angle(b.wind_deg-a.wind_deg) d FROM truth a JOIN predictions b USING(station,date);
SELECT IF(count(*)=7641 AND count(s)=7641 AND count(d)=7598 AND bool_and(isfinite(s) AND (d IS NULL OR isfinite(d))),
 'ok',error('incomplete predictions')) FROM scored;
COPY (SELECT count(DISTINCT station) sites,count(*) AS days,count(d) AS direction_days,
 struct_pack(bias:=avg(s),mae:=avg(abs(s)),rmse:=sqrt(avg(s*s))) AS wind_ms,
 struct_pack(bias:=avg(d),mae:=avg(abs(d)),rmse:=sqrt(avg(d*d))) AS wind_deg
 FROM scored) TO '@FILE@' (format json);
