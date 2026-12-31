.bail on
SET threads=1;
SET memory_limit='1500MB';
CREATE TEMP MACRO station(f) AS split_part(parse_filename(f),'.',1)::INT;
CREATE TEMP TABLE days AS
 SELECT station(filename) AS sid,t//24 AS day,count(temp)=24 AS complete
 FROM read_parquet('masked/*.parquet',filename=true) GROUP BY 1,2;
CREATE TEMP TABLE paired AS
 SELECT *,complete AND low IS NOT NULL AND high IS NOT NULL AS keep
 FROM (SELECT station(filename) AS sid,* EXCLUDE(filename)
 FROM read_parquet('../controls/*.parquet',filename=true)) JOIN days USING(sid,day);
SELECT if(count(*)=3065316 AND count(DISTINCT(sid,day))=count(*),
 'pass',error('control days')) AS calendar,countif(NOT keep) AS suppressed FROM paired;
COPY (SELECT sid,day,if(keep,low,NULL) AS low,if(keep,high,NULL) AS high,
 if(keep,ql,0) AS ql,if(keep,qh,0) AS qh FROM paired ORDER BY sid,day)
 TO 'cleaned' (FORMAT parquet,PARTITION_BY(sid));
