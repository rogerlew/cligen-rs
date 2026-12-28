SET threads=10;
CREATE TEMP TABLE roster AS FROM '@A@/cohorts.csv';
CREATE TEMP TABLE sites AS SELECT station,role,offset_hours FROM '@A@/sites.csv' JOIN '@A@/offsets.csv' USING(station);
CREATE TEMP TABLE expected AS FROM '@S@/private/expected.parquet';
CREATE TEMP TABLE grid AS SELECT station FROM '@S@/base/prism.parquet';
CREATE TEMP TABLE visible AS SELECT station,generate_subscripts(t,1)-1 AS idx,unnest(t) AS t,unnest(rh) AS rh,
unnest(td) AS td,td IS NOT NULL AS supported FROM '@S@/base/channels.parquet' JOIN sites USING(station);
SELECT IF(count(*)=64*26304 AND count(DISTINCT (station,idx))=64*26304 AND
countif(supported)=64*26304,'ok',error('visible axes')) FROM visible;
CREATE TEMP TABLE needed AS FROM visible WHERE t IS NULL OR rh IS NULL OR (supported AND td IS NULL);
SELECT IF(count(*)=70008+69972 AND count(*)=count(DISTINCT (station,element,idx)) AND
bool_and(t IS NULL AND rh IS NULL AND td IS NULL AND (element='relative_humidity' OR supported)),'ok',error('hidden keys'))
FROM expected JOIN needed USING(station,idx);
CREATE TEMP TABLE predictions AS
SELECT string_split(filename,'/')[-2] AS arm, split_part(string_split(filename,'/')[-1],'.',1) AS station,
hour-201632 AS idx,method,t,rh,td,e,vpd,flags
FROM read_parquet('@RUN@/10-1/HV*/*.parquet',filename=true);
CREATE MACRO sat(x) AS (0.6112*exp(17.67*x/(243.5+x)));
SELECT IF(count(*)=12*(SELECT count(*) FROM needed) AND count(t)=count(*) AND count(rh)=count(*) AND count(td)=count(*) AND count(e)=count(*) AND count(vpd)=count(*) AND count(flags)=count(*) AND count(*)=count(DISTINCT (station,idx,method,arm))
AND bool_and(method IN (6,9,10,11,12,13) AND arm IN ('HV13','HV14') AND isfinite(t) AND isfinite(td) AND rh BETWEEN 0 AND 100
AND e>0 AND abs(e-sat(td))<1e-9 AND abs(vpd-greatest(0,sat(t)-e))<1e-9 AND vpd>=0
AND ((flags&96)>0 OR (td<=t AND abs(rh-100*e/sat(t))<=if((flags&6)=0,1,1e-8)))),'ok',error('physical checks')) FROM predictions;
SELECT IF(count(*)=(SELECT count(*) FROM predictions) AND
bool_and((o.t IS NULL OR p.t=o.t) AND (o.rh IS NULL OR p.rh=o.rh) AND (o.td IS NULL OR p.td=o.td)
 AND ((flags&1)>0)=(o.t IS NULL) AND ((flags&2)>0)=(o.rh IS NULL) AND ((flags&4)>0)=(o.td IS NULL)
 AND ((flags&8)>0)=NOT supported),'ok',error('preservation')) FROM predictions p JOIN needed o USING(station,idx);
