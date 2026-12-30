.bail on
SET threads=6;
SET memory_limit='4GB';
CREATE TEMP TABLE dates AS SELECT station,local_date,count(*) n,count(precip_mm) rain,count(temp_c) temp,
 bool_and(isfinite(precip_mm) AND precip_mm>=0 AND isfinite(temp_c)) ok,
 max(utc_start)-min(utc_start) span_hours,
 countif((fill_mask&8)<>0) fills,countif(precip_mm>0 AND (fill_mask&8)<>0) wet_fills,
 sum(precip_mm) p,max(precip_mm) peak,min(temp_c) FILTER(precip_mm>0) wet_t
 FROM hourly GROUP BY station,local_date;
CREATE TEMP VIEW inventory AS SELECT count(distinct station) sites,sum(n) hours_n,count(*) dates_n,
 countif(month(local_date)=2 AND day(local_date)=29) leaps,countif(n=24) whole_n FROM dates;
SELECT IF((sites,hours_n,dates_n,leaps,whole_n) IN
 ((1077,213529709,8898006,6178,8895961),(652,111898266,4662470,3268,4662393)),
 1,error('archive count mismatch')) FROM inventory;
SELECT IF(bool_and(n BETWEEN 1 AND 24 AND rain=n AND temp=n AND ok AND year(local_date) BETWEEN 1996 AND 2025
 AND (n<24 OR span_hours=interval '23 hours')),1,error('invalid day')) FROM dates;
CREATE TEMP VIEW support AS WITH warm AS (SELECT *,CASE WHEN p<1 THEN 'lt1' WHEN p<25 THEN '1to25'
 WHEN p<50 THEN '25to50' ELSE 'ge50' END band FROM dates WHERE n=24 AND wet_t>3),
 panels AS (SELECT station,band,fills,wet_fills,peak/p share FROM warm UNION ALL
 SELECT station,'all',fills,wet_fills,peak/p FROM warm),
 site AS (SELECT band,station,count(*) wet,countif(fills=0) direct,countif(wet_fills>0) timed,
 avg(share) AS hourly_share FROM panels GROUP BY ALL)
 SELECT band,count(*) AS sites,sum(wet) AS wet,sum(direct) AS direct_days,sum(timed) AS wet_filled,
 countif(direct>0) AS any_direct,countif(direct>=20) AS twenty_direct,median(wet) AS typical_wet,
 round(avg(hourly_share),5) AS mean_site_share FROM site GROUP BY band ORDER BY band;
COPY (FROM support) TO 'support.csv' (HEADER);
