.bail on
SET threads=1;
CREATE VIEW c AS FROM 'dispersion.parquet';
CREATE VIEW d AS SELECT t.*,peak/depth AS a,depth/50 AS f,energy*depth/50 AS w,grp
 FROM 'queries.parquet' t JOIN 'development.parquet' USING(station,y,m,dom,depth)
 JOIN 'sites.csv' USING(station);
SELECT IF(count(*)=34056*11 AND count(distinct(station,y,m,dom,model))=count(*)
 AND countif(model IN ('Region','Native','Uniform','Bounds','Pulses','Blurred','Thin20','Thin80','Ticks','Gauge','Sparse')
 AND expected BETWEEN 1./48 AND 1 AND at_one BETWEEN 0 AND 1 AND p01>=1./48 AND p01<=p05
 AND p05<=p10 AND p10<=p25 AND p25<=p50 AND p50<=p75 AND p75<=p90 AND p90<=p95 AND p95<=p99
 AND p99<=1)=count(*),1,error('invalid forecasts')) FROM c JOIN d USING(station,y,m,dom);
CREATE MACRO pin(x,p) AS greatest(p*x,(p-1)*x);
CREATE TABLE scored AS SELECT *,f*abs(a-p50) rate_err,
 f*(pin(a-p01,0.01)+pin(a-p05,0.05)+pin(a-p10,0.10)+pin(a-p25,0.25)+pin(a-p50,0.50)+
 pin(a-p75,0.75)+pin(a-p90,0.90)+pin(a-p95,0.95)+pin(a-p99,0.99))/9 AS loss,
 pin(a-p90,0.90)*f l90,pin(a-p99,0.99)*f l99 FROM c JOIN d USING(station,y,m,dom);
CREATE VIEW panels AS SELECT 'all' panel,* FROM scored
 UNION ALL SELECT 'ge25mm',* FROM scored WHERE depth>=2500
 UNION ALL SELECT 'ge50mm',* FROM scored WHERE depth>=5000
 UNION ALL SELECT 'over100',* FROM scored WHERE depth>10000
 UNION ALL SELECT 'year'||y,* FROM scored
 UNION ALL SELECT 'heavy'||y,* FROM scored WHERE depth>=2500
 UNION ALL SELECT 'group'||grp,* FROM scored
 UNION ALL SELECT CASE WHEN depth<100 THEN 'lt1' WHEN depth<2500 THEN '1to25' ELSE '25to50' END,* FROM scored WHERE depth<5000;
COPY (SELECT panel,model,count(*) n,count(distinct station) sites,round(avg(abs(a-p50)),6) alpha_mae,
 round(avg(rate_err),6) mae,round(avg(f*(p50-a)),6) median_bias,round(avg(loss),6) loss9,
 round(avg(l90),6) loss90,round(avg(l99),6) loss99,round(100*avg((a BETWEEN p10 AND p90)::INT),3) coverage80,
 round(avg(f*(p90-p10)),5) width80,round(100*sum(w*(expected-a))/sum(w*a),3) ei_bias,
 round(avg(w*abs(expected-a)),5) ei_mae,round(100*avg((a=1)::INT),4) pct_one,round(100*avg(at_one),4) estimated_one,
 round(avg((at_one-(a=1)::INT)^2),6) brier FROM panels GROUP BY panel,model ORDER BY panel,model) TO 'metrics.csv' (HEADER);
CREATE TABLE per_site AS SELECT panel,station,model,count(*) n,avg(rate_err) mae,avg(loss) loss9
 FROM panels GROUP BY ALL;
COPY (SELECT a.panel,a.model,b.model ref,count(*) sites,countif(a.mae<b.mae-1e-10) wins,
 countif(abs(a.mae-b.mae)<=1e-10) ties,countif(a.loss9<b.loss9-1e-10) wins9,round(median(a.mae-b.mae),6) median_change,
 round(avg(a.mae),6) macro_mae,round(avg(a.loss9),6) macro_loss9 FROM per_site a JOIN per_site b USING(panel,station)
 WHERE b.model IN ('Region','Native','Pulses') AND a.model<>b.model AND a.panel IN ('all','ge25mm','ge50mm','over100')
 GROUP BY a.panel,a.model,b.model ORDER BY a.panel,a.model,b.model) TO 'wins.csv' (HEADER);
COPY (SELECT station,model,n,round(mae,6) mae,round(loss9,6) loss9 FROM per_site WHERE panel='all'
 ORDER BY station,model) TO 'stations.csv' (HEADER);
