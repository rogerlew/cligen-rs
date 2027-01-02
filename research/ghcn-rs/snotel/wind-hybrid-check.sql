SELECT if(getvariable('cohort')='check','pass',error('replication cohort required')) AS split;
COPY (WITH result AS (
 SELECT c.model,c.levels,c.max_budget,coalesce(countif(d.pass AND d.budget<=c.max_budget),0) AS passed,
 coalesce(bool_or(d.budget=0 AND d.pass),false) AS zero_history
 FROM '../select/reports/choice.csv' c LEFT JOIN comparison d USING(model) GROUP BY 1,2,3)
 SELECT *,levels>0 AND passed=levels AS confirmed FROM result) TO 'reports/decision.csv' (HEADER);
