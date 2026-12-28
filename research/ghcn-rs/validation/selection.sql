CREATE TEMP TABLE catalog AS SELECT * FROM read_csv('coverage.csv') c JOIN read_csv('meta',delim='|',header=true) m USING(station);
SELECT IF(count(*)=1517 AND count(DISTINCT station)=1517 AND countif(role='test')=283,'ok',error('split')) FROM catalog;
CREATE MACRO meters(x,y,u,v) AS 12742000*asin(sqrt(sin(radians(x-u)/2)^2+cos(radians(x))*cos(radians(u))*sin(radians(y-v)/2)^2));
CREATE TEMP TABLE pairs AS
SELECT t.station, d.station donor, d.role, d.lat,d.lon,d.z,d.name=t.name same_name, meters(t.lat,t.lon,d.lat,d.lon) dist
FROM catalog t CROSS JOIN catalog d
WHERE t.role='test' AND t.station<>d.station AND t.a<=368216 AND t.stop>=394520 AND t.visible>=0.85*26304 AND t.masked>0
AND t.z>-500 AND t.state IN (SELECT unnest(string_split('AL AK AZ AR CA CO CT DE FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY DC',' ')));
CREATE TEMP TABLE pool AS SELECT station FROM pairs GROUP BY station HAVING min(dist)>1000 AND countif(role='dev' AND z> -500 AND NOT same_name AND dist<=300000)>0;
CREATE TEMP TABLE sites AS SELECT station,lat,lon,z elevation_m,state FROM catalog JOIN pool USING(station)
QUALIFY row_number() OVER (PARTITION BY state IN ('AK','HI') ORDER BY sha256(station))<=IF(state IN ('AK','HI'),16,48);
SELECT count(*) AS eligible, countif(state IN ('AK','HI')) AS outside FROM pool JOIN catalog USING(station);
COPY (FROM sites ORDER BY station) TO 'sites.csv' (header);
COPY (SELECT p.station,donor,round(dist)::INT AS meters,p.lat,p.lon,p.z FROM pairs p JOIN sites USING(station)
WHERE role='dev' AND p.z> -500 AND NOT same_name AND dist<=300000 ORDER BY p.station,dist,donor) TO 'options' (header);
