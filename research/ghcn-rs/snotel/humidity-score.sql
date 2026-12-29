.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE paired AS SELECT sid,t,width,if(state='AK','AK','CONUS') AS region,
 temp,method,rh,dew,qr,qd,source,r0,r1,r2,r3,r4,r5,r6,review,if(review,r6,r5) AS guarded
 FROM 'key/*.parquet' JOIN 'pred/*.parquet' USING(sid,t) JOIN 'stations.parquet' USING(sid)
 JOIN (SELECT sid,t,review FROM 'temperature/*/*.parquet') USING(sid,t);
SELECT if(count(*)=202931 AND count(*)=(SELECT count(*) FROM 'key/*.parquet')
 AND count(DISTINCT (sid,t))=count(*) AND countif(rh IS NULL OR qr NOT IN (1,2,3)
 OR NOT isfinite(temp+r0+r1+r2+r3+r4+r5+r6))=0,'pass',error('paired outcomes')) AS paired_check FROM paired;
CREATE TEMP MACRO td(t,r) AS (243.5*(ln(r/100)+17.67*t/(243.5+t))/(17.67-(ln(r/100)+17.67*t/(243.5+t))));
CREATE TEMP TABLE h AS SELECT *,abs(pred-rh) AS ae,pred-rh AS bias,td(temp,pred) AS predicted_dew
 FROM (UNPIVOT paired ON r0,r1,r2,r3,r4,r5,r6,guarded INTO NAME model VALUE pred);
SELECT if(count(*)=202931*8 AND countif(pred NOT BETWEEN 0.5 AND 100 OR predicted_dew>temp+1e-8)=0,
 'pass',error('candidate bounds')) AS forecasts FROM h;
CREATE TEMP MACRO m(x) AS round(avg(x),5);
COPY (WITH by_site AS (SELECT qr,cohort,model,sid,count(*) AS n,sum(ae) AS total,sum(bias) AS signed_error,
 sum(ae*ae) AS sse,countif(ae>25) AS large FROM h CROSS JOIN (VALUES ('inclusive'),('positive'),('zero')) c(cohort)
 WHERE cohort='inclusive' OR (cohort='positive' AND rh>0) OR (cohort='zero' AND rh=0)
 GROUP BY ALL)
 SELECT qr,cohort,model,count(*) AS sites,sum(n) AS hours,m(total/n) AS station_mae,
 round(sum(total)/sum(n),5) AS pooled_mae,round(sqrt(sum(sse)/sum(n)),5) AS rmse,
 round(sum(signed_error)/sum(n),5) AS bias,sum(large) AS errors_over25
 FROM by_site GROUP BY ALL ORDER BY 1 DESC,2,3) TO 'reports/humidity.csv' (HEADER);
COPY (SELECT region,width,model,count(*) AS hours,count(DISTINCT sid) AS sites,m(ae) AS mae,
 m(bias) AS bias,countif(ae>25) AS large FROM h WHERE qr=3 AND rh>0 GROUP BY ALL ORDER BY 1,2,3)
 TO 'reports/width.csv' (HEADER);
COPY (SELECT if(width<=24,'short','multiday') AS span,model,count(*) AS hours,
 m(ae) AS mae,m(bias) AS bias,round(quantile_cont(ae,0.95),5) AS p95,
 countif(ae>25) AS large FROM h WHERE qr=3 AND rh>0 GROUP BY ALL ORDER BY 1,2)
 TO 'reports/duration.csv' (HEADER);
COPY (SELECT source,region,method>0 AS filled_air,model,count(*) AS hours,m(ae) AS mae,m(bias) AS bias
 FROM h WHERE qr=3 AND rh>0 GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/inputs.csv' (HEADER);
COPY (SELECT qd,model,count(*) AS hours,count(DISTINCT sid) AS sites,
 m(abs(predicted_dew-dew)) AS mae,m(predicted_dew-dew) AS bias,
 countif(dew>temp) AS above_air FROM h WHERE dew IS NOT NULL GROUP BY ALL ORDER BY 1,2)
 TO 'reports/dewpoint.csv' (HEADER);
COPY (WITH scores AS (SELECT sid,model,round(avg(ae),8) AS mae FROM h WHERE qr=3 AND rh>0 GROUP BY ALL)
 SELECT a.model,b.model AS reference,countif(a.mae<b.mae) AS wins,countif(a.mae=b.mae) AS ties,
 countif(a.mae>b.mae) AS losses FROM scores a JOIN scores b USING(sid)
 WHERE a.model<>b.model GROUP BY 1,2 ORDER BY 1,2) TO 'reports/wins.csv' (HEADER);

-- Post-score safety diagnostic. S8 flagged air readings can cause extreme inferred dew points.
COPY (WITH flagged AS (FROM paired WHERE review)
 SELECT qr,rh=0 AS dry,count(*) AS hours,count(DISTINCT sid) AS sites,
 m(abs(r5-rh)) AS r5_mae,m(abs(r6-rh)) AS r6_mae,
 countif(td(temp,r5)>30) AS r5_warm,countif(td(temp,r6)>30) AS r6_warm,
 m(abs(r1-rh)) AS r1_mae FROM flagged GROUP BY 1,2 ORDER BY 1,2)
 TO 'reports/flagged.csv' (HEADER);
