.bail on
SET threads=1;
CREATE TABLE c AS FROM 'functions.parquet';
CREATE VIEW r AS SELECT * FROM 'region.parquet' WHERE model='Region';
CREATE VIEW b AS SELECT * FROM 'baseline.parquet' WHERE model='Local';
CREATE VIEW d AS SELECT *,peak/depth AS a,depth/50 AS f FROM 'days.parquet' WHERE phase=1;
-- Replay the original Region controls exactly. Check every candidate against them.
SELECT IF(count(*)=476784 AND count(distinct (station,y,m,dom,omitted,c.model))=476784
 AND countif(c.input_depth=depth AND y<>omitted AND c.at_one=r.at_one
 AND c.model IN ('Region','Power','Hill','Saturation','Spline','Extension','Blend')
 AND c.p10>=1./48 AND c.p10<=c.p50 AND c.p50<=c.p90 AND c.p90<=c.p99 AND c.p99<=1
 AND c.expected BETWEEN 1./48 AND 1 AND (c.p50=1)=(r.at_one>=0.5)
 AND (NOT (c.model='Region' OR (c.model='Blend' AND depth<=4500) OR (c.model='Extension' AND depth<=10000)) OR
 (c.p10=r.p10 AND c.p50=r.p50 AND c.p90=r.p90 AND c.p99=r.p99 AND c.expected=r.expected)))=476784,
 1,error('forecast shape or A2 parity')) FROM c JOIN r USING(station,y,m,dom,omitted) JOIN d USING(station,y,m,dom);
CREATE TABLE fits AS SELECT c.*,b.wi,d.depth,d.a,d.f,d.f*d.energy AS w,
 abs(a-c.p50) AS ae,abs(a-c.p50)*f AS ie
 FROM c JOIN b USING(station,y,m,dom,omitted) JOIN d USING(station,y,m,dom);
CREATE VIEW matched AS FROM fits WHERE wi>0 AND omitted=0;
SELECT IF(count(*)=32143*7 AND countif(depth>10000)=92*7,1,error('coverage')) FROM matched;
CREATE MACRO pin(x,p) AS greatest(p*x,(p-1)*x);
CREATE VIEW panels AS
 SELECT 'all' panel,* FROM matched UNION ALL SELECT 'ge25mm',* FROM matched WHERE depth>=2500
 UNION ALL SELECT 'ge50mm',* FROM matched WHERE depth>=5000
 UNION ALL SELECT 'over100',* FROM matched WHERE depth>10000
 UNION ALL SELECT 'under1',* FROM matched WHERE depth<100
 UNION ALL SELECT '1to10',* FROM matched WHERE depth>=100 AND depth<1000
 UNION ALL SELECT '10to25',* FROM matched WHERE depth>=1000 AND depth<2500
 UNION ALL SELECT '25to50',* FROM matched WHERE depth>=2500 AND depth<5000
 UNION ALL SELECT '50to100',* FROM matched WHERE depth>=5000 AND depth<=10000
 UNION ALL SELECT 'full',* FROM fits WHERE omitted=0
 UNION ALL SELECT y::VARCHAR,* FROM matched
 UNION ALL SELECT 'heavy_'||y,* FROM matched WHERE depth>=2500
 UNION ALL SELECT 'deep_'||y,* FROM matched WHERE depth>10000;
COPY (SELECT panel,model,count(*) n,count(distinct station) sites,
 round(avg(ae),6) alpha_mae,round(avg(ie),6) i30_mae,round(avg((p50-a)*f),5) median_rate_signed_error,
 round(avg(pin(a-p10,0.1)),6) loss10,round(avg(pin(a-p90,0.9)),6) loss90,round(avg(pin(a-p99,0.99)),6) loss99,
 countif(a>p90) above90,countif(a>p99) above99,
 round(100*(sum(w*expected)/sum(w*a)-1),3) ei_bias_pct,round(avg(w*abs(expected-a)),5) ei_mae
 FROM panels GROUP BY panel,model ORDER BY panel,model)
 TO 'metrics.csv' (HEADER);
COPY (WITH z AS (SELECT m.model,m.depth,abs(m.p50-o.p50)*m.f delta
 FROM matched m JOIN fits o USING(station,y,m,dom,model) WHERE o.omitted>0 AND o.wi>0)
 SELECT panel,model,count(*) n,round(avg(delta),6) i30_delta,round(quantile_cont(delta,0.95),6) p95_delta
 FROM (SELECT 'all' panel,* FROM z UNION ALL SELECT 'ge25mm',* FROM z WHERE depth>=2500
 UNION ALL SELECT 'over100',* FROM z WHERE depth>10000)
 GROUP BY panel,model ORDER BY panel,model) TO 'sensitivity.csv' (HEADER);
COPY (WITH per_site AS (
 SELECT panel,station,t.model,avg(t.ie-r.ie) mae,avg(t.ae-r.ae) frac,
 avg(pin(t.a-t.p90,0.9)-pin(r.a-r.p90,0.9)) q90,
 avg(pin(t.a-t.p99,0.99)-pin(r.a-r.p99,0.99)) q99
 FROM panels t JOIN panels r USING(panel,station,y,m,dom)
 WHERE panel IN ('all','ge25mm','over100') AND r.model='Region' AND t.model<>r.model
 GROUP BY panel,station,t.model)
 SELECT panel,model,count(*) n,countif(mae<0) better_i30,countif(mae=0) tied_i30,countif(frac<0) better_alpha,
 round(median(mae),5) median_i30_change,countif(q90<0) better_p90,countif(q99<0) better_p99
 FROM per_site GROUP BY panel,model ORDER BY panel,model)
 TO 'stations.csv' (HEADER);
SELECT IF(count(*)>0 AND countif(x.p50=y.p50 AND x.expected=y.expected AND x.p99=y.p99)=count(*),
 1,error('blend tail')) FROM c x JOIN c y USING(station,y,m,dom,omitted)
 WHERE x.model='Blend' AND y.model='Saturation' AND x.input_depth>=10000;
-- Separate energy-weighted median displacement from the mean-minus-median term.
COPY (SELECT panel,model,count(*) n,round(100*sum(w*(p50-a))/sum(w*a),3) AS median_component_pp,
 round(100*sum(w*(expected-p50))/sum(w*a),3) AS spread_component_pp,
 round(100*sum(w*(expected-a))/sum(w*a),3) AS total_pct
 FROM panels WHERE panel IN ('all','25to50','50to100','over100')
 GROUP BY panel,model ORDER BY panel,model) TO 'energy.csv' (HEADER);
