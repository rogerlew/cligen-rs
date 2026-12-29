.bail on
SET threads=3;
SET memory_limit='1600MB';
CREATE TEMP TABLE days AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t//24 AS day,
 count(*) AS n,count(temp) AS visible,min(temp) AS a,max(temp) AS b,countif(qc=3) AS verified,countif(qc=2) AS corrected
 FROM read_parquet('masked/*.parquet',filename=true) GROUP BY 1,2;
CREATE TEMP TABLE bounds AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,
 day,low,high,ql,qh FROM read_parquet('controls/*.parquet',filename=true);
SELECT if(sum(n)=73568136 AND count(DISTINCT sid)=534 AND countif(n=24)=3065316,
 'pass',error('development hours')) AS support FROM days;
COPY (SELECT count(*) AS dates,sum(n) AS hours,sum(visible) AS visible_hours,
 countif(verified=24) AS verified_days,countif(low<=high) AS paired,countif(low>high) AS inverted,
 countif(visible<24) AS incomplete,countif(visible<24 AND low<=high) AS incomplete_paired
 FROM days JOIN bounds USING(sid,day) WHERE n=24) TO 'reports/controls.csv' (HEADER);
COPY (SELECT ql AS grade,shift,count(*) AS days,round(avg(abs(a-low)),5) AS tmin_mae,
 round(avg(abs(b-high)),5) AS tmax_mae,round(avg(a-low),5) AS tmin_bias,
 round(avg(b-high),5) AS tmax_bias,countif(a<low-0.56 OR b>high+0.56) AS outside
 FROM days CROSS JOIN (VALUES (-1),(0),(1)) shifts(shift)
 JOIN bounds c ON days.sid=c.sid AND days.day+shift=c.day
 WHERE ((verified=24 AND ql=3) OR (corrected=24 AND ql=2)) AND qh=ql AND low<=high GROUP BY ql,shift ORDER BY 1,2)
 TO 'reports/alignment.csv' (HEADER);
