SET memory_limit='5GB';
ATTACH 'panels.duckdb' AS p (READ_ONLY);
SELECT IF(count(*)=1077 AND countif(v.lo<d.hi AND d.lo<v.hi)=0 AND sum(v.hi-v.lo)=46698168
 AND sum(v.accepted)=44285737 AND sum(v.complete_days)=1793946,'ok',error('validation axis'))
FROM 'validation/sites.csv' v JOIN 'dev/sites.csv' d USING(station);
CREATE TABLE donors AS SELECT station,date_diff('hour',timestamp '1980-01-01',first_hour) AS a,vals
 FROM p.panels SEMI JOIN (SELECT DISTINCT donor FROM 'dev/edges.csv') ON station=donor WHERE element='precipitation';
CREATE TABLE gaps AS SELECT left(parse_filename(filename),11) AS station,hr
 FROM read_parquet(['dev/inputs/*.parquet','validation/inputs/*.parquet'],filename=true) WHERE gap<>0;
COPY (WITH v AS (SELECT station,a+generate_subscripts(vals,1)-1 AS hr,unnest(vals) AS amount FROM donors),
 masked AS (SELECT station,hr,IF(g.hr IS NULL,amount,NULL) AS amount FROM v LEFT JOIN gaps g USING(station,hr))
 SELECT station,min(hr) AS start_hr,list(amount ORDER BY hr) AS vals FROM masked GROUP BY 1 ORDER BY 1)
 TO 'donors.parquet' (FORMAT parquet);
SELECT IF(count(vals)=0,'ok',error('donor leakage')) FROM
 (SELECT station,start_hr+generate_subscripts(vals,1)-1 hr,unnest(vals) vals FROM 'donors.parquet') JOIN gaps USING(station,hr);
