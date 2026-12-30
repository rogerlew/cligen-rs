-- Supply the Rust screen with daily presence only. The archive has already
-- excluded negative rainfall, failed QC and presumed-zero/incomplete reports.
SET memory_limit='4GB';
ATTACH 'hourly/national/panels.duckdb' AS hourly (READ_ONLY);
SELECT IF(count(*)=66284 AND sum(valid_days)=193852621 AND sum(span_days)=268703571,
          'ok',error('daily PRCP totals changed'))
FROM series WHERE element='PRCP';
COPY (
 SELECT station, first_day - DATE '1980-01-01' AS first_index, valid_days,
        array_to_string(list_transform(vals,lambda x: IF(x>=0,'1','0')),'') AS mask
 FROM series SEMI JOIN hourly.quality USING(station)
 WHERE element='PRCP' ORDER BY station
) TO '@MASK@' (HEADER);
