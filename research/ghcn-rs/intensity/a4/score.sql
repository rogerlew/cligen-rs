.bail on
SET threads=1;
CREATE VIEW a3 AS FROM 'functions.parquet' WHERE model='Blend' AND omitted=0;
CREATE VIEW mx AS FROM 'baseline.parquet' WHERE model='MX' AND omitted=0;
CREATE VIEW c AS FROM 'dispersion.parquet';
CREATE VIEW d AS SELECT *,peak/depth AS a,depth/50 AS f FROM 'days.parquet' WHERE phase=1;
SELECT IF(count(*)=204336 AND count(distinct (station,y,m,dom,c.model))=204336
 AND countif(c.model IN ('Blend','Taper','Fraction','Rate','Odds','Both')
 AND c.p50=a3.p50 AND c.at_one=a3.at_one AND c.p01>=1./48 AND c.p01<=c.p05
 AND c.p05<=c.p10 AND c.p10<=c.p25 AND c.p25<=c.p50 AND c.p50<=c.p75
 AND c.p75<=c.p90 AND c.p90<=c.p95 AND c.p95<=c.p99 AND c.p99<=1
 AND c.expected BETWEEN 1./48 AND 1 AND ((c.p90=1)=(c.at_one>=0.1)) AND ((c.p99=1)=(c.at_one>=0.01))
 AND (c.model<>'Blend' AND depth>2500 OR
 (c.p10=a3.p10 AND c.p90=a3.p90 AND c.p99=a3.p99 AND c.expected=a3.expected)))=204336,
 1,error('shape or A3 parity')) FROM c JOIN a3 USING(station,y,m,dom) JOIN d USING(station,y,m,dom);
CREATE MACRO pin(x,p) AS greatest(p*x,(p-1)*x);
CREATE TABLE scored AS SELECT c.*,depth,a,f,energy*f w,mx.wi IS NOT NULL AS matched,
 f*(pin(a-p01,0.01)+pin(a-p05,0.05)+pin(a-c.p10,0.10)+pin(a-p25,0.25)+pin(a-c.p50,0.50)+
 pin(a-p75,0.75)+pin(a-c.p90,0.90)+pin(a-p95,0.95)+pin(a-c.p99,0.99))/9 AS loss,
 pin(a-c.p90,0.90)*f l90,pin(a-c.p99,0.99)*f l99,abs(c.expected-a)*w AS ei_mae
 FROM c JOIN d USING(station,y,m,dom) LEFT JOIN (SELECT station,y,m,dom,wi FROM mx) mx USING(station,y,m,dom);
SELECT IF(count(*)=32143*6 AND countif(depth>10000)=92*6,1,error('coverage')) FROM scored WHERE matched;
CREATE VIEW m AS FROM scored WHERE matched;
CREATE VIEW panels AS SELECT 'all' panel,* FROM m
 UNION ALL SELECT 'direct',* FROM scored
 UNION ALL SELECT 'ge25mm',* FROM m WHERE depth>=2500
 UNION ALL SELECT 'ge50mm',* FROM m WHERE depth>=5000
 UNION ALL SELECT 'over100',* FROM m WHERE depth>10000
 UNION ALL SELECT '25to50',* FROM m WHERE depth>=2500 AND depth<5000
 UNION ALL SELECT '50to100',* FROM m WHERE depth>=5000 AND depth<=10000
 UNION ALL SELECT 'heavy_'||y,* FROM m WHERE depth>=2500
 UNION ALL SELECT 'deep_'||y,* FROM m WHERE depth>10000;
COPY (SELECT panel,model,count(*) n,count(distinct station) sites,round(avg(loss),6) loss9,
 round(avg(l90),6) loss90,round(avg(l99),6) loss99,countif(a<p10) below10,
 countif(a>p90) above90,countif(a>p99) above99,round(100*avg((a BETWEEN p10 AND p90)::INT),3) coverage80_pct,
 round(avg(p90-p10),5) width80_alpha,round(avg(f*(p90-p10)),5) width80_rate,
 round(100*sum(w*(expected-a))/sum(w*a),3) ei_bias_pct,round(avg(ei_mae),5) ei_mae
 FROM panels GROUP BY panel,model ORDER BY panel,model) TO 'metrics.csv' (HEADER);
COPY (WITH per_site AS (SELECT panel,station,t.model,avg(t.loss-b.loss) AS change9,
 avg(t.l90-b.l90) AS change90,avg(t.l99-b.l99) AS change99,avg(t.ei_mae-b.ei_mae) AS change_energy
 FROM panels t JOIN panels b USING(panel,station,y,m,dom)
 WHERE panel IN ('ge25mm','ge50mm','over100') AND t.model<>'Blend' AND b.model='Blend' GROUP BY ALL)
 SELECT panel,model,count(*) AS n,countif(change9 < -1e-12) AS wins,countif(abs(change9)<=1e-12) AS ties,
 round(median(change9),6) AS median_change,countif(change90 < -1e-12) wins90,countif(change99 < -1e-12) wins99,
 countif(change_energy < -1e-12) energy_wins FROM per_site GROUP BY panel,model ORDER BY panel,model)
 TO 'stations.csv' (HEADER);
-- Measured fractions and cross-fitted errors. These percentiles pool stations.
COPY (WITH errors AS (SELECT *,CASE WHEN depth<2500 THEN '10to25' WHEN depth<5000 THEN '25to50'
 WHEN depth<=10000 THEN '50to100' ELSE 'over100' END band FROM m WHERE model='Blend' AND depth>=1000)
 SELECT band,count(*) n,count(distinct station) sites,round(median(a),5) observed_p50,
 round(quantile_cont(a,0.9)-quantile_cont(a,0.1),5) width80_alpha,
 round(quantile_cont(a-p50,0.9)-quantile_cont(a-p50,0.1),5) residual_width80_alpha,
 round(quantile_cont(f*(a-p50),0.9)-quantile_cont(f*(a-p50),0.1),5) residual_width80_rate,
 round(quantile_cont(a-p50,0.1),5) lower_error,round(quantile_cont(a-p50,0.9),5) upper_error
 FROM errors GROUP BY band ORDER BY min(depth)) TO 'spread.csv' (HEADER);
