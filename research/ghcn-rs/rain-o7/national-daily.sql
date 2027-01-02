ATTACH 'daily.duckdb' AS d (READ_ONLY);
CREATE TABLE sites AS SELECT *,date '1980-01-01'+((lo+offset_hours)//24)::INT AS first_day,
 date '1980-01-01'+((hi+offset_hours)//24)::INT AS stop_day FROM 'sites.csv' ANTI JOIN (SELECT DISTINCT station FROM 'alignment.parquet' WHERE pass) USING(station);
CREATE TABLE monthly AS SELECT station,month_start,line,first_day,stop_day FROM d.monthly JOIN sites USING(station)
 WHERE element='PRCP' AND month_start<stop_day AND last_day(month_start)>=first_day;
CREATE TABLE daily AS WITH cells AS (
 SELECT station,month_start+i::INT AS dt,substring(line,22+8*i,8) AS val FROM monthly CROSS JOIN range(31) t(i)
 WHERE dt>=first_day AND dt<stop_day AND dt<=last_day(month_start))
 SELECT station,dt,trim(val[6]) AS mflag,val[8] AS source,val[:5]::INT AS tenths FROM cells WHERE val[:5]::INT>=0
 AND val[6] IN (' ','T') AND val[7]=' ' AND val[8] NOT IN (' ','S','2','M');
SELECT IF(count(DISTINCT station)=63 AND count(*)=112281 AND count(DISTINCT(station,dt))=count(*),'ok',error('national reports')) FROM daily;
COPY (FROM daily ORDER BY station,dt) TO 'daily.parquet' (FORMAT parquet);
COPY (SELECT DISTINCT station FROM daily ORDER BY 1) TO 'ids' (HEADER false);
