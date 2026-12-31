.bail on
SET threads=1;
CREATE TEMP TABLE files AS FROM 'run/files.csv';
CREATE TEMP TABLE err AS FROM 'run/distortion.csv';
CREATE TEMP TABLE panel AS FROM 'run/timing.csv';
CREATE TEMP TABLE native AS FROM 'counts.csv';
SELECT if(count(*)=6916 AND count(DISTINCT (site,layout))=6916 AND
 countif(layout NOT IN ('list','fixed','binary','exact') OR bytes<=0)=0
 AND count(DISTINCT (site,network,years,days,hours))=1729,
 'pass',error('incomplete partitions')) partitions FROM files;
SELECT if(count(*)=12103 AND count(DISTINCT (site,variable))=12103
 AND countif(closure>=1e-9)=0,'pass',error('incomplete round trip')) channels FROM err;
CREATE TEMP TABLE audit AS
 SELECT network,sum(raw) filter(variable='temp_c') raw_t,sum(raw) filter(variable='rh_pct') raw_rh,
 sum(raw) filter(variable='dew_c') raw_dew,sum(raw) filter(variable='precip_mm') raw_rain,
 sum(raw) filter(variable='solar_j_m2') raw_solar,sum(raw) filter(variable='wind_ms') raw_speed,
 sum(raw) filter(variable='wind_deg') raw_direction,sum(review) filter(variable='temp_c') reviewed,
 sum(n) filter(variable='wind_deg') bearings,sum(n) filter(variable='temp_c') hours_total
 FROM err GROUP BY network;
SELECT if(count(*)=2,'pass',error('source missingness')) raw_reports FROM audit JOIN native USING
 (network,raw_t,raw_rh,raw_dew,raw_rain,raw_solar,raw_speed,raw_direction,reviewed,hours_total)
 WHERE bearings=hours_total-no_direction AND missing=0 AND bad_clock=0;
SELECT if(count(*)=8,'pass',error('calendar totals')) AS coverage FROM
 (SELECT network,layout,sum(hours) h,sum(days) d,sum(years) y FROM files GROUP BY 1,2)
 WHERE (network,h,d,y) IN (('GHCN',213529709,8898006,24961),('SNOTEL',111898266,4662470,12876));
CREATE TEMP VIEW expanded AS SELECT * FROM files UNION ALL SELECT * REPLACE('All' AS network) FROM files;
COPY (WITH s AS (SELECT network,layout,count(*) stations,sum(days) station_days,sum(hours) station_hours,
 sum(bytes) file_bytes,sum(temp+rh+dew+rain+speed+solar+direction) payload_bytes,
 sum(temp) t_bytes,sum(rh) rh_bytes,sum(dew) dew_bytes,sum(rain) rain_bytes,sum(speed) speed_bytes,
 sum(solar) solar_bytes,sum(direction) bearing_bytes FROM expanded GROUP BY 1,2)
 SELECT *,file_bytes-payload_bytes AS other_bytes,round(file_bytes/station_days,3) bytes_per_day,
 round(max(file_bytes) FILTER(layout='exact') OVER (PARTITION BY network)/file_bytes,5) exact_ratio
 FROM s ORDER BY network,layout) TO 'sizes.csv' (HEADER);
COPY (SELECT network,layout,count(*) station_wins FROM
 (SELECT network,layout,site FROM files QUALIFY row_number() OVER (PARTITION BY site ORDER BY bytes,layout)=1)
 GROUP BY 1,2 ORDER BY 1,2) TO 'wins.csv' (HEADER);
COPY (SELECT network,variable,sum(n) valid_hours,sum(raw) raw_hours,
 sum(abs_sum)/sum(n) mae,max(max_abs) max_abs,max(closure) max_total_error
 FROM (SELECT * FROM err UNION ALL SELECT * REPLACE('All' AS network) FROM err)
 GROUP BY 1,2 ORDER BY 1,2) TO 'errors.csv' (HEADER);
COPY (SELECT network,hours_total,wet_hours,lit_hours,sum(wet_freeze_crossings) wet_zero_changes,
 sum(new_dew_violation) new_dew_above_air,sum(rain_gt_01) rain_gt_01_mm,sum(rain_gt_1) rain_gt_1_mm,sum(rain_days_gt_1) rain_days_gt_1_mm,
 max(dew_max_excess) max_new_excess_c,sum(dew_gt_01) new_excess_gt_01_c,sum(freeze_from_zero) from_zero_c
 FROM err JOIN native USING(network) WHERE variable='temp_c' GROUP BY 1,2,3,4 ORDER BY network) TO 'effects.csv' (HEADER);
SELECT if(count(*)=32 AND count(distinct (network,layout,pass))=32
 AND count(distinct (network,days))=2 AND min(pass)=0 AND max(pass)=3 AND min(us)>0,
 'pass',error('timing panel')) AS timing FROM panel;
COPY (SELECT network,layout,days,bytes,round(median(us)/1000,3) median_ms,
 round(min(us)/1000,3) min_ms,round(max(us)/1000,3) max_ms,round(days*24./median(us),3) million_slots_per_s
 FROM panel WHERE pass>0 GROUP BY 1,2,3,4 ORDER BY 1,2) TO 'read.csv' (HEADER);
COPY (SELECT network,layout,round(sum(encode_us)/1e6,3) sum_worker_seconds,round(median(encode_us/days),3) median_us_per_day
 FROM expanded GROUP BY 1,2 ORDER BY 1,2) TO 'write.csv' (HEADER);
