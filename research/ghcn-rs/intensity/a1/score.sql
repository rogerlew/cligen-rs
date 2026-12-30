.bail on
SET threads=1;
CREATE VIEW d AS SELECT *,peak/depth AS a,depth/50 AS factor
 FROM 'days.parquet' WHERE phase=1 AND NOT ((m=1 AND dom<=2) OR (m=12 AND dom>=30));
CREATE TABLE fits AS SELECT * FROM 'predictions.parquet';
SELECT IF(count(*)=count(distinct (station,y,m,dom,omitted,model)) AND bool_and(
  p10>0 AND p10<=p50 AND p50<=p90 AND p90<=p99 AND p99<=1.000001
  AND expected BETWEEN 0 AND 1 AND at_one BETWEEN 0 AND 1 AND omitted<>y)
  AND countif(omitted=0 AND model<>'MX')=3*(SELECT count(*) FROM d),1,error('invalid fits')) FROM fits;
CREATE TABLE scores AS SELECT *,abs(a-p50) AS ae, factor*ae AS ie, factor*energy AS w
 FROM d JOIN fits USING(station,y,m,dom);
SELECT IF(count(*)=(SELECT count(*) FROM fits) AND bool_and((wi>0)=(n=4))
 AND min(n)>=3,1,error('missing forecast')) FROM (
 SELECT *,count(*) OVER (PARTITION BY station,y,m,dom,omitted) AS n FROM scores);
CREATE TABLE matched AS SELECT * FROM scores WHERE wi>0 AND omitted=0;
CREATE MACRO loss(x,q) AS greatest(q*x,(q-1)*x);
CREATE VIEW panels AS
 SELECT 'all' AS panel,* FROM matched
 UNION ALL SELECT 'wi_le_1',* FROM matched WHERE wi<=1
 UNION ALL SELECT 'below_1mm',* FROM matched WHERE depth<100
 UNION ALL SELECT '1_to_10mm',* FROM matched WHERE depth>=100 AND depth<1000
 UNION ALL SELECT '10_to_25mm',* FROM matched WHERE depth>=1000 AND depth<2500
 UNION ALL SELECT 'ge25mm',* FROM matched WHERE depth>=2500
 UNION ALL SELECT 'ge50mm',* FROM matched WHERE depth>=5000
 UNION ALL SELECT y::VARCHAR,* FROM matched
 UNION ALL SELECT 'direct_only',* FROM scores WHERE wi=0 AND omitted=0;
COPY (SELECT panel,model,count(*) AS n,count(distinct station) AS sites,round(avg(ae),5) AS alpha_mae,
 round(avg(ie),5) AS i30_mae,round(avg(loss(a-p10,0.10)),5) AS loss10,
 round(avg(loss(a-p90,0.90)),5) AS loss90,round(avg(loss(a-p99,0.99)),5) AS loss99,
 round(avg(abs(expected-a)*w),4) AS ei_mae,round(100*(sum(w*expected)/sum(w*a)-1),2) AS ei_bias_pct,
 round(100*avg(at_one),2) AS predicted_one_pct,round(100*avg((a=1)::INT),2) AS observed_one_pct
 FROM panels GROUP BY panel,model ORDER BY panel,model) TO 'metrics.csv' (HEADER);
COPY (WITH sites AS (SELECT panel,station,model,avg(ie) AS err,avg(ae) AS frac
 FROM panels WHERE panel IN ('all','ge25mm','wi_le_1') GROUP BY ALL)
 SELECT panel,s.model,count(*) AS n,countif(s.err<b.err) AS better_i30,
 countif(s.frac<b.frac) AS better_alpha,round(median(s.err-b.err),4) AS median_delta_i30
 FROM sites s JOIN sites b USING(panel,station) WHERE b.model='MX' AND s.model<>'MX'
 GROUP BY panel,s.model ORDER BY panel,s.model) TO 'stations.csv' (HEADER);
COPY (WITH delta AS (SELECT m.model,m.station,m.depth,abs(m.p50-r.p50) AS shift,m.factor
 FROM matched m JOIN scores r USING(station,y,m,dom,model) WHERE r.omitted>0 AND r.wi>0)
 SELECT panel,model,count(*) AS n,round(avg(shift),5) AS alpha_change,
 round(avg(shift*factor),5) AS i30_change,round(quantile_cont(shift*factor,0.95),5) AS i30_change_p95
 FROM (SELECT 'all' AS panel,* FROM delta UNION ALL SELECT 'ge25mm',* FROM delta WHERE depth>=2500)
 GROUP BY panel,model ORDER BY panel,model) TO 'sensitivity.csv' (HEADER);
COPY (WITH bands AS (SELECT *,CASE WHEN depth<100 THEN 0 WHEN depth<500 THEN 1 WHEN depth<1000 THEN 5
 WHEN depth<2500 THEN 10 WHEN depth<5000 THEN 25 ELSE 50 END AS lo FROM d)
 SELECT lo,count(*) AS n,count(distinct station) AS sites,round(quantile_cont(a,0.1),4) AS p10,
 round(median(a),4) AS median,round(quantile_cont(a,0.9),4) AS p90,countif(a=1) AS at_one
 FROM bands GROUP BY lo ORDER BY lo) TO 'daily.csv' (HEADER);
-- Post-fit diagnostics. Distinguish exceedance frequency from quantile loss.
COPY (SELECT panel,model,count(*) AS n,countif(a>p90) AS above90,countif(a>p99) AS above99
 FROM panels WHERE panel IN ('ge25mm','ge50mm','10_to_25mm')
 GROUP BY panel,model ORDER BY panel,model) TO 'exceedances.csv' (HEADER);
COPY (WITH summary AS (
 SELECT station,countif(depth>=100 AND depth<500) AS light,
 countif(depth>=1000 AND depth<2500) AS medium,
 median(a) FILTER(depth>=100 AND depth<500) AS small_p50,
 median(a) FILTER(depth>=1000 AND depth<2500) AS medium_p50
 FROM d GROUP BY station)
 SELECT count(*) AS stations,countif(medium_p50<small_p50) AS lower_in_medium,
 round(median(medium_p50-small_p50),5) AS paired_change
 FROM summary WHERE light>=20 AND medium>=20) TO 'within_site.csv' (HEADER);
