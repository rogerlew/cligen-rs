-- Rebuild both UTC lookups independently from hourly depths.
.bail on
SET threads=1;
CREATE TABLE grid AS SELECT * FROM 'era5.parquet';
SELECT IF(count(*)=118 AND bool_and(n=5836 AND lo=0 AND hi=35010 AND valid=5836),
 'pass',error('incomplete grid')) AS grid_check FROM (
 SELECT station,count(*) n,min(hour) lo,max(hour) hi,count(DISTINCT hour) FILTER(hour%6=0) valid
 FROM grid GROUP BY station);
CREATE TABLE storms AS
 SELECT parse_filename(filename,true) station,
   (CAST(substr(station,3) AS BIGINT)<<32)+start_hour AS key,
   start_hour+6 AS h,start_hour+list_position(depth,list_max(depth))-1 AS p
 FROM read_parquet('hourly/*.parquet',filename=true);
CREATE TABLE linked AS
 SELECT s.*,f.* EXCLUDE(key),g.sp AS sp,g.q850 AS q,e.sp AS earlier_sp,e.q850 AS earlier_q
 FROM storms s JOIN 'features.parquet' f USING(key)
 LEFT JOIN grid g ON g.station=s.station AND g.hour=f.peak_hour
 LEFT JOIN grid e ON e.station=s.station AND e.hour=f.early_hour;
SELECT IF(count(*)=31818 AND count(DISTINCT key)=31818
 AND countif(peak_hour=p-p%6 AND h-early_hour BETWEEN 4 AND 15
   AND (early_hour+12)%12=6 AND sp IS NOT NULL AND (earlier_sp IS NULL)=(early_hour<0)
   AND peak_water IS NOT NULL AND (early_water IS NULL)=(early_hour<0)
   AND (peak_tt IS NOT NULL)=(sp>85000 AND q>0)
   AND (early_tt IS NOT NULL)=coalesce(earlier_sp>85000 AND earlier_q>0,false)
   AND (peak_omega700 IS NOT NULL)=(sp>70000)
   AND (early_omega700 IS NOT NULL)=coalesce(earlier_sp>70000,false)
   AND (peak_shear IS NOT NULL)=(sp>70000)
   AND (early_shear IS NOT NULL)=coalesce(earlier_sp>70000,false))=31818,
 'pass',error('event clock or surface mask')) AS support FROM linked;
COPY (SELECT station,count(*) AS events,count(peak_tt) AS joint,count(peak_omega700) AS flow,
  count(early_water) AS earlier,count(early_tt) AS earlier_joint,min(h-early_hour) AS min_lag,
  max(h-early_hour) AS max_lag
 FROM linked GROUP BY station ORDER BY station) TO 'inventory.csv' (HEADER);
