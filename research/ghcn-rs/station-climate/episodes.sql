SET threads=6;
SET memory_limit='6GB';
ATTACH 'weather.duckdb' AS w (READ_ONLY);
CREATE TEMP TABLE peaks AS
 WITH daily AS (SELECT station,date '1980-01-01'+((hr+offset_hours)//24)::int AS dt,
 countif(precipitation>0) wet,sum(precipitation) raw_mm,max(precipitation) peak,min(hr) a
 FROM 'weather/obs/*.parquet' JOIN 'sites.csv' USING(station) GROUP BY 1,2 HAVING round(raw_mm,1)>=100)
 SELECT x.*,tmax_c tm FROM daily x JOIN w.daily d ON x.station=d.station AND x.dt=d.local_date;
CREATE TEMP TABLE p AS SELECT *, 'weather/grid/'||y||'_'||x||'.parquet' AS file FROM peaks JOIN 'sites.csv' USING(station);
SET VARIABLE g=(SELECT list(distinct file) FROM p);
CREATE TEMP TABLE era AS SELECT station,dt,sum(precipitation) era FROM p JOIN read_parquet(getvariable('g'),filename=true) ON filename=file AND hr BETWEEN a-6 AND a+29 GROUP BY ALL;
CREATE TEMP TABLE local AS SELECT station,dt,max(tenths)/10. dmax,max(tenths) FILTER(day_key=dt)/10. d FROM p LEFT JOIN (SELECT station AS id,dt AS day_key,tenths FROM 'daily.parquet') v ON id=station AND day_key BETWEEN dt-1 AND dt+1 GROUP BY 1,2;
CREATE TEMP TABLE obs AS SELECT station AS donor,start_hr+generate_subscripts(vals,1)-1 h,unnest(vals) v FROM 'donors.parquet';
CREATE TEMP TABLE regional AS SELECT station,dt,max(mm) nearby FROM (SELECT station,dt,donor,sum(v) FILTER(v<150) mm FROM p JOIN 'edges.csv' USING(station) JOIN obs USING(donor) WHERE h BETWEEN a-6 AND a+29 GROUP BY 1,2,3) GROUP BY 1,2;
COPY (SELECT station,dt,a,round(raw_mm,1) AS raw_mm,peak,wet,tm,round(era,5) AS era,d,dmax,round(nearby,1) AS nearby FROM p JOIN era USING(station,dt) JOIN local USING(station,dt) LEFT JOIN regional USING(station,dt) ORDER BY 1,2) TO 'episodes.parquet' (FORMAT parquet);
