.bail on
SET memory_limit='5GB';
SET threads=1;
CREATE VIEW sites AS FROM 'crosswalk.csv';
CREATE TABLE measured AS
 WITH m AS (SELECT v.*,s.cohort,d.depth/100 p,d.peak/50 obs,d.energy e,d.peak=d.depth endpoint
 FROM 'matched.parquet' v JOIN 'days.parquet' d USING(station,y,m,dom) JOIN sites s USING(station)
 WHERE d.phase=1)
 SELECT *,obs*e ei,abs(i50-obs) ie,abs(e50-e) ee,abs(ei50-obs*e) eie FROM m;
SELECT IF(count(*)=35442*3 AND count(distinct(station,y,m,dom,model))=count(*) AND max(residual)<1e-8
 AND countif(i50>0 AND e50>0 AND i99<=2*p+1e-8 AND rel BETWEEN 0 AND 1 AND dm>0 AND dm<=24)=count(*),1,error('matched')) FROM measured;
CREATE VIEW mgroup AS FROM measured UNION ALL SELECT * REPLACE('national' AS cohort) FROM measured WHERE cohort!='alabama';
CREATE TABLE panels AS SELECT * FROM mgroup,LATERAL (VALUES
 ('all',true),('tiny',p<1),('ge25',p>=25),('ge50',p>=50),('gt100',p>100),('multi',multi=1),
 ('omit23',y!=2023),('omit24',y!=2024),('omit25',y!=2025),('noSitka',station!='US25379')) b(band,keep) WHERE keep;
CREATE MACRO bias(x,z) AS round(100*(sum(x)/sum(z)-1),5);
CREATE MACRO av(x) AS round(avg(x),6);
COPY (SELECT cohort,band,model,count(*) n,count(distinct station) sites,av(p) depth,av(obs) obs_i,av(im) pred_i,
 av(ie) mae,bias(im,obs) i_bias,av(greatest(.90*(obs-i90),-.10*(obs-i90))) loss90,
 av(greatest(.99*(obs-i99),-.01*(obs-i99))) loss99,av(e) obs_e,av(em) pred_e,av(ee) energy_mae,bias(em,e) e_bias,
 av(ei) obs_ei,av(eim) pred_ei,av(eie) ei_mae,bias(eim,ei) ei_bias,
 av(span_h) obs_span,av(wet_h) wet,av(dm) dur,av(abs(d50-span_h)) dur_mae,av(rel) obs_t,av(tm) rel_t,av(abs(tm-rel)) timing_mae,
 av(100*endpoint::INT) obs_one,av(100*one) pred_one,av(if(model='Bounds',100*limited,NULL)) limited,av(instant) peak,av(cm) continuous,
 av(cm-im) grid_loss,max(residual) max_residual FROM panels GROUP BY ALL ORDER BY ALL) TO 'matched.csv' (HEADER);
CREATE TABLE per_site AS SELECT cohort,band,model,station,count(*) n,sum(ie) i,sum(eie) ei
 FROM panels GROUP BY ALL;
COPY (SELECT a.cohort,'matched' AS sample,a.band,a.model,a.station,a.n,a.i,b.i,a.ei,b.ei FROM per_site a JOIN per_site b
 USING(cohort,band,station,n) WHERE b.model='Bounds' AND a.model!='Bounds' ORDER BY ALL) TO 'pairs.csv' (HEADER);
COPY (SELECT station,model,count(*) n,av(ie) mae,av(eie) ei_mae,bias(eim,ei) ei_bias,av(span_h) obs_span,av(dm) duration,av(wet_h) wet,
 av(100*endpoint::INT) obs_one,av(100*one) estimated_one,av(rel) obs_t,av(tm) rel_t
 FROM measured GROUP BY ALL ORDER BY ALL) TO 'gauges.csv' (HEADER);
CREATE TABLE qc AS FROM read_csv('qc.tmp',header=false,columns={'station':'VARCHAR','rep':'INT','y':'INT','m':'INT','parameter':'INT'});
CREATE TABLE g AS SELECT r.*,s.cohort,q.station IS NOT NULL flagged FROM 'generated.parquet' r JOIN sites s USING(station)
 LEFT JOIN (SELECT DISTINCT station,rep,y,m FROM qc) q USING(station,rep,y,m);
SELECT IF(count(*)=3049775 AND count(distinct(station,rep,y,m,dom))=count(*) AND countif(y<=2030)=910597 AND
 max(residual)<1e-8 AND countif(p>0 AND bd BETWEEN .5-1e-8 AND 24 AND bi>0 AND li>0 AND bi<=bc+1e-8
 AND li<=lc+1e-8 AND be>0 AND le>0 AND t BETWEEN 0 AND 1 AND bp<=154.941)=count(*),1,error('generated')) FROM g;
SELECT IF(count(*)=852 AND sum(abs(n-warm))=0,1,error('daily counts')) FROM (SELECT station,rep,years,count(*) n
 FROM g CROSS JOIN (VALUES(30),(100)) h(years) WHERE y<=2000+years GROUP BY ALL) JOIN 'runs.csv' USING(station,rep,years);
