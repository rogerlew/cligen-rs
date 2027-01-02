.bail on
SET threads=1;
CREATE VIEW d AS SELECT t.*,peak/depth AS a,depth/50 AS f,energy*depth/50 AS w,dev=0 AS extra
 FROM 'targets.parquet' t JOIN 'days.parquet' USING(station,y,m,dom,depth) JOIN 'roles.csv' USING(station);
CREATE VIEW c AS FROM 'dispersion.parquet';
CREATE VIEW mx AS FROM 'mx.parquet';
SELECT IF(count(*)=3*(SELECT count(*) FROM d) AND count(distinct(station,y,m,dom,model))=count(*)
 AND countif(model IN ('Blend','Both','Taper') AND expected BETWEEN 1./48 AND 1 AND p01>=1./48)=count(*),
 1,error('incomplete forecasts')) FROM c JOIN d USING(station,y,m,dom);
SELECT IF(max(difference)=0 AND max(atom)=0,1,error('median or endpoint changed')) FROM
 (SELECT max(p50)-min(p50) AS difference,max(at_one)-min(at_one) AS atom FROM c GROUP BY station,y,m,dom);
SELECT IF(count(*)=count(distinct(station,m,depth)) AND min(support)>0,1,error('MX keys')) FROM mx;
CREATE VIEW eval AS
 SELECT d.*,support,'MX' AS model,mx.* EXCLUDE(station,m,depth,support,wi,mx30) FROM d JOIN mx USING(station,m,depth)
 UNION ALL BY NAME SELECT d.*,support,c.* EXCLUDE(station,y,m,dom,at_one)
 FROM c JOIN d USING(station,y,m,dom) JOIN mx USING(station,m,depth);
CREATE MACRO pin(x,p) AS greatest(p*x,(p-1)*x);
CREATE TABLE scored AS SELECT *,f*abs(a-p50) rate_err,
 f*(pin(a-p01,0.01)+pin(a-p05,0.05)+pin(a-p10,0.10)+pin(a-p25,0.25)+pin(a-p50,0.50)+
 pin(a-p75,0.75)+pin(a-p90,0.90)+pin(a-p95,0.95)+pin(a-p99,0.99))/9 AS loss,
 pin(a-p90,0.90)*f l90,pin(a-p99,0.99)*f l99 FROM eval;
SELECT IF(count(*)=4*count(distinct(station,y,m,dom)) AND countif(0<=p01 AND p01<=p05
 AND p05<=p10 AND p10<=p25 AND p25<=p50 AND p50<=p75 AND p75<=p90 AND p90<=p95 AND p95<=p99
 AND p99<=1 AND expected BETWEEN 0 AND 1)=count(*),1,error('invalid distribution')) FROM scored;
CREATE VIEW panels AS SELECT 'all' panel,* FROM scored
 UNION ALL SELECT 'long',* FROM scored WHERE support>=10
 UNION ALL SELECT 'outside',* FROM scored WHERE extra
 UNION ALL SELECT 'ge25mm',* FROM scored WHERE depth>=2500
 UNION ALL SELECT 'ge50mm',* FROM scored WHERE depth>=5000
 UNION ALL SELECT 'long50',* FROM scored WHERE support>=10 AND depth>=5000
 UNION ALL SELECT 'over100',* FROM scored WHERE depth>10000
 UNION ALL SELECT 'year'||y,* FROM scored
 UNION ALL SELECT 'deep'||y,* FROM scored WHERE depth>10000
 UNION ALL SELECT CASE WHEN depth<100 THEN 'b1' WHEN depth<500 THEN 'b2' WHEN depth<1000 THEN 'b3'
 WHEN depth<2500 THEN 'b4' WHEN depth<5000 THEN 'b5' WHEN depth<=10000 THEN 'b6' ELSE 'b7' END,* FROM scored;
COPY (SELECT panel,model,count(*) n,count(distinct station) sites,round(median(a),6) obs,
 round(avg(abs(a-p50)),6) alpha_mae,round(avg(rate_err),6) mae,round(avg(loss),6) loss9,
 round(avg(l90),6) loss90,round(avg(l99),6) loss99,countif(a<p10) below10,
 countif(a>p90) above90,countif(a>p99) above99,round(100*avg((a BETWEEN p10 AND p90)::INT),3) coverage80,
 round(avg(f*(p90-p10)),5) width80,round(100*sum(w*(expected-a))/sum(w*a),3) ei_bias,
 round(avg(w*abs(expected-a)),5) ei_mae,round(avg(f*a),5) observed_rate,round(avg(f*expected),5) predicted_rate
 FROM panels GROUP BY panel,model ORDER BY panel,model) TO 'metrics.csv' (HEADER);
CREATE TABLE per_site AS SELECT panel,station,count(*) n,avg(rate_err) FILTER(model='MX') mx_mae,
 avg(rate_err) FILTER(model='Both') both_mae,avg(loss) FILTER(model='MX') mx_loss,
 avg(loss) FILTER(model='Both') both_loss FROM panels WHERE model IN ('MX','Both') GROUP BY ALL;
COPY (SELECT panel,count(*) AS sites,countif(both_mae<mx_mae) wins,countif(both_mae=mx_mae) ties,
 countif(both_loss<mx_loss) wins9,round(median(both_mae-mx_mae),6) median_change,
 round(avg(mx_mae),6) mx_macro,round(avg(both_mae),6) both_macro FROM per_site GROUP BY panel ORDER BY panel)
 TO 'wins.csv' (HEADER);
COPY (WITH eligible AS (SELECT station,count(*) AS days FROM d GROUP BY station)
 SELECT u.station,u.state,n.location||' '||n.vector AS gauge,u.lat,u.lon,dev=0 AS extra,coalesce(days,0) eligible,
 coalesce(p.n//2,0) AS matched,round(mx_mae,6) mx,round(both_mae,6) both_mae,
 round(mx_loss,6) mx_loss,round(both_loss,6) both_loss FROM 'us.csv' u
 JOIN read_csv('names.tsv',all_varchar=true,delim='\t') n ON u.station='US'||n.wban AND u.network=n.network
 JOIN 'roles.csv' r ON r.station=u.station LEFT JOIN eligible e ON e.station=u.station
 LEFT JOIN per_site p ON p.station=u.station AND panel='all' WHERE u.network='USCRN'
 ORDER BY u.station) TO 'stations.csv' (HEADER);
-- Post-score sensitivity. wi is a shape input, not a sampled proportion.
COPY (SELECT model,count(*) AS days,countif(wi>1) AS high_wi,
 round(avg(rate_err) FILTER(wi<=1),6) AS mae_le1,round(avg(loss) FILTER(wi<=1),6) AS loss_le1
 FROM scored JOIN mx USING(station,m,depth) WHERE model IN ('MX','Both') GROUP BY model ORDER BY model)
 TO 'sensitivity.csv' (HEADER);
