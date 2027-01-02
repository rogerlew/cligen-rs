.bail on
CREATE VIEW d AS SELECT *,make_date(y,m,dom) AS dt FROM 'days.parquet';
SELECT IF(count(*)=118*1458 AND count(distinct station)=118 AND count(distinct(station,dt))=count(*)
 AND min(dt)=date '2019-01-01' AND max(dt)=date '2022-12-28' AND countif(dt=date '2020-02-29')=118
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
