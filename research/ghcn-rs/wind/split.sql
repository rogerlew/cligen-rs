SET threads=8;
CREATE TABLE truth AS SELECT * FROM 'visible.parquet' WHERE station<>'USM00074455';
CREATE TABLE sites AS SELECT station, first_hr, last_hr,
 'S'||(md5_number_lower(station)%5)::VARCHAR AS site_fold,'B'||basin::VARCHAR AS basin_fold
 FROM 'eligible.csv' JOIN read_csv('basin.csv',all_varchar=true) ON station=id
 WHERE hits='1' AND station<>'USM00074455';
SELECT if(count(*)=169 AND count(distinct station)=169 AND count(distinct basin_fold)=16,'ok',error('roster')) roster FROM sites;
SELECT if(count(*)=4110273 AND count(distinct (station,hr))=count(*) AND countif(speed=0)=313950
 AND countif(hr>=352056 AND hr<352080)=3862 AND min(hr)=341888 AND max(hr)=368191
 AND countif(speed<0 OR bearing NOT BETWEEN 0 AND 360 OR (bearing=0 AND speed>0))=0,'ok',error('calendar')) AS preflight FROM truth;
CREATE TABLE blocks AS
 WITH lengths AS (SELECT unnest([1,6,24,168,720]) AS width,unnest(range(5)) AS k),
 years AS (SELECT unnest([341888,350648,359432]) AS t0)
 SELECT station,width, (t0+300+1600*((k+md5_number_lower(station||t0::VARCHAR)%5)%5)::INT+
 (md5_number_lower(station||t0::VARCHAR||'/'||k::VARCHAR)%800)::INT) AS begin_hr
 FROM sites CROSS JOIN lengths CROSS JOIN years;
CREATE TABLE hidden AS SELECT station,width,unnest(range(begin_hr,begin_hr+width)) hr FROM blocks;
SELECT if(count(*)=169*3*919 AND count(distinct(station,hr))=count(*) AND
 countif(hr<=first_hr OR hr>=last_hr)=0,'ok',error('outage geometry')) AS schedule FROM hidden JOIN sites USING(station);
CREATE TABLE folds AS SELECT DISTINCT site_fold AS fold FROM sites UNION SELECT DISTINCT basin_fold FROM sites UNION SELECT 'G';
COPY (SELECT * FROM folds ORDER BY fold) TO 'folds' (HEADER false);
COPY (SELECT * FROM sites ORDER BY station) TO 'sites.csv' (HEADER);
COPY (SELECT width,count(*) n,count(distinct station) sites,countif(speed=0) calm FROM truth JOIN hidden USING(station,hr) GROUP BY width ORDER BY width) TO 'gap-counts.csv' (HEADER);
COPY (SELECT * FROM blocks ORDER BY station,begin_hr) TO 'blocks.csv' (HEADER);
