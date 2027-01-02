SET memory_limit='5GB';
ATTACH 'daily.duckdb' AS d (READ_ONLY);
ATTACH 'panels.duckdb' AS p (READ_ONLY);
CREATE TABLE sites AS SELECT *,date '1980-01-01'+((lo+offset_hours)//24)::INT AS first_day,
    date '1980-01-01'+((hi+offset_hours)//24)::INT AS stop_day FROM 'sites.csv' JOIN 'stations.csv' USING(station);
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND sum(hi-lo)=47190216
 AND sum(accepted)=45282594 AND sum(complete_days)=1849997
 AND sum(visible)=30985575 AND sum(day+week+month)=14297016
 AND countif(missing+visible+day+week+month<>hi-lo)=0,'ok',error('sample changed'))
 FROM sites JOIN 'counts.csv' USING(station);
CREATE TABLE nodes AS SELECT station AS donor,lat,lon FROM 'stations.csv'
 SEMI JOIN read_csv('dev_ids',columns={'id':'VARCHAR'},header=false) ON station=id
 SEMI JOIN (FROM p.quality WHERE eligible AND element='precipitation') USING(station);
COPY (SELECT a.station,b.donor,12742000*asin(sqrt(sin(radians(b.lat-a.lat)/2)^2+
 cos(radians(a.lat))*cos(radians(b.lat))*sin(radians(b.lon-a.lon)/2)^2)) AS meters
 FROM sites a CROSS JOIN nodes b WHERE a.station<>b.donor AND meters BETWEEN 1000 AND 300000
 QUALIFY row_number() OVER (PARTITION BY a.station ORDER BY meters,b.donor)<=8 ORDER BY 1,3,2)
 TO 'edges.csv' (HEADER);

-- Censor all artificial gaps in the donor pool too, across all stations.
CREATE TABLE donors AS SELECT station,date_diff('hour',timestamp '1980-01-01',first_hour) AS a,vals
 FROM p.panels SEMI JOIN (SELECT DISTINCT donor FROM 'edges.csv') ON station=donor WHERE element='precipitation';
CREATE MACRO sid(f) AS left(parse_filename(f),11);
CREATE TABLE reports AS SELECT sid(filename) AS station,hr,observed,gap
 FROM read_parquet('inputs/*.parquet',filename=true);
SELECT IF(count(*)=47190216 AND count(observed)=30985575 AND countif(gap<>0 AND observed IS NOT NULL)=0,'ok',error('visible mask')) FROM reports;
COPY (WITH v AS (SELECT station,a+generate_subscripts(vals,1)-1 AS hr,unnest(vals) AS amount FROM donors),
 masked AS (SELECT station,hr,IF(coalesce(gap,0)>0,NULL,amount) AS amount FROM v LEFT JOIN reports USING(station,hr))
 SELECT station,min(hr) AS start_hr,list(amount ORDER BY hr) AS vals FROM masked GROUP BY 1 ORDER BY 1)
 TO 'donors.parquet' (FORMAT parquet);
SELECT IF(countif(observed*10<>round(observed*10))=0,'ok',error('hourly precision')) FROM reports;
CREATE TABLE visible AS
 SELECT station,date '1980-01-01'+((hr+offset_hours)//24)::INTEGER AS dt,
 IF(count(observed)=24,sum(round(observed*10)::BIGINT),NULL) AS total
 FROM reports JOIN sites USING(station) GROUP BY 1,2;
CREATE TABLE m AS SELECT station,month_start,line,first_day,stop_day FROM d.monthly JOIN sites USING(station)
 WHERE element='PRCP' AND month_start<stop_day AND last_day(month_start)>=first_day;
CREATE TABLE daily AS WITH c AS (
 SELECT station,month_start+i::INT AS dt,substring(line,22+8*i,8) AS cell FROM m CROSS JOIN range(31) t(i)
 WHERE dt>=first_day AND dt<stop_day AND dt<=last_day(month_start))
 SELECT station,dt,cell[8] AS source,cell[:5]::INT AS tenths FROM c WHERE cell[:5]::INT>=0
 AND cell[6] IN (' ','T') AND cell[7]=' ' AND cell[8] NOT IN (' ','S','2','M');
CREATE TABLE alignment AS WITH triples AS (
 SELECT station,dt,total,lag(total) OVER w AS prev,lead(total) OVER w AS nxt FROM visible
 WINDOW w AS (PARTITION BY station ORDER BY dt)),
 scores AS (
 SELECT station,source,count(*) AS n,countif(abs(total-tenths)*10<=greatest(100,tenths)) AS matches,
 sum(abs(total-tenths) ORDER BY dt)/10. AS err,sum(abs(prev-tenths) ORDER BY dt)/10. AS earlier,sum(abs(nxt-tenths) ORDER BY dt)/10. AS later
 FROM triples JOIN daily USING(station,dt)
 WHERE total IS NOT NULL AND prev IS NOT NULL AND nxt IS NOT NULL AND (total>0 OR tenths>0)
 GROUP BY 1,2)
 SELECT *,n>=30 AND matches*5>=n*4 AND err<least(earlier,later) AS pass FROM scores;
COPY (FROM alignment ORDER BY station,source) TO 'alignment.parquet' (FORMAT parquet);
COPY (SELECT station,list(IF(pass,tenths/10.,NULL) ORDER BY dt) AS totals
 FROM visible LEFT JOIN daily USING(station,dt) LEFT JOIN alignment USING(station,source)
 GROUP BY 1 ORDER BY 1) TO 'control.parquet' (FORMAT parquet);
SELECT count(*),countif(pass),count(DISTINCT station) FILTER(pass) FROM alignment;
