.bail on
SET threads=1;
CREATE VIEW d AS SELECT *,make_date(y,m,dom) AS dt FROM 'days.parquet';
SELECT IF(count(*)=559910 AND count(distinct station)=118 AND count(distinct(station,dt))=count(*)
 AND min(dt)=date '2006-01-01' AND max(dt)=date '2018-12-28' AND countif(m=2 AND dom=29)=354
 AND count(depth)=468294 AND countif(phase=1)=96853 AND sum(slots)=135478693
 AND countif((slots=288 AND phase BETWEEN 0 AND 3 AND depth BETWEEN peak AND 48*peak
 AND energy>=0 AND ((depth=0)=(phase=0))) OR (slots<288 AND phase=-1 AND depth IS NULL
 AND peak IS NULL AND energy IS NULL))=count(*),1,error('invalid fixture')) FROM d;
SELECT IF(count(*)=559910 AND countif((d.slots,d.phase,d.depth,d.peak,d.energy)=(a.slots,a.phase,a.depth,a.peak,a.energy))=count(*),
 1,error('training fixture drift')) FROM d JOIN 'earlier.parquet' a USING(station,y,m,dom);
SELECT IF(count(*)=172044 AND count(depth)=164082 AND countif(phase=1)=34296 AND countif(m=2 AND dom=29)=118
 AND min(y)=2019 AND max(y)=2022,1,error('development counts')) FROM 'development.parquet';
COPY (WITH mon AS (SELECT station,y,m,count(depth)=day(last_day(min(dt))) AS ok FROM d GROUP BY ALL),
yrs AS (SELECT station,y,countif(ok) AS n FROM mon GROUP BY ALL)
 SELECT y,count(*) AS days,sum(slots) AS valid_slots,count(depth) AS complete_days,
 countif(phase=-1) AS gaps,countif(phase=0) AS dry,countif(phase=1) AS warm,
 countif(phase=2) AS no_temp,countif(phase=3) AS cold_risk,
 (SELECT sum(n) FROM yrs WHERE yrs.y=d.y) AS complete_months,
 (SELECT countif(n=12) FROM yrs WHERE yrs.y=d.y) AS complete_years
 FROM d GROUP BY y ORDER BY y) TO 'inventory.csv' (HEADER);
COPY (SELECT station,grp,y,m,dom,depth,peak,(dt-date '2006-01-01')::INT AS ordinal
 FROM d JOIN 'sites.csv' USING(station) WHERE phase=1 ORDER BY station,dt) TO 'donors.parquet' (FORMAT PARQUET);
COPY (SELECT station,y,m,dom,depth FROM 'development.parquet' WHERE phase=1
 AND NOT(m=1 AND dom<3 OR m=12 AND dom>=30) ORDER BY station,m,y,dom) TO 'queries.parquet' (FORMAT PARQUET);
SELECT IF(count(*)=34056 AND count(distinct (station,y,m,dom))=34056,1,error('targets')) FROM 'queries.parquet';
