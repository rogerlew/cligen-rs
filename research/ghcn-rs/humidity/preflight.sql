SET threads=10;
CREATE TEMP TABLE roster AS FROM read_csv('@A@/regional-sites.csv');
CREATE TEMP TABLE edges AS FROM read_csv('@A@/temperature-edges.csv');
CREATE TEMP TABLE raw AS
SELECT string_split(filename,'/')[-2] station,element,a,vals
FROM read_parquet('@MASK@/dev/US*/inputs.parquet',filename=true)
WHERE station IN (SELECT station FROM roster UNION SELECT donor FROM edges)
AND element IN ('temperature','relative_humidity','dew_point_temperature','precipitation');
CREATE TEMP TABLE sites AS SELECT * FROM roster WHERE station IN
(SELECT station FROM raw WHERE element IN ('temperature','relative_humidity') AND a<=341888 AND a+len(vals)>=368192 GROUP BY station HAVING count(*)=2);
CREATE TEMP TABLE support AS SELECT station,element,a AS first_hour,a+len(vals)-1 AS last_hour
FROM raw JOIN sites USING(station) WHERE element IN ('temperature','relative_humidity','dew_point_temperature','precipitation');
SELECT IF(count(*)=47*3+18 AND countif(element='dew_point_temperature')=18 AND
 bool_and(first_hour<=341888 AND last_hour>=368191),'ok',error('partial target support')) FROM support;
COPY (FROM support ORDER BY station,element) TO 'support.csv' (header);
CREATE TEMP TABLE network AS FROM edges WHERE station IN (SELECT station FROM sites);
CREATE TEMP TABLE ids AS SELECT station FROM sites UNION SELECT donor FROM network;
CREATE TEMP TABLE aligned AS SELECT station,element,
 list_transform(range(341888,368192),lambda i:if(i>=a AND i<a+len(vals),vals[i-a+1],NULL)) x
 FROM raw JOIN ids USING(station);
CREATE TEMP TABLE channels AS SELECT station,
 first(x) FILTER(element='temperature') t,first(x) FILTER(element='relative_humidity') rh,
 first(x) FILTER(element='dew_point_temperature') td,first(x) FILTER(element='precipitation') rain
 FROM aligned GROUP BY station;
SELECT IF(count(*)=47 AND bool_and(list_count(t)>0 AND list_count(rh)>0) AND
date_diff('hour',timestamp '1980-01-01',timestamp '2019-01-01 08:00')=341888 AND
timestamp '2019-01-01 08:00'+interval '424 days'=timestamp '2020-02-29 08:00'
AND date_diff('hour',timestamp '2019-01-01 08:00',timestamp '2022-01-01 08:00')=26304,'ok',error('calendar')) FROM channels JOIN sites USING(station);
COPY (FROM sites ORDER BY station) TO 'sites.csv' (header);
COPY (SELECT * FROM network ORDER BY station,meters,donor) TO 'edges.csv' (header);
COPY (SELECT station,list_count(t) t_hours,list_count(rh) rh_hours,coalesce(list_count(td),0) td_hours,list_count(rain) rain_hours FROM channels JOIN sites USING(station) ORDER BY station) TO 'visible.csv' (header);
COPY (FROM channels ORDER BY station) TO 'fixture/inputs/channels.parquet' (format parquet,compression zstd);
SELECT count(*),count(rh),count(td) FROM channels;
