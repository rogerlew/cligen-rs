-- This file runs only after the forecast lock. Restrict files, channels,
-- hours and keys. No precipitation answers.
CREATE TEMP TABLE actual AS SELECT string_split(filename,'/')[-2] AS station,
 (t-166568)::INTEGER AS idx,element,actual
FROM read_parquet([@FILES@],filename=true)
WHERE t>=166568 AND t<192872 AND element IN ('temperature','relative_humidity','dew_point_temperature')
AND (station,element) IN (SELECT station,element FROM expected);
