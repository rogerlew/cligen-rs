SET threads=7;
SET memory_limit='5GB';
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND sum(span_hours)=213529709 AND bool_and(
 hi-lo=span_hours AND first_local=timestamp '1980-01-01'+(lo+offset_hours)*interval 1 hour
 AND last_local=timestamp '1980-01-01'+(hi-1+offset_hours)*interval 1 hour AND first_local>=date '1996-01-01'
 AND last_local<date '2026-01-01') AND (SELECT inputs_sha256 FROM identity)='0591dbd1f044394bb3b02083ac0d54efb286db9528a8fd11b0921e5926881ee3',
 'ok',error('weather build')) FROM stations;
SELECT IF(count(*)=8898006 AND countif(hours_in_span=24)=8895961 AND sum(hours_in_span)=213529709
 AND countif(month(local_date)=2 AND day(local_date)=29)=6178 AND date '2000-03-01'-date '2000-02-28'=2
 AND date '2001-03-01'-date '2001-02-28'=1,'ok',error('calendar')) FROM daily;
CREATE TEMP TABLE coverage AS SELECT station,min(hr) a,max(hr) b,count(*) n,count(precipitation) accepted,
 countif(precipitation<0 OR NOT isfinite(precipitation) OR precipitation*10<>round(precipitation*10)) bad
 FROM 'weather/obs/*.parquet' GROUP BY station;
SELECT IF(count(*)=1077 AND sum(c.n)=213529709 AND sum(c.accepted)=186446404 AND sum(bad)=0 AND
 bool_and(c.a=s.lo AND c.b+1=s.hi AND c.n=s.span_hours AND c.accepted=e.measured AND e.span_hours=c.n),
 'ok',error('precipitation support')) FROM coverage c JOIN stations s USING(station)
 JOIN element_support e USING(station) WHERE e.element='precipitation';
COPY (SELECT station,s.lo,s.hi,offset_hours,round((latitude+90)*4)::INT AS y,round((longitude+180)*4)::INT AS x,
 first_local::DATE AS first_day,last_local::DATE AS last_day FROM stations s ORDER BY station) TO 'sites.csv' (HEADER);
COPY (SELECT station,donor,meters FROM 'weather/edges.csv' WHERE element='precipitation' ORDER BY 1,3,2) TO 'edges.csv' (HEADER);
COPY (SELECT station,hr,precipitation AS mm FROM 'weather/obs/*.parquet' WHERE precipitation>=75 ORDER BY 1,2) TO 'extreme.parquet' (FORMAT parquet);
