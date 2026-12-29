SELECT if(getvariable('cohort')='select','pass',error('selection cohort required')) AS split;
COPY (WITH ranked AS (
 SELECT model,countif(prefix) AS levels,max(budget) FILTER(prefix) AS max_budget,avg(loss) FILTER(prefix) AS score
 FROM comparison GROUP BY 1)
 SELECT if(levels>0,model,'none') AS model,levels,max_budget,round(score,8) AS mean_loss
 FROM ranked ORDER BY levels DESC,score,model LIMIT 1) TO 'reports/choice.csv' (HEADER);
