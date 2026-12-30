SET threads=1;
COPY (FROM evidence ORDER BY network,station,month,parameter) TO 'out/evidence.parquet' (COMPRESSION zstd);
COPY (FROM channels ORDER BY network,station,month,bit_value) TO 'out/channels.parquet' (COMPRESSION zstd);
COPY (SELECT * REPLACE(observed_hours::BIGINT AS observed_hours) FROM q0_wind_sectors ORDER BY network,station,month,sector_id)
 TO 'out/wind_sectors.parquet' (COMPRESSION zstd);
COPY (SELECT network,parameter,count(*) AS cells,count(baseline) AS observed_baselines,
 countif(NOT local_readings_in_span) AS no_local_readings,sum(sample_n) AS samples,
 sum(eligible_hours) AS hours,sum(unmarked_hours) AS unmarked,sum(filled_hours) AS filled,
 sum(outside_hours) AS outside_record,sum(reviewed_hours) AS flagged
 FROM evidence GROUP BY 1,2 ORDER BY 1,2) TO 'summary.txt' (FORMAT CSV,DELIMITER '|',HEADER);
