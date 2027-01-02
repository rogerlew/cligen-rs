.bail on
CREATE VIEW d AS SELECT *,make_date(y,m,dom) AS dt FROM 'days.parquet';
SELECT IF(count(*)=143*7304 AND count(distinct station)=143 AND count(distinct(station,dt))=count(*)
 AND min(dt)=date '2006-01-01' AND max(dt)=date '2025-12-30' AND countif(m=2 AND dom=29)=715
 AND bool_and((slots=288 AND phase between 0 and 3 AND depth between peak and 48*peak
 AND energy>=0 AND ((depth=0)=(phase=0))) OR (slots<288 AND phase=-1 AND depth IS NULL
 AND peak IS NULL AND energy IS NULL)) AND count(depth)=countif(slots=288)
 AND count(peak)=count(depth) AND count(energy)=count(depth),1,error('invalid fixture')) FROM d;
COPY (WITH mon AS (SELECT station,y,m,count(depth)=day(last_day(min(dt))) AS ok FROM d GROUP BY ALL),
yrs AS (SELECT station,y,countif(ok) AS n FROM mon GROUP BY ALL)
 SELECT y,count(*) AS days,sum(slots) AS valid_slots,count(depth) AS complete_days,
 countif(phase=-1) AS gaps,countif(phase=0) AS dry,countif(phase=1) AS warm,
 countif(phase=2) AS no_temp,countif(phase=3) AS cold_risk,
 (SELECT sum(n) FROM yrs WHERE yrs.y=d.y) AS complete_months,
 (SELECT countif(n=12) FROM yrs WHERE yrs.y=d.y) AS complete_years
 FROM d GROUP BY y ORDER BY y) TO 'inventory.csv' (HEADER);
SELECT IF(count(*)=172044 AND countif((d.slots,d.phase,d.depth,d.peak,d.energy)=(a.slots,a.phase,a.depth,a.peak,a.energy))=172044,
 1,error('development fixture drift')) FROM d JOIN 'old.parquet' a USING(station,y,m,dom);
CREATE VIEW tr AS SELECT omitted AS fold,y,station,m,dom,depth,peak,p50 FROM 'development.parquet'
 JOIN d USING(station,y,m,dom) WHERE omitted=0 AND model='Blend' AND phase=1 AND input_depth=depth AND depth>=1250;
SELECT IF(count(*)=7560 AND count(distinct(y,station,m,dom))=7560 AND
 countif(y BETWEEN 2019 AND 2022 AND p50>1./48 AND p50<1)=7560,1,error('dispersion training drift')) FROM tr;
COPY (SELECT * FROM tr ORDER BY y,station,m,dom) TO 'calibration.parquet' (FORMAT PARQUET);
COPY (SELECT * EXCLUDE(dt) FROM d WHERE dt<=date '2022-12-28' ORDER BY station,dt) TO 'train.parquet' (FORMAT PARQUET);
COPY (SELECT station,y,m,dom,depth FROM d WHERE dt>=date '2023-01-03' AND phase=1 ORDER BY station,m,y,dom)
 TO 'targets.parquet' (FORMAT PARQUET);
