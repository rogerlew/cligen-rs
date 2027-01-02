.bail on
SET threads=4;
CREATE TEMP VIEW packed AS SELECT * FROM read_parquet([
 'qp1/confirm/bounded-linear/GHCN-USW00093729.parquet',
 'qp1/confirm/bounded-linear/SNOTEL-911-WA-SNTL.parquet',
 'qp1/dev/bounded-linear/GHCN-USW00000209.parquet',
 'qp1/dev/bounded-linear/SNOTEL-2170-NV-SNTL.parquet',
 'golden/*.parquet'],filename=true);
COPY (SELECT station,date,valid_hours,wet_hours,lit_hours,direction_hours,
 [tmin_c,tmax_c,dewmin_c,dewmax_c,wind_max_ms] AS refs,precip_total_mm,solar_mj_m2,
 [hex(temp_q8),hex(rh_q8),hex(dew_q8),hex(precip_q8),hex(speed_q8),hex(solar_q8),hex(direction_q8)] AS codes,
 [hex(raw_mask),hex(fill_mask),hex(outside_mask),hex(review_mask),hex(grades_lo),hex(grades_hi),
 hex(rain_ingest),hex(rain_control),hex(rain_method)] AS flags,hex(exact_hours) AS exact_hex,filename
 FROM packed ORDER BY station,date) TO 'rows.jsonl' (FORMAT JSON);
CREATE TABLE results AS SELECT network,network||'-'||replace(station,':','-') AS site,dates,hours FROM 'population.csv';
CREATE VIEW expected AS SELECT network,site,days AS dates,hours
 FROM read_csv_auto(['qp1/dev/files.csv','qp1/confirm/files.csv']) f
 JOIN read_json_auto('qp1/catalog.json') c ON c.key=f.site WHERE arm='bounded-linear';
SELECT if(count(*)=0,'pass',error('station comparison')) AS counts FROM (
 (FROM results EXCEPT ALL FROM expected) UNION ALL (FROM expected EXCEPT ALL FROM results));
COPY (SELECT network,count(*) AS stations,sum(dates) AS dates,sum(hours) AS hours
 FROM results GROUP BY 1 ORDER BY 1) TO 'population-summary.csv' (HEADER);
