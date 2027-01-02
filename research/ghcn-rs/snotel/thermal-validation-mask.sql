.bail on
SET threads=3;
SET memory_limit='1500MB';
CREATE TEMP TABLE cases AS SELECT sid,id,a,b,b-a AS width,reserved_site,lo,stop,
 if(a<368184,'station',if(reserved_site,'joint','time')) AS fold,
 if(state='AK','AK','CONUS') AS region,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev
 FROM 'targets/*.parquet' JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=28279 AND sum(width)=1552862 AND countif(fold='joint')=3185
 AND countif(fold='station')=10938 AND countif(fold='time')=14156
 AND countif(a<=lo OR b>=stop OR prev>=a OR width NOT IN (1,2,5,12,23,24,72,168,720)
 OR (width>=24 AND a%24<>0) OR (width<24 AND a//24<>(b-1)//24)
 OR (fold='station' AND (NOT reserved_site OR b>341880))
 OR (fold<>'station' AND a<368184))=0,'pass',error('holdout geometry')) AS split FROM cases;
CREATE TEMP TABLE gaps AS
 SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t
 FROM read_parquet('masked/*.parquet',filename=true) WHERE temp IS NULL OR qc=0;
CREATE TEMP TABLE expected AS SELECT sid,unnest(range(a,b))::INT AS t FROM cases;
SELECT if(count(*)=1552862 AND (SELECT count(*) FROM expected ANTI JOIN gaps USING(sid,t))=0
 AND (SELECT count(*) FROM (SELECT sid,unnest([a-1,b]) AS t FROM cases) JOIN gaps USING(sid,t))=0,
 'pass',error('missing mask or anchors')) AS geometry FROM expected;
SELECT if(count(*)=111898267 AND countif((temp IS NULL)<>(qc=0) OR qc IS NULL)=0 AND
 countif(t BETWEEN date_diff('hour',DATE '1980-01-01',DATE '2024-02-29')
 AND date_diff('hour',DATE '1980-01-01',DATE '2024-03-01')-1)=14880,'pass',error('calendar')) AS masked
 FROM 'masked/*.parquet';
COPY (SELECT fold,region,width,count(DISTINCT sid) AS sites,count(*) AS blocks,sum(width) AS hours
 FROM cases GROUP BY ALL ORDER BY 1,2,3) TO 'reports/support.csv' (HEADER);
