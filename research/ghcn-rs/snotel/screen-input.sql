.bail on
SET threads=6;
CREATE TABLE stations AS SELECT *,greatest(date '1980-01-01',first_stamp::DATE) AS start_day,
 least(date '2025-12-31',last_stamp::DATE) AS end_day,
 least(403248,greatest(0,date_diff('hour',date '1980-01-01',first_stamp))) AS start_h,
 least(403249,date_diff('hour',date '1980-01-01',last_stamp)+1) AS stop_h
 FROM 'base/roster.parquet' ORDER BY id;
SELECT if(count(*)=934 AND count(DISTINCT id)=934 AND countif(start_day>end_day)=10
 AND date_diff('hour',date '1980-01-01',date '2026-01-01')=403248,
 'pass',error('roster or calendar changed')) AS calendar FROM stations;
COPY (SELECT id,least(16802,start_day-date '1980-01-01'),end_day-date '1980-01-01'+1,start_h,stop_h
 FROM stations ORDER BY id) TO 'sites' (HEADER false,DELIMITER ' ');

CREATE TEMP TABLE queue AS
 SELECT * EXCLUDE(filename),contains(filename,'/weather/') AS supplemental FROM
 read_csv(['base/queue','base/weather/queue'],header=false,delim=' ',filename=true,
 columns={job:'VARCHAR',station:'VARCHAR',duration:'VARCHAR',y:'INTEGER',z:'INTEGER',elements:'VARCHAR'});
CREATE TABLE sources AS
 WITH receipts AS (
 SELECT split_part(request,' ',1) AS job,request,filename,rows AS readings,absent,parquet_sha256,
 contains(filename,'/partial/') AS partial,contains(filename,'/weather/') AS supplemental
 FROM read_json(['base/parquet/*/*.json','base/partial/*/parquet/*/*.json',
 'base/weather/parquet/*/*.json','base/weather/partial/*/parquet/*/*.json'],
 columns={request:'VARCHAR',rows:'BIGINT',absent:'VARCHAR[]',parquet_sha256:'VARCHAR'},filename=true)
 QUALIFY row_number() OVER (PARTITION BY job ORDER BY partial)=1)
 SELECT * FROM queue LEFT JOIN receipts USING(job,supplemental) ORDER BY job;
SELECT if(count(*)=27820 AND count(DISTINCT job)=27820 AND count(filename)=11812
 AND sum(readings)=1624209080 AND countif(partial)=800 AND
 countif(filename IS NOT NULL AND (request<>concat_ws(' ',job,station,duration,y,z,split_part(request,' ',6))
 OR (NOT partial AND elements<>split_part(request,' ',6))
 OR NOT list_has_all(string_split(elements,','),string_split(split_part(request,' ',6),','))))=0,
 'pass',error('unexpected archive revision')) AS snapshot FROM sources;
COPY (SELECT station,duration,filename,request FROM sources
 WHERE filename IS NOT NULL AND duration IN ('HOURLY','DAILY') ORDER BY station,filename)
 TO 'inputs' (HEADER false,DELIMITER ' ',QUOTE '');
CREATE TABLE acquisition AS
 SELECT supplemental,duration,count(*) AS requested,count(filename) AS returned_jobs,countif(partial) AS partials,
 sum(readings) AS readings,sum(len(absent)) AS absent_elements FROM sources GROUP BY ALL;
FROM acquisition ORDER BY 1,2;


COPY (SELECT job,station,duration,y,z,elements,supplemental,request,parquet_sha256,partial
 FROM sources ORDER BY job) TO 'source-list' (HEADER false);
COPY (FROM stations ORDER BY id) TO 'roster-list' (HEADER false);
