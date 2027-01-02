.bail on
SET threads=4;
CREATE TEMP TABLE requests AS
 SELECT * FROM read_csv('queue',header=false,delim=' ',columns={job:'VARCHAR',station:'VARCHAR',
 duration:'VARCHAR',y:'INTEGER',z:'INTEGER',elements:'VARCHAR'});
-- Snapshot published receipts. A successful retry supersedes partial copies.
SET VARIABLE files=(SELECT list(file) FROM
 (FROM glob('parquet/*/*.json') UNION ALL FROM glob('partial/*/parquet/*/*.json')));
CREATE TEMP TABLE receipts AS
 SELECT split_part(request,' ',1) AS job,request,rows AS readings,absent,filename,
 starts_with(filename,'partial/') AS incomplete
 FROM read_json(getvariable('files'),columns={request:'VARCHAR',rows:'BIGINT',absent:'VARCHAR[]'},filename=true)
 QUALIFY row_number() OVER(PARTITION BY job ORDER BY incomplete)=1;
SET VARIABLE packs=(SELECT list(replace(filename,'.json','.parquet')) FROM receipts);
SELECT if(count(*)=(SELECT count(*) FROM receipts) AND countif(num_rows<>readings OR
 (NOT incomplete AND request<>concat_ws(' ',job,station,duration,y,z,elements)))=0,
 'pass',error('queue or Parquet mismatch')) AS audit FROM receipts JOIN requests USING(job)
 JOIN parquet_file_metadata(getvariable('packs')) ON file_name=replace(filename,'.json','.parquet');
SELECT duration,count(*) AS requests,count(*) FILTER (NOT incomplete) AS packed,count(*) FILTER (incomplete) AS partial,
 count(*)-count(r.job) AS pending,sum(coalesce(readings,0)) AS readings,
 coalesce(sum(len(absent)),0) AS no_series_returned FROM requests LEFT JOIN receipts r USING(job)
 GROUP BY duration ORDER BY duration;
SELECT countif(NOT incomplete) AS packed,countif(incomplete) AS partial,count(DISTINCT station) AS stations,
 sum(readings) AS readings FROM requests JOIN receipts USING(job);
COPY (SELECT station,duration,job,y,z,unnest(absent) AS element FROM requests JOIN receipts USING(job)
 ORDER BY job,element) TO 'audit/absent.parquet' (FORMAT parquet);
COPY (SELECT station,duration,q.job,y,z,elements,if(incomplete,'partial','pending') AS state,
 split_part(request,' ',6) AS salvaged FROM requests q LEFT JOIN receipts r USING(job)
 WHERE incomplete OR r.job IS NULL ORDER BY q.job) TO 'audit/remaining.parquet' (FORMAT parquet);
