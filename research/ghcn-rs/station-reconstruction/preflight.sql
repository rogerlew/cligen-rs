.bail on
ATTACH 'baseline.duckdb' AS base (READ_ONLY);
CREATE TEMP VIEW raw AS SELECT *,TIMESTAMP '1980-01-01'+(hr+offset_hours)*INTERVAL 1 HOUR AS stamp,
 1::UINTEGER<<hour(stamp)::UINTEGER AS bitval FROM 'obs/*.parquet' JOIN base.stations USING(station);
SELECT if(count(*)=11512696 AND count(DISTINCT (station,hr))=11512696
 AND countif(stamp NOT BETWEEN first_local AND last_local)=0,'pass',error('station bounds')) AS bounds FROM raw;
WITH masks AS (
 SELECT station,stamp::DATE local_date,bit_or(if(temperature IS NULL,0,bitval)) t,
 bit_or(if(precipitation IS NULL,0,bitval)) p,bit_or(if(dew_point_temperature IS NULL,0,bitval)) d,
 bit_or(if(relative_humidity IS NULL,0,bitval)) r,bit_or(if(wind_speed IS NULL,0,bitval)) s,
 bit_or(if(wind_direction IS NULL,0,bitval)) w FROM raw GROUP BY station,stamp::DATE)
SELECT if(count(*)=479732 AND countif(month(local_date)=2 AND day(local_date)=29)=321
 AND countif((t,p,d,r,s,w) IS DISTINCT FROM (t_mask,p_mask,dew_mask,rh_mask,speed_mask,direction_mask))=0,
 'pass',error('changed mask')) AS masks FROM masks FULL JOIN base.daily USING(station,local_date);
SELECT if(count(*)=8989592 AND count(DISTINCT (station,hr))=8989592 AND countif(speed=0)=1199599,
 'pass',error('wind audit')) AS pairs FROM 'matched.parquet';
COPY (SELECT * FROM 'matched.parquet' ORDER BY station,hr) TO 'vectors' (FORMAT parquet,PARTITION_BY(station));
SELECT if(count(*)=50 AND sum(whole_years_in_span)=1240,'pass',error('years')) AS years FROM base.stations;
