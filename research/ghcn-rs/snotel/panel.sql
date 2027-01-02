.bail on
SET threads=8;
SET memory_limit='14GB';
CREATE TEMP TABLE sites AS SELECT * FROM read_csv('era/sites',header=false,delim=' ',
 columns={id:'VARCHAR',lat:'DOUBLE',lon:'DOUBLE',z:'DOUBLE',offset_hr:'INTEGER',r:'INTEGER',c:'INTEGER'})
 JOIN read_csv('pilot/ids',header=false,columns={id:'VARCHAR'}) ids USING(id);
SET VARIABLE files=(SELECT list('parquet/HOURLY/'||replace(id,':','_')||'_HOURLY_1_0_2019_2021.parquet' ORDER BY id) FROM sites);
-- Only the end stamp for the last in-window interval comes from 2022.
CREATE TEMP VIEW boundary AS
 SELECT stationTriplet AS station,455832 AS period,x.stationElement.elementCode||'::1' AS element,
 v.value AS value,v.qcFlag AS qc
 FROM (SELECT stationTriplet,x,unnest(x.values) AS v FROM
 (SELECT stationTriplet,unnest(data) AS x FROM read_json_auto('tail/*.json',union_by_name=true)))
 WHERE v.date::TIMESTAMP=TIMESTAMP '2022-01-01' AND x.stationElement.ordinal=1
 AND x.stationElement.durationName='HOURLY' AND x.stationElement.elementCode IN ('PRCP','PREC','WSPDV','WDIRV','RHUMV');
-- Preserve all copies in the archive. Only unambiguous valid labels can be anchors.
CREATE TEMP TABLE anchors AS
 SELECT station AS id,period-429528 AS t,element,if(min(value)=max(value),min(value),NULL) AS v
 FROM (SELECT station,period,element,value,qc FROM read_parquet(getvariable('files'))
 UNION ALL FROM boundary) WHERE qc IN ('V','C','E') AND isfinite(value)
 AND element IN ('PREC::1','PRCP::1','TOBS::1','RHUM::1','RHUMV::1','WSPDV::1','WDIRV::1')
 GROUP BY station,period,element;
CREATE TEMP TABLE raw AS
 SELECT id,t,max(v) FILTER(element='PREC::1' AND v BETWEEN 0 AND 400) AS accum,
 max(v) FILTER(element='PRCP::1' AND v BETWEEN 0 AND 6) AS direct,
 max(v) FILTER(element='TOBS::1' AND v BETWEEN -85 AND 140) AS temp,
 max(v) FILTER(element='RHUM::1' AND v BETWEEN 0 AND 100) AS rh,
 max(v) FILTER(element='RHUMV::1' AND v BETWEEN 0 AND 100) AS avg_rh,
 max(v) FILTER(element='WSPDV::1' AND v BETWEEN 0 AND 145) AS speed,
 max(v) FILTER(element='WDIRV::1' AND v BETWEEN 0 AND 360) AS bearing
 FROM anchors GROUP BY id,t;
CREATE TEMP TABLE panel AS
 WITH inputs AS (
 SELECT id,t,offset_hr,lat,lon,z,r,c,temp,rh,accum,
 lead(accum) OVER w AS next_gauge,lead(direct) OVER w AS hourly,
 lead(avg_rh) OVER w AS mean_rh,lead(speed) OVER w AS mph,lead(bearing) OVER w AS degrees,
 TIMESTAMP '2019-01-01'+(t+1)*INTERVAL 1 HOUR AS ending
 FROM sites CROSS JOIN range(26305) a(t) LEFT JOIN raw USING(id,t)
 WINDOW w AS (PARTITION BY id ORDER BY t))
 SELECT id,t::INT AS local_index,(t-offset_hr)::INT AS utc_index,lat,lon,z,r,c,
 CASE WHEN hourly IS NOT NULL THEN hourly*25.4
 WHEN NOT(month(ending)=10 AND day(ending)=1 AND hour(ending)=0)
 AND next_gauge-accum BETWEEN 0 AND 6 THEN round((next_gauge-accum)*25.4,6) END AS precip,
 (temp-32.)*5./9. AS temp,coalesce(rh,mean_rh) AS humidity,
 mph*0.44704 AS speed,if(mph>0,degrees,NULL) AS direction,
 hourly IS NOT NULL AS direct_precip,rh IS NULL AND mean_rh IS NOT NULL AS average_rh,
 next_gauge-accum AS gauge_delta_in FROM inputs WHERE t<26304 ORDER BY id,t;
SELECT if(count(*)=4*(SELECT count(*) FROM sites)
 AND countif(TIMESTAMP '1970-01-01'+(429528+local_index)*INTERVAL 1 HOUR<>stamp)=0,
 'pass',error('leap or boundary')) AS edges FROM panel
 JOIN (VALUES (0,TIMESTAMP '2019-01-01'),(10176,TIMESTAMP '2020-02-29'),
 (10199,TIMESTAMP '2020-02-29 23:00'),(26303,TIMESTAMP '2021-12-31 23:00')) b(local_index,stamp)
 USING(local_index);
SELECT if(count(*)=26304*(SELECT count(*) FROM sites) AND count(DISTINCT(id,local_index))=count(*),
 'pass',error('panel alignment')) AS panel FROM panel;
-- With periodRef=END, daily PREC labeled D matches the hourly gauge
-- at midnight D+1. PRCP belongs to the 24 hours starting on D.
CREATE TEMP VIEW midnight AS
 SELECT station AS id,period-429528 AS t,max(value) AS g
 FROM 'controls/parquet/DAILY/*.parquet' WHERE element='PREC::1' AND qc IN ('C','V','E') GROUP BY ALL;
SELECT if(count(*)>60000 AND countif(g=accum)>0.97*count(*),'pass',error('daily clock shift')) AS clock_check
 FROM midnight m JOIN raw r ON m.id=r.id AND r.t=m.t+24 WHERE g IS NOT NULL AND accum IS NOT NULL;
CREATE TEMP VIEW controls AS
 SELECT station AS id,period-429528 AS t,
 if(min(value)=max(value),min(value)*25.4,NULL) AS total_mm
 FROM 'controls/parquet/DAILY/*.parquet' WHERE element='PRCP::1' AND qc IN ('C','V','E')
 AND value BETWEEN 0 AND 10 GROUP BY station,period;
COPY (SELECT panel.*,total_mm FROM panel LEFT JOIN controls c
 ON panel.id=c.id AND panel.local_index//24*24=c.t ORDER BY panel.id,panel.local_index) TO 'pilot/input.parquet' (FORMAT parquet,compression zstd);
COPY (SELECT id,count(precip) AS precip,countif(direct_precip) AS direct_precip,
 countif(gauge_delta_in<0) AS drops,countif(gauge_delta_in>6) AS large_rises,
 count(temp) AS temp,count(humidity) AS humidity,countif(average_rh) AS avg_rh,count(speed) AS speed,count(direction) AS direction
 FROM panel GROUP BY id ORDER BY id) TO 'pilot/counts.csv' (HEADER);
