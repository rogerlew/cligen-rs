.bail on
SET threads=1;
CREATE TABLE c AS FROM 'curves.parquet';
CREATE VIEW b AS FROM 'baseline.parquet';
CREATE VIEW d AS SELECT *,peak/depth AS a,depth/50 AS f FROM 'days.parquet' WHERE phase=1;
SELECT IF(count(*)=272448 AND count(distinct(station,y,m,dom,omitted,model))=count(*)
 AND countif(input_depth=depth AND omitted<>y AND model IN ('Smooth','Region','Tail','Wide')
 AND p10>=1./48 AND p10<=p50 AND p50<=p90 AND p90<=p99 AND p99<=1 AND expected BETWEEN 1./48 AND 1
 AND at_one BETWEEN 0 AND 1 AND ((p50=1)=(at_one>=0.5)) AND ((p90=1)=(at_one>=0.1))
 AND ((p99=1)=(at_one>=0.01)))=272448,1,error('forecast shape')) FROM c JOIN d USING(station,y,m,dom);
SELECT IF(count(*)=68112 AND countif(n=3 AND p=1 AND h=1)=68112,1,error('anchor mismatch'))
 FROM (SELECT station,y,m,dom,omitted,count(*) n,count(distinct p50) p,count(distinct at_one) h
 FROM c WHERE model IN ('Region','Tail','Wide') GROUP BY ALL);
CREATE TABLE s AS WITH combined AS (SELECT * FROM b UNION ALL BY NAME
 SELECT c.* EXCLUDE(input_depth),src.wi FROM c JOIN (FROM b WHERE model='Local') src USING(station,y,m,dom,omitted))
 SELECT *,abs(a-p50) AS ae,abs(a-p50)*f AS ie,energy*f AS w FROM combined JOIN d USING(station,y,m,dom);
SELECT IF(count(*)=538414 AND countif(omitted=0 AND model='MX')=32143,1,error('matching')) FROM s;
CREATE VIEW matched AS FROM s WHERE wi>0 AND omitted=0;
CREATE VIEW panels AS
 SELECT 'all' panel,* FROM matched UNION ALL SELECT 'ge25mm',* FROM matched WHERE depth>=2500
 UNION ALL SELECT 'ge50mm',* FROM matched WHERE depth>=5000
 UNION ALL SELECT 'over100',* FROM matched WHERE depth>10000
 UNION ALL SELECT 'below1',* FROM matched WHERE depth<100
 UNION ALL SELECT '1to10',* FROM matched WHERE depth>=100 AND depth<1000
 UNION ALL SELECT '10to25',* FROM matched WHERE depth>=1000 AND depth<2500
 UNION ALL SELECT 'all_direct',* FROM s WHERE omitted=0 AND model<>'MX'
 UNION ALL SELECT y::VARCHAR,* FROM matched
 UNION ALL SELECT 'heavy_'||y,* FROM matched WHERE depth>=2500;
CREATE MACRO pin(x,p) AS greatest(p*x,(p-1)*x);
COPY (SELECT panel,model,count(*) n,round(avg(ae),6) alpha_mae,round(avg(ie),6) i30_mae,
 round(avg(pin(a-p10,0.1)),6) loss10,round(avg(pin(a-p90,0.9)),6) loss90,round(avg(pin(a-p99,0.99)),6) loss99,
 countif(a>p90) above90,countif(a>p99) above99,
 round(100*(sum(w*expected)/sum(w*a)-1),3) ei_bias_pct,round(avg(w*abs(expected-a)),5) ei_mae,
 round(100*avg(at_one),3) predicted_pct,round(100*avg((a=1)::INT),3) observed_pct,
 round(avg((at_one-(a=1)::INT)^2),6) brier FROM panels GROUP BY panel,model ORDER BY panel,model)
 TO 'metrics.csv' (HEADER);
COPY (WITH z AS (SELECT m.model,m.depth,abs(m.p50-o.p50)*m.f delta
 FROM matched m JOIN s o USING(station,y,m,dom,model) WHERE o.omitted>0 AND o.wi>0)
 SELECT panel,model,count(*) n,round(avg(delta),6) i30_delta,round(quantile_cont(delta,0.95),6) p95_delta
 FROM (SELECT 'all' panel,* FROM z UNION ALL SELECT 'ge25mm',* FROM z WHERE depth>=2500)
 GROUP BY panel,model ORDER BY panel,model) TO 'sensitivity.csv' (HEADER);
COPY (SELECT model,least(9,floor(10*at_one))::INT decile,count(*) n,round(avg(at_one),5) expected_frequency,
 round(avg((a=1)::INT),5) frequency FROM matched GROUP BY model,decile ORDER BY model,decile)
 TO 'reliability.csv' (HEADER);
-- Post-fit check for cancellation of bias across the last depth knot.
COPY (WITH risks AS (SELECT model, CASE WHEN depth<2500 THEN 'under25'
 WHEN depth<5000 THEN '25to50' WHEN depth<=10000 THEN '50to100' ELSE 'over100' END AS band,
 count(*) n,sum(w*a) AS observed,sum(w*expected) AS estimated,avg(ie) AS mae
 FROM matched GROUP BY model,band)
 SELECT model,band,n,round(mae,5) i30_mae,round(100*observed/sum(observed) OVER (PARTITION BY model),3) share_pct,
 round(100*(estimated/observed-1),3) ei_bias_pct,
 round(100*(estimated-observed)/sum(observed) OVER (PARTITION BY model),3) contribution_pp
 FROM risks ORDER BY model,band) TO 'energy.csv' (HEADER);
-- Difference paired losses before averaging so identical forecasts tie exactly.
COPY (WITH per_site AS (
 SELECT panel,station,r.model AS ref,t.model,avg(t.ie-r.ie) mae,avg(t.ae-r.ae) frac,
 avg(pin(t.a-t.p90,0.9)-pin(r.a-r.p90,0.9)) q90,
 avg(pin(t.a-t.p99,0.99)-pin(r.a-r.p99,0.99)) q99
 FROM panels t JOIN panels r USING(panel,station,y,m,dom)
 WHERE panel IN ('all','ge25mm') AND r.model IN ('MX','Local','Region')
 AND t.model IN ('Smooth','Region','Tail','Wide') AND r.model<>t.model
 GROUP BY panel,station,r.model,t.model)
 SELECT panel,ref,model,count(*) n,countif(mae<0) better_i30,countif(frac<0) better_alpha,
 round(median(mae),5) median_i30_change,countif(q90<0) better_p90,countif(q99<0) better_p99
 FROM per_site GROUP BY panel,ref,model ORDER BY panel,ref,model)
 TO 'stations.csv' (HEADER);
