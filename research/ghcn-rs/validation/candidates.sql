-- Run at the national archive root. Only public metadata and masked arrays.
SET threads=10;
SET VARIABLE start_hour=date_diff('hour',TIMESTAMP '1980-01-01',TIMESTAMP '2022-01-02 08:00');
CREATE TEMP TABLE data AS
SELECT string_split(filename,'/')[-2] AS station, string_split(filename,'/')[-3] AS role,
 a, a+len(vals) AS stop, list_count(list_slice(vals,getvariable('start_hour')-a+1,getvariable('start_hour')-a+26304)) AS visible
FROM read_parquet('mask-1397b0e217b4e086/*/US*/inputs.parquet',filename=true)
WHERE element='temperature';
CREATE TEMP TABLE b AS SELECT station,sum(least(a+w,getvariable('start_hour')+26304)-greatest(a,getvariable('start_hour'))) AS masked
FROM read_csv('mask-1397b0e217b4e086/test/US*/blocks.csv',header=false,columns={'station':'VARCHAR','a':'INTEGER','w':'INTEGER','role':'VARCHAR'})
WHERE a<getvariable('start_hour')+26304 AND a+w>getvariable('start_hour') GROUP BY station;
COPY (SELECT data.*,coalesce(masked,0) masked FROM data LEFT JOIN b USING(station) ORDER BY station)
TO '@OUT@/coverage.csv' (header);
SELECT getvariable('start_hour'),count(*) FROM data;
