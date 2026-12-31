.bail on
SET threads=1;
SET memory_limit='1800MB';
CREATE MACRO station(f) AS split_part(parse_filename(f),'.',1)::INT;
CREATE MACRO complete(t) AS count(*)=24 AND count(DISTINCT t)=24;
CREATE MACRO strength(s,b) AS sqrt(avg(s*sin(radians(b)))^2+avg(s*cos(radians(b)))^2);
CREATE MACRO bearing_of(s,b) AS (degrees(atan2(avg(s*sin(radians(b))),avg(s*cos(radians(b)))))+360)%360;
CREATE TABLE sites AS FROM 'wind/stations.parquet';
SELECT if(count(*)=534 AND count(DISTINCT id)=534 AND count(DISTINCT sid)=534
 AND countif(utc_offset NOT IN (-8,-9) OR first_t<140256 OR stop_t>368184)=0,
 'pass',error('identity')) FROM sites JOIN 'temperature/stations.parquet' USING(sid,id,utc_offset)
 JOIN 'solar/start/stations.parquet' USING(sid,id,utc_offset,first_t,stop_t);

-- Confirm each hidden reading is absent from both the hourly and daily input.
CREATE VIEW tm AS SELECT station(filename) sid,t,temp,qc
 FROM read_parquet('temperature/masked/*.parquet',filename=true);
CREATE VIEW ctl AS SELECT station(filename) sid,* EXCLUDE(filename)
 FROM read_parquet('temperature/suppressed/controls/*.parquet',filename=true);
CREATE TABLE td AS SELECT sid,t//24 AS d,min(temp) x,max(temp) y
 FROM tm WHERE temp IS NOT NULL GROUP BY 1,2 HAVING complete(t);
SELECT if(count(*)=3065316 AND countif(x IS NULL AND
 (low IS NOT NULL OR high IS NOT NULL OR ql<>0 OR qh<>0))=0,
 'pass',error('daily control leak')) FROM ctl LEFT JOIN td ON ctl.sid=td.sid AND ctl.day=td.d;
CREATE TABLE tk AS SELECT * FROM 'temperature/key/*.parquet';
SELECT if(count(*)=3237123 AND count(DISTINCT(sid,t))=count(*) AND countif(temp IS NOT NULL
 OR qc<>0 OR t<first_t OR t>=stop_t OR NOT isfinite(truth))=0,
 'pass',error('temperature projection')) FROM tk JOIN tm USING(sid,t) JOIN sites USING(sid);
CREATE TABLE temp AS SELECT sid,t,truth,s8 FROM tk LEFT JOIN 'temperature/suppressed/s8/*.parquet'
 USING(sid,t) WHERE grade=3;
SELECT if(count(*)=578605 AND count(DISTINCT(sid,t))=count(*) AND
 countif(s8 IS NULL OR s8 NOT BETWEEN -65 AND 60)=0,'pass',error('S8')) FROM temp;
CREATE TABLE eligible AS SELECT 'temperature' panel,sid,t//24 AS d,
 min(truth) x,max(truth) y,min(s8) p,max(s8) q FROM temp GROUP BY 1,2,3 HAVING complete(t);
SELECT if(count(*)=21324 AND count(DISTINCT sid)=156,'pass',error('S8 dates')) FROM eligible;

CREATE TABLE wind AS SELECT sid,t,speed,bearing,s2,d2 FROM 'wind/key/*.parquet'
 LEFT JOIN 'wind/pred/*.parquet' USING(sid,t) WHERE qs=3 AND qd=3;
SELECT if(count(*)=309980 AND count(DISTINCT(sid,t))=count(*) AND
 countif(t<greatest(s_first,d_first) OR t>=least(s_stop,d_stop) OR
 speed+bearing+s2+d2 IS NULL OR speed NOT BETWEEN 0 AND 65 OR s2 NOT BETWEEN 0 AND 65
 OR bearing NOT BETWEEN 0 AND 360 OR d2 NOT BETWEEN 0 AND 360)=0,
 'pass',error('N2')) FROM wind JOIN sites USING(sid);
INSERT INTO eligible
WITH daily AS (SELECT sid,t//24 AS d,avg(speed) x,avg(s2) p,
 strength(speed,bearing)>=0.1 AND strength(s2,d2)>=0.1 AS paired,
 bearing_of(speed,bearing) y,bearing_of(s2,d2) q FROM wind GROUP BY 1,2 HAVING complete(t))
SELECT 'wind',sid,d,x,if(paired,y,NULL),p,if(paired,q,NULL) FROM daily;

-- Reconcile the physical keys with the independent v2 clock projection.
CREATE TABLE sk AS SELECT sid,t+1 AS t,watts,q FROM 'solar/key/*.parquet';
CREATE TABLE sm AS SELECT sid,t,watts,q FROM 'solar/shift/masked/*.parquet';
CREATE TABLE radiation AS SELECT sid::INT sid,t,watts,q FROM 'solar/start/source/*/*.parquet';
WITH restored AS (FROM sm UNION ALL FROM sk)
SELECT if(count(*)=3009676 AND count(DISTINCT(sid,t))=count(*) AND
 countif(r.watts IS DISTINCT FROM a.watts OR r.q IS DISTINCT FROM a.q)=0,
 'pass',error('solar start clock')) FROM restored r LEFT JOIN radiation a USING(sid,t);
