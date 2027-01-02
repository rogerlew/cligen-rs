.bail on
-- Single paired score. Publish aggregate results only.
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE targets AS SELECT sid,unnest(range(a,b))::INT AS t,b-a AS width,
 CASE WHEN reserved_site THEN if(a<368184,'station','joint')
 WHEN donor THEN 'time' ELSE 'new_sensor' END AS fold,if(state='AK','AK','CONUS') AS region
 FROM 'blocks/*.parquet' JOIN 'panel.parquet' USING(sid);
CREATE TEMP TABLE predictions AS SELECT 'air' AS scenario,* FROM 'observed-output/forecasts/*.parquet'
 UNION ALL SELECT 'outage' AS scenario,* FROM 'joint-output/forecasts/*.parquet';
CREATE TEMP TABLE paired AS SELECT *,if(review,r6,r5) AS guarded FROM predictions
 JOIN targets USING(sid,t,width) JOIN 'key/*.parquet' USING(sid,t);
SELECT if(count(*)=194246 AND count(DISTINCT (scenario,sid,t))=194246
 AND (SELECT count(*) FROM 'key/*.parquet')=97123 AND countif(rh IS NULL OR NOT isfinite(rh)
 OR qr IS NULL OR qr NOT IN (1,2,3) OR (qd=0)<>(dew IS NULL))=0,
 'pass',error('incorrect label pairing')) AS checked FROM paired;
CREATE TEMP MACRO td(t,r) AS (243.5*(ln(r/100)+17.67*t/(243.5+t))/(17.67-(ln(r/100)+17.67*t/(243.5+t))));
CREATE TEMP MACRO m(x) AS round(avg(x),6);
CREATE TEMP TABLE h AS SELECT *,pred-rh AS err,abs(err) AS ae,td(temp,pred) AS estimated_dew
 FROM (UNPIVOT paired ON r0,r2,r4,r5,guarded,r6 INTO NAME model VALUE pred);
SELECT if(count(*)=194246*6 AND countif(pred NOT BETWEEN 0.5 AND 100 OR estimated_dew>temp+1e-8)=0,
 'pass',error('humidity closure')) AS closure FROM h;
CREATE TEMP TABLE primary_set AS FROM h WHERE qr=3 AND rh>0;
CREATE TEMP TABLE site AS SELECT fold,scenario,model,sid,count(*) AS n,avg(ae) AS mae
 FROM primary_set GROUP BY ALL;
CREATE TEMP TABLE metrics AS SELECT fold,scenario,model,count(*) AS sites,sum(n) AS hours,
 avg(mae) AS station_mae FROM site GROUP BY ALL;
COPY (WITH pooled AS (SELECT fold,scenario,model,m(ae) AS pooled_mae,m(err) AS bias,
 round(sqrt(avg(err*err)),6) AS rmse,round(quantile_cont(ae,0.95),6) AS p95,
 countif(ae>25) AS over25 FROM primary_set GROUP BY ALL)
 SELECT * REPLACE(round(station_mae,6) AS station_mae) FROM metrics JOIN pooled USING(fold,scenario,model)
 ORDER BY 1,2,3) TO 'reports/primary.csv' (HEADER);
-- Missing support fails closed. Decisions use the unrounded station means.
COPY (WITH plan AS (SELECT * FROM (VALUES ('station'),('joint'),('time'),('new_sensor')) f(fold)
 CROSS JOIN (VALUES ('air'),('outage')) c(scenario)
 CROSS JOIN (VALUES ('r5','r4'),('guarded','r4'),('r6','r2')) k(model,reference))
 SELECT p.*,round(a.station_mae-r.station_mae,7) AS delta_era,round(a.station_mae-b.station_mae,7) AS delta_simple,
 coalesce(a.station_mae<r.station_mae AND a.station_mae<b.station_mae,false) AS pass
 FROM plan p LEFT JOIN metrics a USING(fold,scenario,model)
 LEFT JOIN metrics b ON b.fold=p.fold AND b.scenario=p.scenario AND b.model=p.reference
 LEFT JOIN metrics r ON r.fold=p.fold AND r.scenario=p.scenario AND r.model='r0'
 ORDER BY 1,2,3) TO 'reports/decision.csv' (HEADER);
COPY (SELECT a.fold,a.scenario,a.model,b.model AS reference,countif(a.mae-b.mae< -1e-8) AS wins,
 countif(abs(a.mae-b.mae)<=1e-8) AS ties,countif(a.mae-b.mae>1e-8) AS losses,
 round(median(a.mae-b.mae),6) AS median_delta FROM site a JOIN site b USING(fold,scenario,sid)
 WHERE a.model IN ('guarded','r5','r6') AND b.model IN ('r0','r2','r4','r6','r5') AND a.model<>b.model
 GROUP BY 1,2,3,4 ORDER BY 1,2,3,4) TO 'reports/wins.csv' (HEADER);
COPY (SELECT fold,scenario,model,qr,count(*) AS hours,count(DISTINCT sid) AS sites,
 countif(rh=0) AS zeros,m(ae) AS inclusive_mae,m(if(rh=0,ae,NULL)) AS zero_mae,
 countif(ae>25) AS over25 FROM h GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/grades.csv' (HEADER);
COPY (SELECT fold,scenario,model,region,width,count(*) AS hours,count(DISTINCT sid) AS sites,m(ae) AS mae,
 countif(donors>0) AS peers,m(err) AS bias FROM primary_set GROUP BY ALL ORDER BY 1,2,3,4,5)
 TO 'reports/width.csv' (HEADER);
COPY (SELECT scenario,model,width>24 AS multiday,donors>0 AS has_peers,
 count(*) AS hours,count(DISTINCT sid) AS sites,m(ae) AS mae,m(err) AS bias,countif(ae>25) AS over25
 FROM primary_set GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/duration.csv' (HEADER);
COPY (SELECT scenario,model,count(*) AS hours,count(DISTINCT sid) AS sites,m(ae) AS mae,
 m(err) AS bias,countif(ae>25) AS over25 FROM primary_set GROUP BY ALL ORDER BY 1,2) TO 'reports/pooled.csv' (HEADER);
COPY (SELECT a.fold,a.model,count(*) AS hours,m(abs(b.temp-a.temp)) AS air_mae,
 m(b.ae-a.ae) AS rh_mae_change,countif(b.ae>25 AND a.ae<=25) AS new_over25,
 countif(b.ae<=25 AND a.ae>25) AS resolved_over25 FROM primary_set a JOIN primary_set b USING(sid,t,model)
 WHERE a.scenario='air' AND b.scenario='outage' GROUP BY 1,2 ORDER BY 1,2)
 TO 'reports/paired-air.csv' (HEADER);
COPY (SELECT fold,scenario,model,qd,count(*) AS hours,count(DISTINCT sid) AS sites,
 m(abs(estimated_dew-dew)) AS mae,m(estimated_dew-dew) AS bias FROM h WHERE qd>0
 GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/dewpoint.csv' (HEADER);
