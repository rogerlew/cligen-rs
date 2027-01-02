-- This file runs only after the forecast lock. Restrict files, channels,
-- hours and keys. No station temperatures or precipitation answers.
CREATE TEMP TABLE actual AS SELECT string_split(filename,'/')[-2] AS station,
 (t-306824)::INTEGER AS idx,element,actual
FROM read_parquet([@FILES@],filename=true)
WHERE t>=306824 AND t<333128 AND element IN ('relative_humidity','dew_point_temperature')
AND (station,element) IN (SELECT station,element FROM expected);
