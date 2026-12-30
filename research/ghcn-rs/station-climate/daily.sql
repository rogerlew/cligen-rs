SET threads=6;
SET memory_limit='5GB';
ATTACH 'daily.duckdb' AS d (READ_ONLY);
CREATE TEMP TABLE sites AS FROM 'sites.csv';
CREATE TEMP TABLE monthly AS SELECT station,month_start,line,first_day,last_day FROM d.monthly JOIN sites USING(station)
 WHERE element='PRCP' AND month_start<=last_day AND last_day(month_start)>=first_day;
COPY (WITH cells AS (
 SELECT station,month_start+i::INT AS dt,substring(line,22+8*i,8) AS cell FROM monthly CROSS JOIN range(31) t(i)
 WHERE dt>=first_day AND dt<=last_day AND dt<=last_day(month_start))
 SELECT station,dt,trim(cell[6]) AS mflag,cell[8] AS source,cell[:5]::INT AS tenths FROM cells WHERE cell[:5]::INT>=0
 AND cell[6] IN (' ','T') AND cell[7]=' ' AND cell[8] NOT IN (' ','S','2','M') ORDER BY station,dt)
 TO 'daily.parquet' (FORMAT parquet,compression zstd);
SELECT count(*),count(DISTINCT station),count(DISTINCT(station,dt)),max(tenths) FROM 'daily.parquet';
SET VARIABLE ids=(SELECT list(DISTINCT donor) FROM 'edges.csv');
COPY (SELECT split_part(filename,'/',3) AS station,a::BIGINT AS start_hr,vals FROM read_parquet(
 list_transform(getvariable('ids'),lambda id:'weather/screen/'||id||'/panels.parquet'),filename=true)
 WHERE element='precipitation' ORDER BY station) TO 'donors.parquet' (FORMAT parquet);
