.bail on
SET threads=1;
SET memory_limit='4GB';
CREATE VIEW c AS FROM 'dispersion.parquet';
CREATE VIEW mx AS FROM 'mx.parquet';
CREATE VIEW h AS FROM 'adjusted.parquet';
SELECT IF(count(*)=358650 AND count(distinct(station,y,m,dom,model))=count(*)
 AND countif(model IN ('Region','Native','Uniform','Bounds','Taper','Pulses','Ticks','Gauge','Sparse','Proxy')
 AND expected BETWEEN 1./48 AND 1 AND p01>=1./48)=count(*),1,error('direct forecasts'))
 FROM c JOIN 'queries.parquet' USING(station,y,m,dom);
SELECT IF(count(*)=35865 AND countif(t.p50=b.p50 AND t.at_one=b.at_one)=35865,1,error('taper changed center'))
 FROM c t JOIN c b USING(station,y,m,dom) WHERE t.model='Taper' AND b.model='Bounds';
SELECT IF(count(*)=count(distinct(station,m,depth)) AND min(support)>0,1,error('invalid measured MX')) FROM mx;
SELECT IF(count(*)=count(distinct(station,m,depth)) AND min(support)>0,1,error('invalid adjusted MX')) FROM h;
CREATE VIEW x AS SELECT q.*,s.cohort,s.state,t.warm_train,u.local_days,mx.support,h.support AS hs,
 peak/depth a,depth/50 f,energy*depth/50 w
 FROM 'queries.parquet' q JOIN 'days.parquet' USING(station,y,m,dom,depth)
 JOIN 'sites.csv' s USING(station) JOIN 'calendar.csv' t USING(station)
 JOIN 'support.csv' u USING(station,m) LEFT JOIN mx USING(station,m,depth) LEFT JOIN h USING(station,m,depth);
SELECT IF(count(*)=35865 AND count(distinct(station,y,m,dom))=35865 AND
 countif(cohort<>'alabama' AND support>0)=30504,1,error('denominator drift')) FROM x;
CREATE VIEW combined AS
 SELECT x.*,c.* EXCLUDE(station,y,m,dom) FROM c JOIN x USING(station,y,m,dom)
 UNION ALL BY NAME SELECT x.*,'MX' model,mx.* EXCLUDE(station,m,depth,support,wi,mx30) FROM x JOIN mx USING(station,m,depth)
 UNION ALL BY NAME SELECT x.*,'Fullhart' model,h.* EXCLUDE(station,m,depth,support,wi,mx30) FROM x JOIN h USING(station,m,depth);
CREATE MACRO pin(z,p) AS greatest(p*z,(p-1)*z);
CREATE TABLE scored AS SELECT *,f*abs(a-p50) err,
 f*(pin(a-p01,0.01)+pin(a-p05,0.05)+pin(a-p10,0.10)+pin(a-p25,0.25)+pin(a-p50,0.50)+
 pin(a-p75,0.75)+pin(a-p90,0.90)+pin(a-p95,0.95)+pin(a-p99,0.99))/9 AS loss,
 pin(a-p90,0.90)*f l90,pin(a-p99,0.99)*f l99 FROM combined;
SELECT IF(countif(p01>=0 AND p01<=p05 AND p05<=p10 AND p10<=p25 AND p25<=p50 AND p50<=p75
 AND p75<=p90 AND p90<=p95 AND p95<=p99 AND p99<=1 AND expected BETWEEN 0 AND 1 AND
 at_one BETWEEN 0 AND 1 AND a BETWEEN 1./48 AND 1)=count(*),1,error('distribution')) FROM scored;
CREATE VIEW groupset AS SELECT cohort AS pop,* FROM scored UNION ALL
 SELECT 'national',* FROM scored WHERE cohort<>'alabama';
