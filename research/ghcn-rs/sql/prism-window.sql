-- Run in raw/prism-window after validating the four Explorer metadata headers.
CREATE TEMP TABLE sites AS
SELECT station,lat,lon FROM read_csv('../../artifacts/regional-sites.csv')
WHERE state NOT IN ('AK','HI');
CREATE TEMP TABLE grid AS
SELECT Name AS station,Latitude AS lat,Longitude AS lon,Date AS label,
       "ppt (mm)"::DOUBLE AS mm,filename
FROM read_parquet(['2019.parquet','2020.parquet','2021.parquet','2022.parquet'],filename=true);
CREATE TEMP TABLE coverage AS SELECT IF(count(*)=44977 AND count(DISTINCT (station,label))=44977
 AND countif(mm>=0 AND isfinite(mm) AND label BETWEEN DATE '2019-01-01' AND DATE '2022-01-01'
 AND filename=year(label)::VARCHAR||'.parquet')=44977
 AND (SELECT count(*) FROM grid JOIN sites USING(station,lat,lon))=44977
 AND (SELECT count(*) FROM sites)=41,'ok',error('invalid PRISM coverage, coordinates or amounts'))
 AS prism_check FROM grid;
SELECT station,label,mm FROM grid ORDER BY station,label;
