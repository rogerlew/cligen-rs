-- Relocation witnesses. Presence tests only, before quality screening.
WITH gh AS (
 SELECT date::TIMESTAMP AS stamp,temperature,temperature_quality_code AS qc
 FROM 'data/ghcn.hourly/2024/GHCNh_USW00003047_2024.parquet'
 WHERE station='USW00003047'
), sn AS (
 SELECT period, value, qc FROM
 'data/snotel.primary/parquet/HOURLY/1067_CA_SNTL_HOURLY_0_0_2022_2024.parquet'
 WHERE station='1067:CA:SNTL' AND element='TOBS::99' AND period>=473352 AND period<482136
), daily AS (
 SELECT month_start,line FROM 'data/ghcn.daily/monthly-09.parquet'
 WHERE station='USW00003047' AND element='PRCP' AND year(month_start)=2024
), axis AS (
 SELECT i, timestamp '2024-01-01' + i*interval 1 hour AS local_stamp FROM range(8784) r(i)
), gh_hours AS (
 SELECT date_trunc('hour',stamp) h,count(*) n,count(temperature) obs FROM gh GROUP BY 1
), clocks AS (
 SELECT utc_offset AS offset_h FROM 'data/snotel.catalog/roster.parquet' WHERE id='1067:CA:SNTL'
)
SELECT (SELECT count(*) FROM gh) AS ghcn_reports,
 (SELECT count(DISTINCT stamp) FROM gh) AS unique_stamps,
 (SELECT count(temperature) FROM gh) AS temperatures,
 (SELECT sha256(string_agg((temperature IS NOT NULL)::INT||':'||coalesce(qc,'-'),',' ORDER BY stamp)) FROM gh) AS ghcn_mask,
 (SELECT count(*) FROM daily) AS prcp_months,
 (SELECT sha256(string_agg(line,'' ORDER BY month_start)) FROM daily) AS prcp_flags,
 (SELECT count(*) FROM sn) AS awdb_slots,
 count(*) AS hours_in_year, countif(month(local_stamp)=2 AND day(local_stamp)=29)::INTEGER AS leap_hours,
 count(n) AS ghcn_hours,countif(obs>0)::INTEGER AS ghcn_temp_hours,
 count(value) AS awdb_temperatures,
 sha256(string_agg((value IS NOT NULL)::INT||':'||coalesce(qc,'-'),',' ORDER BY i)) AS awdb_mask,
 min(local_stamp-offset_h*interval 1 hour) AS awdb_first_utc,
 max(local_stamp-offset_h*interval 1 hour) AS awdb_last_utc
 FROM axis CROSS JOIN clocks LEFT JOIN gh_hours ON h=local_stamp LEFT JOIN sn ON period=i+473352;