CREATE VIEW masks AS SELECT 'direct' sample,* FROM groupset WHERE model NOT IN ('MX','Fullhart')
 UNION ALL SELECT 'matched',* FROM groupset WHERE support>0 AND model<>'Fullhart'
 UNION ALL SELECT 'long',* FROM groupset WHERE support>=10 AND model<>'Fullhart'
 UNION ALL SELECT 'practical',* FROM groupset WHERE hs>0 AND support>0 AND model IN ('MX','Fullhart','Bounds','Region','Native')
 UNION ALL SELECT 'fallback',* FROM groupset WHERE local_days=0 AND model NOT IN ('MX','Fullhart')
 UNION ALL SELECT 'local',* FROM groupset WHERE local_days>0 AND model NOT IN ('MX','Fullhart');
CREATE VIEW panels AS SELECT * FROM masks, LATERAL
 (SELECT unnest(['all','y'||y,IF(depth>=2500,'ge25',NULL),IF(depth>=5000,'ge50',NULL),
 IF(depth>10000,'gt100',NULL)]) band) WHERE band IS NOT NULL;
COPY (SELECT pop,sample,band,model,count(*) n,count(distinct station) sites,round(avg(abs(a-p50)),6) alpha_mae,
 round(avg(err),6) mae,round(avg(f*(p50-a)),6) bias,round(avg(loss),6) loss9,round(avg(l90),6) loss90,round(avg(l99),6) loss99,
 round(100*avg((a BETWEEN p10 AND p90)::INT),3) coverage80,round(avg(f*(p90-p10)),5) width80,
 round(100*sum(w*(expected-a))/sum(w*a),3) ei_bias,round(avg(w*abs(expected-a)),5) ei_mae,
 round(100*avg((a=1)::INT),4) pct_one,round(100*avg(at_one),4) estimated_one,
 round(avg((at_one-(a=1)::INT)^2),6) brier,countif(a>p99) above99
 FROM panels GROUP BY ALL ORDER BY pop,sample,band,model) TO 'metrics.csv' (HEADER);
CREATE TABLE means AS SELECT pop,sample,band,model,station,count(*) n,sum(err) e,sum(loss) l
 FROM panels GROUP BY ALL;
COPY (SELECT a.pop,a.sample,a.band,a.model,a.station,a.n,a.e,b.e,a.l,b.l
 FROM means a JOIN means b USING(pop,sample,band,station,n)
 WHERE b.model='Bounds' AND a.model<>'Bounds' ORDER BY a.pop,a.sample,a.band,a.model,a.station) TO 'pairs.csv' (HEADER);
COPY (SELECT c.*,s.gauge,f.class,f.factor,coalesce(a.matched,0) matched,coalesce(a.practical,0) practical,
 coalesce(a.long_n,0) long_n,k.no_local,k.partial_local,k.empty_knots,
 a.region,a.native,a.bounds,a.gauge_mae,a.sparse,a.matched_bounds,a.mx,a.fullhart,a.practical_bounds
 FROM 'calendar.csv' c JOIN 'sites.csv' s USING(station) JOIN 'factors.csv' f USING(station)
 JOIN (SELECT station,sum(no_local) no_local,sum(partial_local) partial_local,sum(empty_knots) empty_knots
 FROM 'support.csv' GROUP BY station) k USING(station)
 LEFT JOIN (SELECT station,countif(model='MX') matched,countif(model='Fullhart' AND support>0) practical,
 countif(model='MX' AND support>=10) long_n,
 round(avg(err) FILTER(model='Region'),6) region,round(avg(err) FILTER(model='Native'),6) native,
 round(avg(err) FILTER(model='Bounds'),6) bounds,round(avg(err) FILTER(model='Gauge'),6) gauge_mae,
 round(avg(err) FILTER(model='Sparse'),6) sparse,round(avg(err) FILTER(model='Bounds' AND support>0),6) matched_bounds,
 round(avg(err) FILTER(model='MX'),6) mx,round(avg(err) FILTER(model='Fullhart' AND support>0),6) fullhart,
 round(avg(err) FILTER(model='Bounds' AND hs>0 AND support>0),6) practical_bounds
 FROM scored GROUP BY station) a USING(station) ORDER BY c.station) TO 'stations.csv' (HEADER);