-- Reconstruct uninterrupted missing runs independently from the Rust
-- router. Never use the gap table, expected keys or block widths here.
CREATE TEMP TABLE runs AS
WITH anchors AS (
 SELECT station,idx,(td IS NOT NULL AND (t IS NULL OR td<=t)) OR
   (t IS NOT NULL AND coalesce(rh>0,false)) AS ok FROM visible
), bounds AS (
 SELECT station,idx,ok,
 max(idx) FILTER(ok) OVER (PARTITION BY station ORDER BY idx ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS l,
 min(idx) FILTER(ok) OVER (PARTITION BY station ORDER BY idx ROWS BETWEEN CURRENT ROW AND UNBOUNDED FOLLOWING) AS r
 FROM anchors
)
SELECT station,idx,l,r,IF(ok,0,r-l-1) AS span,
 least(idx-l,r-idx) AS distance,
 coalesce(NOT ok AND r-l-1 BETWEEN 1 AND 6,false) AS short
FROM bounds JOIN needed USING(station,idx);
CREATE TEMP TABLE routes AS
SELECT station,idx,arm,policy,
 CASE WHEN policy=11 THEN IF(role='test',9,6)
      WHEN arm='HV14' AND station IN (SELECT station FROM grid) THEN 9
      WHEN policy=12 AND short THEN 9 ELSE 6 END AS branch
FROM runs JOIN sites USING(station) CROSS JOIN (VALUES ('HV13'),('HV14')) a(arm)
CROSS JOIN (VALUES (10),(11),(12)) h(policy);
CREATE TEMP TABLE verified AS SELECT station,arm,policy,branch,count(*) AS rows_checked,
 countif((x.t,x.td,x.rh,x.e,x.vpd,x.flags) IS DISTINCT FROM (y.t,y.td,y.rh,y.e,y.vpd,y.flags)) mismatches
FROM predictions x JOIN predictions y USING(station,idx,arm) JOIN routes USING(station,idx,arm)
WHERE x.method=policy AND y.method=branch GROUP BY station,arm,policy,branch;
SELECT IF(count(DISTINCT (station,arm,policy))=384 AND countif(policy=10 AND branch=9)=48 AND countif(policy=11 AND branch=9)=96
AND sum(mismatches)=0 AND sum(rows_checked)=6*(SELECT count(*) FROM needed),'ok',error('routing mismatch')) FROM verified;
-- A missing observation next to an artificial mask may lengthen a run.
SELECT IF(count(*)=70008+69972 AND bool_and(span>0 OR span IS NULL),'ok',error('hidden anchors'))
FROM expected JOIN runs USING(station,idx);
-- Outside stations have identical inputs in both arms. Only include them once.
SELECT IF(count(*)=6*(SELECT count(*) FROM needed JOIN sites USING(station) WHERE role='dev') AND
bool_and((x.t,x.td,x.rh,x.e,x.vpd,x.flags) IS NOT DISTINCT FROM (y.t,y.td,y.rh,y.e,y.vpd,y.flags)),'ok',error('outside mismatch'))
FROM predictions x JOIN predictions y USING(station,idx,method) JOIN sites USING(station)
WHERE x.arm='HV14' AND y.arm='HV13' AND role='dev';
SELECT IF(count(*)=64 AND countif(continental)=48 AND countif(returning_site)=46
 AND bool_and(continental=(role='test') AND (NOT continental OR NOT prior_donor)),
 'ok',error('prior exposure')) FROM sites JOIN roster USING(station);
-- Enumerate the exact dyadic values independently of the cubic Rust formula.
CREATE TEMP TABLE weights AS
SELECT station,idx,arm,span,distance,l,r,
 CASE WHEN arm='HV14' AND station IN (SELECT station FROM grid) THEN 1.
 WHEN span IS NULL OR span=0 THEN 0. WHEN distance<=3 THEN 1.
 WHEN distance=4 THEN 0.84375 WHEN distance=5 THEN 0.5 WHEN distance=6 THEN 0.15625 ELSE 0. END::DOUBLE AS wt
FROM runs CROSS JOIN (VALUES ('HV13'),('HV14')) a(arm);
CREATE TEMP TABLE hybrid AS
SELECT station,arm,wt,count(*) AS rows_checked,
 countif(p.t<>a.t OR p.t<>b.t OR p.flags<>a.flags OR p.flags<>b.flags OR
 abs(p.td-(a.td+wt*(b.td-a.td)))>=1e-9 OR
 (wt=0 AND (p.td,p.rh,p.e,p.vpd) IS DISTINCT FROM (a.td,a.rh,a.e,a.vpd)) OR
 (wt=1 AND (p.td,p.rh,p.e,p.vpd) IS DISTINCT FROM (b.td,b.rh,b.e,b.vpd))) AS mismatches
FROM weights JOIN predictions p USING(station,idx,arm)
JOIN predictions a USING(station,idx,arm) JOIN predictions b USING(station,idx,arm)
WHERE p.method=13 AND a.method=6 AND b.method=9 GROUP BY station,arm,wt;
SELECT IF(count(DISTINCT (station,arm))=128 AND sum(rows_checked)=2*(SELECT count(*) FROM needed)
 AND sum(mismatches)=0,'ok',error('blend mismatch')) FROM hybrid;
COPY (SELECT station,arm,policy,branch::DOUBLE AS branch_or_weight,rows_checked,mismatches FROM verified
 UNION ALL SELECT station,arm,13,wt,rows_checked,mismatches FROM hybrid ORDER BY arm,station,policy,branch_or_weight)
 TO 'routes.csv' (header);
