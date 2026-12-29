.bail on
SET threads=10;
SET memory_limit='10GB';
COPY (FROM blocks ORDER BY block) TO 'mask-list' (HEADER false);
CREATE TEMP TABLE roster AS SELECT (row_number() OVER(ORDER BY id)-1)::INT sid,id,lat,lon,
 utc_offset,lo,hi AS stop,reserved_site,round((lat+90)*4)::INT||'_'||round((lon+180)*4)::INT AS cell
 FROM stations;
SELECT if(count(*)=652 AND countif(reserved_site)=118 AND count(DISTINCT cell)=479
 AND countif(utc_offset=-9)=30 AND min(lo)=140256 AND max(stop)=403248 AND sum(stop-lo)=111898267,
 'pass',error('station panel')) AS roster_check FROM roster;
SELECT if(count(*)=111898267 AND count(gauge_mm)=101356208 AND count(direct_mm)=71158
 AND count(temp_c)=106331356 AND min(t)=140256 AND max(t)=403247
 AND countif(t>=date_diff('hour',DATE '1980-01-01',DATE '2024-02-29')
 AND t<date_diff('hour',DATE '1980-01-01',DATE '2024-03-01'))=14880,
 'pass',error('hourly mask')) AS hourly_check FROM hourly;
SELECT if(count(*)=4662394 AND count(daily_mm)=4466958 AND min(t)=140256 AND max(t)=403224
 AND countif(t=date_diff('hour',DATE '1980-01-01',DATE '2024-02-29'))=620,
 'pass',error('daily mask')) AS daily_check FROM daily;
CREATE TEMP TABLE reserved AS FROM targets JOIN roster USING(id) WHERE fold<>'development';
SELECT if(count(*)=56075 AND count(DISTINCT block)=56075 AND countif(fold='station')=21494
 AND countif(fold='time')=28239 AND countif(fold='both')=6342 AND sum(days)=109119
 AND countif(kind='outage')=4044 AND sum(days) FILTER(kind='outage')=53220
 AND countif(reserved_site<>(fold<>'time') OR (fold='station' AND year(local_start)>2018)
 OR (fold<>'station' AND year(local_start)<2022) OR mask_start<greatest(140280,lo)
 OR mask_end>403224 OR mask_end>=stop)=0,'pass',error('reserved targets')) AS block_check FROM reserved;
COPY (FROM roster ORDER BY sid) TO 'sites.parquet';
COPY (SELECT sid,cell FROM roster ORDER BY sid) TO 'features.parquet';
COPY (SELECT sid,block,kind,core_start,core_end,mask_start,mask_end,gauge_start,gauge_end
 FROM reserved ORDER BY block) TO 'cases.parquet';
COPY (SELECT sid,t,daily_mm FROM daily JOIN roster USING(id) ORDER BY sid,t) TO 'days.parquet';
COPY (SELECT sid,t,gauge_mm FROM hourly JOIN roster USING(id) ORDER BY sid,t) TO 'hours.parquet';
SELECT if(count(*)=508 AND countif(a.mm<>b.mm OR a.z<>b.z)=0,'pass',error('PRISM seam')) AS overlap
 FROM 'precip.parquet' a JOIN 'prism/time/precip.parquet' b USING(id,d,lat,lon);
CREATE TEMP TABLE prism_days AS
 WITH grid AS (FROM 'precip.parquet' UNION ALL
 FROM 'prism/time/precip.parquet' WHERE d>DATE '2022-01-01' UNION ALL FROM 'prism/station/precip.parquet')
 SELECT sid,date_diff('day',DATE '1996-01-01',d)::INT AS day_index,mm FROM grid
 JOIN roster USING(id,lat,lon) WHERE utc_offset=-8;
WITH sites AS (SELECT sid,count(*) AS n,count(DISTINCT day_index) AS dates,
 min(day_index) AS lo,max(day_index) AS hi,countif(mm IS NULL OR mm<0 OR NOT isfinite(mm)) AS bad
 FROM prism_days GROUP BY sid)
SELECT if(count(*)=622 AND countif(n<>10958 OR dates<>10958 OR lo<>0 OR hi<>10957 OR bad<>0)=0,
 'pass',error('PRISM roster or days')) AS prism_check FROM sites;
COPY (FROM prism_days ORDER BY sid,day_index) TO 'prism-days.parquet';
