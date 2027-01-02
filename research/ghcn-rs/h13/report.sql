-- Post-lock display correction. Rank the published nine-decimal
-- station errors so summation order cannot turn identical paths into wins.
SET threads=1;
CREATE TEMP TABLE ranks AS
SELECT cohort,metric,zone,x.method,count(*) sites,sum(n) pairs,
 countif(x.mae<y.mae) wins,countif(x.mae=y.mae) ties
FROM 'changes.csv' x JOIN 'changes.csv' y USING(cohort,metric,zone,station,n)
WHERE y.method=12 GROUP BY ALL;
CREATE TEMP TABLE report AS
SELECT c.* REPLACE (wins AS wins_vs_h12,ties AS ties_vs_h12)
FROM 'continuity.csv' c JOIN ranks USING(cohort,metric,zone,method,sites,pairs);
-- On transitions, H12 always uses H6. H10 uses H6 throughout these arms.
SELECT IF(count(*)=96 AND count(DISTINCT (cohort,metric,zone,method))=96
 AND bool_and(CASE WHEN method=12 OR (method IN (6,10) AND zone='transition')
 THEN ties_vs_h12=sites ELSE true END),'ok',error('transition ranks')) FROM report;
COPY (FROM report ORDER BY cohort,metric,zone,method) TO 'continuity-report.csv' (header);
