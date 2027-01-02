.bail on
SET threads=6;
SET memory_limit='6GB';
CREATE TEMP TABLE obs AS SELECT cell,t-offset_hours-140256+1 AS ending,station,local_date,solar_source,
 solar_flags,obs_solar_j_m2/1e6 AS mj FROM hourly JOIN stations USING(station)
 WHERE solar_source IS NOT NULL;
SET VARIABLE files=(SELECT list('cache/solar/'||cell||'.parquet' ORDER BY cell) FROM (SELECT DISTINCT cell FROM obs));
CREATE TEMP TABLE pairs AS SELECT o.*,shortwave_radiation::DOUBLE*0.0036 AS grid_mj FROM
 (SELECT split_part(parse_filename(filename),'.',1) AS cell,file_row_number AS ending,shortwave_radiation
 FROM read_parquet(getvariable('files'),filename=true,file_row_number=true)) JOIN obs o USING(cell,ending);
SELECT if(count(*)=4368099 AND count(grid_mj)=count(*),'pass',error('ERA5 alignment')) AS clocks FROM pairs;
COPY (WITH dates AS (SELECT station,local_date,solar_source,sum(mj) measured,sum(grid_mj) era,
 bool_or(solar_flags>0) AS flagged FROM pairs GROUP BY ALL HAVING count(*)=24)
 SELECT solar_source,if(year(local_date)<2022,'1996-2021','2022-2025') AS period,flagged,
 count(DISTINCT station) sites,count(*) AS days,round(avg(measured),4) measured_mj,round(avg(era),4) era_mj,
 round(avg(era-measured),4) AS grid_minus_station_mj,round(max(measured),4) max_mj FROM dates GROUP BY ALL ORDER BY 1,2,3)
 TO 'reports/light.csv' (HEADER);
