.bail on
SET threads=8;
SET memory_limit='10GB';
CREATE TEMP TABLE roster AS
 SELECT (row_number() OVER(ORDER BY id)-1)::INT sid,id,lat,lon,utc_offset,lo,least(hi,368184) AS stop
 FROM stations WHERE NOT reserved_site;
SELECT if(count(*)=534 AND min(lo)=140256 AND max(stop)=368184 AND sum(stop-lo)=73568136,
 'pass',error('training roster')) AS roster_check FROM roster;
SELECT if(count(*)=73568136 AND count(gauge_mm)=66399580 AND count(direct_mm)=51678
 AND count(temp_c)=69783574 AND min(t)=140256 AND max(t)=368183
 AND countif(t>=date_diff('hour',DATE '1980-01-01',DATE '2020-02-29')
 AND t<date_diff('hour',DATE '1980-01-01',DATE '2020-03-01'))=12720,
 'pass',error('hourly mask')) AS hourly_check FROM training_hourly;
SELECT if(count(*)=3065316 AND count(daily_mm)=2934708 AND min(t)=140256 AND max(t)=368160
 AND countif(t=date_diff('hour',DATE '1980-01-01',DATE '2020-02-29'))=530,
 'pass',error('daily mask')) AS daily_check FROM training_daily;
SELECT if(count(*)=117092 AND count(DISTINCT block)=117092 AND count(DISTINCT id)=534
 AND sum(days)=229047 AND min(mask_start)>=140256 AND max(mask_end)<368184,
 'pass',error('development targets')) AS block_check FROM development_blocks;
COPY (FROM roster ORDER BY sid) TO 'sites.parquet';
COPY (SELECT sid,block,kind,core_start,core_end,mask_start,mask_end,gauge_start,gauge_end
 FROM development_blocks JOIN roster USING(id) ORDER BY block) TO 'cases.parquet';
COPY (SELECT sid,t,daily_mm FROM training_daily JOIN roster USING(id) ORDER BY sid,t) TO 'days.parquet';
COPY (SELECT sid,t,gauge_mm FROM training_hourly JOIN roster USING(id) ORDER BY sid,t) TO 'hours.parquet';