CREATE TABLE annual AS
 WITH sums AS (SELECT station,rep,y,count(*) wet,sum(p) depth,
 max(li) lmax,max(bi) bmax,sum(le) le,sum(be) be,sum(li*le) lei,sum(bi*be) bei,
 sum(ld) ld,sum(bd) bd,sum(t) timing,countif(flagged) flagged FROM g GROUP BY ALL)
 SELECT station,cohort,rep,y,coalesce(wet,0) n,coalesce(depth,0) depth,coalesce(lmax,0) lmax,coalesce(bmax,0) bmax,
 coalesce(le,0) le,coalesce(be,0) be,coalesce(lei,0) lei,coalesce(bei,0) bei,coalesce(ld,0) ld,coalesce(bd,0) bd,
 coalesce(timing,0) timing,coalesce(flagged,0) flagged
 FROM sites CROSS JOIN range(3) r(rep) CROSS JOIN range(2001,2101) z(y) LEFT JOIN sums USING(station,rep,y) WHERE ghcn IS NOT NULL;
SELECT IF(count(*)=42600 AND sum(n)=3049775,1,error('annual')) FROM annual;
CREATE VIEW horizons AS FROM annual CROSS JOIN (VALUES (30),(100)) h(years) WHERE y<=2000+years;
COPY (SELECT station,years,count(*) ny,sum(n) AS days,av(depth) depth,av(lmax) lmax,av(bmax) bmax,av(le) le,av(be) be,av(lei) lei,av(bei) bei,
 round(sum(ld)/sum(n),5) ld,round(sum(bd)/sum(n),5) bd,bias(bei,lei) change,sum(flagged) flagged
 FROM horizons GROUP BY ALL ORDER BY ALL) TO 'station_runs.csv' (HEADER);
CREATE VIEW series AS FROM horizons UNION ALL SELECT * REPLACE('national' AS cohort) FROM horizons WHERE cohort!='alabama';
COPY (SELECT cohort,years,coalesce(rep,-1) stream,count(*) ny,countif(n=0) zero,sum(n) AS days,av(depth) depth,av(lmax) lmax,av(bmax) bmax,
 round(quantile_cont(lmax,.95),5) lp95,round(quantile_cont(bmax,.95),5) bp95,max(lmax) extreme_l,max(bmax) extreme_b,
 av(le) le,av(be) be,av(lei) lei,av(bei) bei,bias(bei,lei) change,round(sum(ld)/sum(n),5) ld,round(sum(bd)/sum(n),5) bd,
 round(sum(timing)/sum(n),5) timing,sum(flagged) flagged FROM series GROUP BY GROUPING SETS ((cohort,years,rep),(cohort,years))
 ORDER BY ALL) TO 'annual.csv' (HEADER);
CREATE VIEW ggroup AS FROM g UNION ALL SELECT * REPLACE('national' AS cohort) FROM g WHERE cohort!='alabama';
COPY (SELECT cohort,years,band,count(*) n,av(p) depth,av(ld) ld,av(bd) bd,av(t) timing,av(lp) lp,av(bp) bp,av(lc) lc,av(bc) bc,
 av(2*p*a) target,av(li) li,av(bi) bi,av(le) le,av(be) be,av(le*li) lei,av(be*bi) bei,bias(be*bi,le*li) change,
 av(100*(ld<=.5)::INT) lone,av(100*(bd<=.5)::INT) bone,av(100*(a=1)::INT) target_one,
 sum(long_d) at24,sum(cap) limited,sum(floor_r) floored,countif(abs(bc-2*p*a)>1e-8) missed,
 countif(p<.1) below,countif(p>100) above,max(abs(bc-2*p*a)) worst,max(residual) max_residual
 FROM ggroup CROSS JOIN (VALUES (30),(100)) h(years),LATERAL (VALUES ('all',true),('tiny',p<1),('ge25',p>=25),
 ('ge50',p>=50),('gt100',p>100),('clean',NOT flagged)) b(band,keep) WHERE keep AND y<=2000+years GROUP BY ALL ORDER BY ALL) TO 'storms.csv' (HEADER);
COPY (SELECT years,parameter,count(*) batches,count(distinct station) gauges FROM qc CROSS JOIN (VALUES(30),(100)) h(years)
 WHERE y<=2000+years GROUP BY ALL ORDER BY ALL) TO 'qc.csv' (HEADER);
-- Trajectories and paired full-run examples. Select on daily amount alone.
COPY (SELECT station,rep,y,n,round(depth,4) rain,round(lmax,4) lmax,round(bmax,4) bmax,
 round(le,4) le,round(be,4) be,round(lei,4) lei,round(bei,4) bei FROM annual
 WHERE station IN ('US03047','US03055','US63831','US04237') ORDER BY station,rep,y) TO 'traces.csv' (HEADER);
COPY (SELECT station,rep,y,m,dom,goal,p,t,a,ld,lr,lc,li,le,lp,bd,br,bc,bi,be,bp,cap,flagged
 FROM g CROSS JOIN (VALUES(1),(5),(10),(25),(50),(100)) d(goal)
 WHERE station IN ('US03047','US03055','US63831','US04237')
 QUALIFY row_number() OVER (PARTITION BY station,goal ORDER BY abs(p-goal),rep,y,m,dom)<=12
 ORDER BY station,goal,abs(p-goal),rep,y,m,dom) TO 'examples.csv' (HEADER);
COPY (SELECT cohort,years,count(*) stations,countif(bei<lei) lower_ei,countif(bmax<lmax) lower_max,
 round(min(change),4) smallest,round(median(change),4) middle,round(max(change),4) largest
 FROM 'station_runs.csv' JOIN sites USING(station) GROUP BY ALL ORDER BY ALL) TO 'variation.csv' (HEADER);
