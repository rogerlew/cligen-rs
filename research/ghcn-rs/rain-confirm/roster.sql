ATTACH 'hourly/national/panels.duckdb' AS p (READ_ONLY);
ATTACH 'hourly/national/masked.duckdb' AS mask (READ_ONLY);
CREATE TABLE geo AS SELECT station,lat,lon,round((lat+90)*4)::INT AS y,round((lon+180)*4)::INT AS x
 FROM 'stations.csv' JOIN read_csv('hourly/ghcnh-station-list.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote='')
 ON station=substr(line,1,11) WHERE substr(line,39,2) IN
 ('AL','AK','AZ','AR','CA','CO','CT','DE','FL','GA','HI','ID','IL','IN','IA','KS','KY','LA','ME','MD','MA','MI','MN','MS','MO','MT','NE','NV','NH','NJ','NM','NY','NC','ND','OH','OK','OR','PA','RI','SC','SD','TN','TX','UT','VT','VA','WA','WV','WI','WY','DC');
CREATE TABLE previous AS SELECT station,lat,lon,round((lat+90)*4)::INT AS y,round((lon+180)*4)::INT AS x
 FROM 'stations.csv' SEMI JOIN (SELECT station FROM 'prior/sites.csv' UNION SELECT donor FROM 'prior/edges.csv') USING(station);
CREATE TABLE candidates AS SELECT g.*,date_diff('hour',TIMESTAMP '1980-01-01',greatest(first_hour,TIMESTAMP '1996-01-01')) AS lo,
 date_diff('hour',TIMESTAMP '1980-01-01',last_hour)+1 AS hi
 FROM geo g JOIN p.quality USING(station)
 ANTI JOIN previous USING(station) ANTI JOIN 'regional.csv' USING(station)
 ANTI JOIN (SELECT DISTINCT station FROM mask.blocks WHERE role='test') USING(station)
 WHERE element='precipitation' AND NOT eligible AND valid_hours>=17520 AND hi-lo>=17520;
CREATE TABLE eligible AS SELECT a.*,min(12742000*asin(sqrt(sin(radians(b.lat-a.lat)/2)^2+
 cos(radians(a.lat))*cos(radians(b.lat))*sin(radians(b.lon-a.lon)/2)^2))) AS distance
 FROM candidates a CROSS JOIN previous b GROUP BY ALL HAVING distance>=10000 AND countif(a.y=b.y AND a.x=b.x)=0;
SELECT (SELECT count(*) FROM previous) prior_ids,(SELECT count(*) FROM candidates) candidates,count(*) separated FROM eligible;
COPY (SELECT station FROM eligible ORDER BY station) TO 'selected.csv' (HEADER);
COPY (SELECT station,if(starts_with(station,'USC'),'USC','other') AS cohort,lo,hi,y,x,distance FROM eligible ORDER BY station)
 TO 'candidates.csv' (HEADER);
