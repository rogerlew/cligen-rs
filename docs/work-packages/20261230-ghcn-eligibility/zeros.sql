-- Read only affected IDs identified by the first pass. Preserve the Rust
-- screen's ending-hour timestamp, QC and non-airport requirements.
CREATE TEMP TABLE z AS SELECT station, year, reports FROM 'zeros.csv'
SEMI JOIN (FROM 'first.csv' WHERE yr=1996 AND split AND temp_segments>0) USING(station)
WHERE year>=1996;
SET VARIABLE files=(SELECT list('@HOURLY@/parquet/'||year||'/GHCNh_'||station||'_'||year||'.parquet' ORDER BY station,year) FROM z);
CREATE TEMP TABLE candidates AS
SELECT station, CAST("DATE" AS TIMESTAMP) AS stamp, precipitation AS amount,
       coalesce(precipitation_Quality_Code,'')='' AND minute(stamp)=0
       AND coalesce(precipitation_Report_Type,'') NOT IN ('FM15','FM16','SA','SAO') AS usable
FROM read_parquet(getvariable('files'))
WHERE precipitation IS NOT NULL AND precipitation_source_code='382' AND precipitation_measurement_code='Z';
SELECT IF(count(*)=(SELECT sum(reports) FROM z) AND countif(amount<>0)=0,
          'ok',error('assumed zero recount failed')) FROM candidates;
COPY (SELECT DISTINCT station,date_diff('hour',TIMESTAMP '1980-01-01',stamp)-1 AS slot
      FROM candidates WHERE usable AND stamp>=TIMESTAMP '1996-01-01 01:00' ORDER BY 1,2)
TO 'zslots.csv' (HEADER);
