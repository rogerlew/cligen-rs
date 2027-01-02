.bail on
-- Closest depth to 25 mm, breaking ties chronologically. The display does
-- not select on observed intensity or model performance.
CREATE TABLE examples AS
 WITH dates AS (SELECT t.*,make_date(y,m,dom) dt,peak,u."offset" AS shift_hours
 FROM 'queries.parquet' t JOIN 'days.parquet' USING(station,y,m,dom,depth)
 JOIN 'us.csv' u USING(station)
 WHERE station IN ('US03047','US03055','US63831','US04237')
 QUALIFY row_number() OVER (PARTITION BY station ORDER BY abs(depth-2500),y,m,dom)=1),
 bins AS (SELECT *,((dt-date '2019-01-01')*24-shift_hours)*12 AS i FROM dates),
 data AS (SELECT regexp_extract(filename,'(US[0-9]+).parquet$',1) station,native
 FROM read_parquet(['native/US03047.parquet','native/US03055.parquet','native/US63831.parquet','native/US04237.parquet'],filename=true))
 SELECT station,dt,depth,peak,native[i+1:i+288] AS rain FROM bins JOIN data USING(station);
SELECT IF(count(*)=4 AND countif(len(rain)=288 AND list_min(rain)>=0 AND list_sum(rain)=depth AND
 list_max(list_transform(range(1,284),lambda k: list_sum(rain[k:k+5])))=peak)=4,1,error('example mismatch')) FROM examples;
COPY (FROM examples ORDER BY station) TO 'examples.json' (FORMAT JSON,ARRAY);