WITH restored AS (FROM sm UNION ALL FROM sk),
 missing AS (SELECT * FROM radiation ANTI JOIN restored USING(sid,t))
SELECT if(count(*)=16 AND countif(t<>first_t)=0,'pass',error('solar left boundary'))
 FROM missing JOIN sites USING(sid);
CREATE TABLE solar AS SELECT sid,t,watts,l3 FROM sk LEFT JOIN 'solar/shift/pred/*.parquet'
 USING(sid,t) WHERE q=3;
SELECT if(count(*)=141821 AND count(DISTINCT(sid,t))=count(*) AND
 countif(t<r_first OR t>=r_stop OR l3 IS NULL OR l3 NOT BETWEEN 0 AND 1500)=0,
 'pass',error('L3')) FROM solar JOIN 'solar/start/stations.parquet' USING(sid);
INSERT INTO eligible SELECT 'solar',sid,t//24 AS d,sum(watts)*0.0036,NULL,sum(l3)*0.0036,NULL
 FROM solar GROUP BY 1,2,3 HAVING complete(t);

-- Only complete visible station fields. Neither controls nor gridded aliases are exported.
CREATE TABLE visible AS SELECT 'temperature' panel,* FROM td
 UNION ALL SELECT 'wind',station(filename),t//24,avg(speed),bearing_of(speed,bearing)
 FROM read_parquet('wind/masked/*.parquet',filename=true) WHERE speed IS NOT NULL AND bearing IS NOT NULL
 GROUP BY 2,3 HAVING complete(t) AND strength(speed,bearing)>=0.1
 UNION ALL SELECT 'solar',sid,t//24,sum(watts)*0.0036,NULL FROM sm GROUP BY 2,3 HAVING complete(t);
CREATE TABLE panel AS SELECT DISTINCT panel,sid FROM eligible;
CREATE TABLE calendar AS SELECT panel,id,utc_offset,lat,lon,elevation_m,sid,
 unnest(range(first_t//24,(stop_t+23)//24))::INT AS d FROM panel JOIN sites USING(sid);
CREATE TABLE inputs AS SELECT panel,id,date '1980-01-01'+d AS local_day,utc_offset,lat,lon,elevation_m,x,y
 FROM calendar LEFT JOIN visible USING(panel,sid,d);
SELECT if(count(*)=count(DISTINCT(panel,id,local_day)) AND count(*)=(SELECT count(*) FROM calendar)
 AND countif(local_day NOT BETWEEN '1996-01-01' AND '2021-12-31')=0,'pass',error('calendar')) FROM inputs;
CREATE TABLE cases AS SELECT panel,id,date '1980-01-01'+d AS local_day,x,y,p,q
 FROM eligible JOIN sites USING(sid);
SELECT if(count(*)=(SELECT count(*) FROM eligible) AND count(*)=count(DISTINCT(panel,id,local_day))
 AND countif(i.x IS NOT NULL OR i.y IS NOT NULL OR c.x IS NULL OR c.p IS NULL
 OR (c.y IS NULL)<>(c.q IS NULL))=0,'pass',error('daily keys')) FROM cases c JOIN inputs i USING(panel,id,local_day);
SELECT if(count(*)=35966 AND countif(panel='wind')=11410 AND countif(panel='wind' AND y IS NOT NULL)=9695
 AND countif(panel='solar')=3232 AND count(DISTINCT id) FILTER(panel='wind')=77
 AND count(DISTINCT id) FILTER(panel='solar')=24,'pass',error('daily inventory')) FROM cases;
COPY (SELECT * FROM inputs ORDER BY panel,id,local_day) TO 'visible.parquet';
COPY (SELECT panel,id,local_day,y IS NOT NULL AS second_field FROM cases ORDER BY ALL) TO 'keys.csv';
COPY (SELECT panel,id,local_day,x,y FROM cases ORDER BY ALL) TO 'truth.csv';
COPY (SELECT panel,id,local_day,p,q FROM cases ORDER BY ALL) TO 'native.csv';
COPY (SELECT panel,count(DISTINCT id) sites,count(*) AS days,count(y) AS secondary_days,
 min(local_day) AS first_date,max(local_day) AS last_date,
 countif(month(local_day)=2 AND day(local_day)=29) AS leap_days
 FROM cases GROUP BY 1 ORDER BY 1) TO 'coverage.csv';
COPY (SELECT panel,count(*) AS calendar_days,count(x) AS visible_days,
 min(n) AS min_visible_days FROM (SELECT *,count(x) OVER(PARTITION BY panel,id) n FROM inputs)
 GROUP BY 1 ORDER BY 1) TO 'support.csv';
