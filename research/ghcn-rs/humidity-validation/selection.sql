SET threads=10;
CREATE TEMP TABLE channels AS
SELECT string_split(filename,'/')[-2] AS station,string_split(filename,'/')[-3] AS role,element,
 a,a+len(vals) AS stop, list_count(list_slice(vals,306825-a,333128-a)) AS visible
FROM read_parquet('@MASK@/*/US*/inputs.parquet',filename=true)
WHERE element IN ('temperature','relative_humidity','dew_point_temperature');
CREATE TEMP TABLE catalog AS SELECT * FROM channels JOIN read_csv('meta',delim='|',header=true) USING(station)
WHERE element='temperature';
SELECT IF(count(*)=1517 AND count(DISTINCT station)=1517 AND countif(role='test')=283,'ok',error('split')) FROM catalog;
CREATE TEMP TABLE b AS SELECT DISTINCT station
FROM read_csv('@MASK@/*/US*/blocks.csv',header=false,columns={'station':'VARCHAR','a':'INTEGER','w':'INTEGER','role':'VARCHAR'})
WHERE a<333128 AND a+w>306824;
CREATE TEMP TABLE qualified AS
SELECT t.*,state IN ('AK','HI') AS outside
FROM catalog t JOIN b USING(station)
WHERE t.a<=306824 AND t.stop>=333128 AND t.visible>=0.85*26304 AND t.z> -500
AND station IN (SELECT station FROM channels WHERE element='relative_humidity' AND a<=306824 AND stop>=333128 AND visible>=0.85*26304)
AND station NOT IN (SELECT station FROM '@P@/20261228-temperature-validation/artifacts/sites.csv')
AND station NOT IN (SELECT station FROM '@P@/20261228-ghcnh-imputation/artifacts/regional-sites.csv')
AND ((role='dev' AND outside) OR (role='test' AND NOT outside))
AND t.state IN (SELECT unnest(string_split('AL AK AZ AR CA CO CT DE FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY DC',' ')));
CREATE MACRO meters(x,y,u,v) AS 12742000*asin(sqrt(sin(radians(x-u)/2)^2+cos(radians(x))*cos(radians(u))*sin(radians(y-v)/2)^2));
CREATE TEMP TABLE pairs AS
SELECT t.station,d.station donor,d.lat,d.lon,d.z,meters(t.lat,t.lon,d.lat,d.lon) dist,
d.role='dev' AND d.z> -500 AND d.name<>t.name AND d.station NOT IN (SELECT station FROM qualified) AS eligible
FROM qualified t CROSS JOIN catalog d WHERE t.station<>d.station;
CREATE TEMP TABLE pool AS SELECT station FROM pairs GROUP BY station HAVING min(dist)>1000 AND countif(eligible AND dist<=300000)>0;
CREATE TEMP TABLE sites AS SELECT station,lat,lon,z elevation_m,state,role FROM qualified JOIN pool USING(station)
QUALIFY row_number() OVER (PARTITION BY outside ORDER BY sha256(station))<=IF(outside,16,48);
SELECT outside,count(*) FROM pool JOIN qualified USING(station) GROUP BY outside;
COPY (FROM sites ORDER BY station) TO 'sites.csv' (header);
COPY (SELECT p.station,donor,round(dist)::INT AS meters,p.lat,p.lon,p.z FROM pairs p JOIN sites USING(station)
WHERE eligible AND dist<=300000 ORDER BY p.station,dist,donor) TO 'options' (header);
-- Count overlapping test channels independently of the stratum filters.
CREATE TEMP TABLE outside_test AS
SELECT station,bool_or(element='temperature') air,bool_or(element='relative_humidity') rh
FROM channels JOIN read_csv('meta',delim='|',header=true) USING(station)
WHERE role='test' AND state IN ('AK','HI') AND station NOT IN
 (SELECT station FROM '@P@/20261228-temperature-validation/artifacts/sites.csv') GROUP BY station;
SELECT IF(countif(air AND rh)=0,'ok',error('new independent outside sites')) FROM outside_test;
COPY (SELECT (SELECT countif(air) FROM outside_test) AS remaining_test_outside_t,
(SELECT countif(rh) FROM outside_test) AS remaining_test_outside_rh,
(SELECT countif(air AND rh) FROM outside_test) AS remaining_test_outside_both,
countif(NOT outside) AS eligible_test_continental,countif(outside) AS eligible_dev_outside
FROM pool JOIN qualified USING(station)) TO 'pool.csv' (header);
