.bail on
SET threads=1;
CREATE TABLE heights AS SELECT * FROM read_csv('heights.csv',header=false,
  columns={'station':'VARCHAR','z':'DOUBLE','east':'DOUBLE','west':'DOUBLE','north':'DOUBLE','south':'DOUBLE'});
SELECT IF(count(*)=118 AND count(DISTINCT station)=118,'pass',error('DEM keys')) AS terrain
 FROM heights JOIN 'cells.csv' USING(station);
CREATE MACRO uplift(u,v,e,w,n,s) AS ((u*(e-w)+v*(n-s))/20000.0);
SELECT IF(uplift(10.,-5.,200.,0.,0.,200.)=0.15,'pass',error('slope')) AS orientation;
COPY (WITH samples AS (
 SELECT f.key,f.peak_hour,g.u850,g.v850,d.*,
  sp>85000 AND z>-500 AND east>-500 AND west>-500 AND north>-500 AND south>-500 AS usable
 FROM 'features.parquet' f JOIN heights d ON (f.key>>32)=CAST(substr(d.station,3) AS UBIGINT)
 JOIN 'era5.parquet' g ON d.station=g.station AND f.peak_hour=g.hour)
 SELECT key,peak_hour,
  IF(usable,uplift(u850::DOUBLE,v850::DOUBLE,east,west,north,south),NULL) AS peak_uplift,
  IF(usable,z-(east+west+north+south)/4.,NULL) AS peak_exposure
 FROM samples ORDER BY key) TO 'terrain/features.parquet' (FORMAT PARQUET);
