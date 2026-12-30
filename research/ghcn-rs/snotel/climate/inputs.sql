.bail on
SET threads=8;
SET memory_limit='8GB';
CREATE TEMP VIEW original AS SELECT split_part(parse_filename(filename),'.',1)::INT sid,* EXCLUDE(filename) FROM read_parquet('observed/*.parquet',filename=true);
CREATE TEMP VIEW p AS SELECT split_part(parse_filename(filename),'.',1)::INT sid,* EXCLUDE(filename) FROM read_parquet('precip/*.parquet',filename=true);
CREATE TEMP VIEW c AS SELECT split_part(parse_filename(filename),'.',1)::INT sid,* EXCLUDE(filename) FROM read_parquet('controls/*.parquet',filename=true);
CREATE TEMP TABLE sensors AS SELECT *,coalesce(instant,mean_rh) rh,
 (dew_f-32)*5/9 dew,mph*0.44704 speed,coalesce(sradv,swinv) watts FROM 'aux/*.parquet';
SELECT if(countif(sradv IS NOT NULL AND swinv IS NOT NULL)=0,'pass',error('solar duplicate')) AS conflict FROM sensors;
CREATE TEMP TABLE expected AS FROM 'expected.parquet';
CREATE TEMP TABLE actual AS
 WITH counts AS (SELECT * FROM (SELECT sid,count(temp) AS temp FROM original GROUP BY 1)
 JOIN (SELECT sid,count(gauge) AS gauge,count(direct) AS rain_direct FROM p GROUP BY 1) USING(sid)
 JOIN (SELECT sid,count(low) AS tmin_day,count(high) AS tmax_day,count(total) AS rain_day FROM c GROUP BY 1) USING(sid)
 LEFT JOIN (SELECT sid,count(rh) AS humidity,count(dew) AS dewpoint,count(watts) AS solar,count(speed) AS wind_speed,
 countif(speed=0 OR (speed>0 AND bearing IS NOT NULL)) AS wind_vector FROM sensors GROUP BY 1) USING(sid))
 SELECT id,field,coalesce(n,0) n FROM (FROM counts UNPIVOT INCLUDE NULLS(n FOR field IN (COLUMNS(* EXCLUDE(sid))))) JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=7172 AND countif(a.n IS DISTINCT FROM e.n)=0,'pass',error('screen mismatch')) AS input_counts
 FROM actual a FULL JOIN expected e USING(id,field);
CREATE TEMP TABLE overlay AS FROM 'pred/*.parquet' FULL JOIN 's8/*.parquet' USING(sid,t);
SELECT if(count(*)=1037087 AND count(distinct(sid,t))=count(*) AND countif(s8 IS NULL OR s7 IS NULL OR NOT isfinite(s8) OR abs(s8-s7)>10)=0,'pass',error('S8')) AS overlay FROM overlay;
CREATE TEMP TABLE stations AS SELECT * FROM 'stations.parquet'
 JOIN (SELECT sid,min(t) first_t,max(t)+1 stop_t FROM original WHERE temp IS NOT NULL GROUP BY sid) USING(sid);
SELECT if(count(*)=652 AND sum(stop_t-first_t)=111898266 AND sum(stop_t//24-(first_t+23)//24)=4662393 AND
 countif(first_t<lo OR stop_t>stop)=0,'pass',error('support')) AS bounds FROM stations;
COPY (FROM stations WHERE first_t<>lo OR stop_t<>stop) TO 'clip.csv' (HEADER);
CREATE TEMP VIEW aux AS SELECT * FROM sensors JOIN stations USING(sid) WHERE t>=first_t AND t<stop_t;
COPY (SELECT s.*,a.* EXCLUDE(sid) FROM stations s LEFT JOIN (SELECT sid,
 min(t) FILTER(rh IS NOT NULL) rh_first,max(t) FILTER(rh IS NOT NULL)+1 rh_stop,
 min(t) FILTER(dew IS NOT NULL) td_first,max(t) FILTER(dew IS NOT NULL)+1 td_stop,
 min(t) FILTER(speed IS NOT NULL) s_first,max(t) FILTER(speed IS NOT NULL)+1 s_stop,
 min(t) FILTER(bearing IS NOT NULL) d_first,max(t) FILTER(bearing IS NOT NULL)+1 d_stop,
 min(t) FILTER(watts IS NOT NULL) r_first,max(t) FILTER(watts IS NOT NULL)+1 r_stop
 FROM aux GROUP BY 1) a USING(sid) ORDER BY sid) TO 'panel.parquet';
SET threads=1;
COPY (SELECT sid,t,watts,greatest(qa,qb) q FROM aux WHERE watts IS NOT NULL) TO 'solar/source' (FORMAT parquet,PARTITION_BY(sid));
COPY (SELECT sid,t,speed,bearing,qs,qd FROM aux WHERE speed IS NOT NULL OR bearing IS NOT NULL) TO 'wind/source' (FORMAT parquet,PARTITION_BY(sid));
COPY (SELECT sid,t,rh,dew,if(qi>0,qi,qm) qr,qt qd,if(qi>0,1,if(qm>0,2,0)) AS source FROM aux WHERE rh IS NOT NULL OR dew IS NOT NULL) TO 'humidity/source' (FORMAT parquet,PARTITION_BY(sid));
SET threads=8;
SET threads=1;
COPY (SELECT sid,t,qc,if(method>0,if(s8 IS NOT NULL AND s7=temp,s8,error('S7 disagreement')),temp) temp,
 if(s8<>s7,5,method) AS method,review FROM 'filled/*.parquet' LEFT JOIN overlay USING(sid,t)) TO 'humidity/temperature' (FORMAT parquet,PARTITION_BY(sid));
