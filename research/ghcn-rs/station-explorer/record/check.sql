-- Compare all six variable partitions to the independent source calendars.
SET threads=6;
SET memory_limit='5GB';
CREATE TEMP TABLE actual AS
WITH site AS (
 SELECT network,station,unnest(years) AS yr
 FROM read_json('out/*/manifest.json',columns={
 'network':'VARCHAR','station':'VARCHAR',
 'years':'STRUCT("year" INTEGER, months INTEGER[][][])[]'})),
 months AS (SELECT network,station,yr.year AS y,generate_subscripts(yr.months,1) AS m,
 unnest(yr.months) AS c FROM site)
SELECT * FROM months WHERE list_sum(c[1][1:4])>0;
CREATE TEMP VIEW compared AS SELECT * FROM actual FULL JOIN 'q0/support.parquet' USING(network,station,y,m);
SELECT if(count(*)=446127 AND countif(c IS NULL OR span_hours IS NULL
 OR len(c)<>6 OR list_min(list_transform(c,lambda z: list_sum(z[1:4])))<>span_hours
 OR list_max(list_transform(c,lambda z: list_sum(z[1:4])))<>span_hours
 OR list_transform(c,lambda z: z[3])<>[t_fills,rh_fills,dew_fills,rain_fills,wind_fills,solar_fills]
 OR list_transform(c,lambda z: z[4])<>[0,rh_outside,dew_outside,0,wind_outside,solar_outside]
 OR list_max(list_transform(c,lambda z: z[5]))>reviewed
 OR list_sum(list_transform(c,lambda z: z[5]))<reviewed)=0,'pass',error('calendar mismatch')) AS support_check
 FROM compared;
COPY (SELECT network,count(DISTINCT station) AS stations,count(DISTINCT (station,y)) AS station_years,
 count(*) AS station_months,sum(span_hours) AS hours,sum(complete_days) AS complete_days,
 sum(reviewed) AS reviewed_hours FROM compared GROUP BY network ORDER BY network)
 TO 'coverage.csv' (HEADER);
