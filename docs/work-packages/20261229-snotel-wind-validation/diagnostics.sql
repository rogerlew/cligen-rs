.bail on
-- Run from artifacts/. Reconcile and collapse published aggregates only.
SET threads=1;
WITH combined AS (SELECT fold,model,sum(hours) AS n,weighted_avg(mae,hours) AS speed,
 sqrt(weighted_avg(rmse*rmse,hours)) AS vector FROM 'width.csv' GROUP BY ALL)
 SELECT if(count(*)=16 AND countif(n<>hours OR abs(speed-mae)>0.000002 OR abs(vector-rmse)>0.000002)=0,
 'pass',error('width marginals')) AS pooled FROM combined c JOIN 'pooled.csv' p ON c.fold=p.sample AND c.model=p.model;
WITH combined AS (SELECT sample,model,sum(hours) AS n,weighted_avg(mae,hours) AS speed,
 sqrt(weighted_avg(rmse*rmse,hours)) AS vector,sum(issued) AS moving,sum(warnings) AS flags,sum(conflicts) AS clashes
 FROM 'bands.csv' GROUP BY ALL)
 SELECT if(count(*)=20 AND countif(n<>p.hours OR abs(speed-mae)>0.000002 OR abs(vector-rmse)>0.000002
 OR moving<>issued OR flags<>warnings OR clashes<>conflicts)=0,'pass',error('band marginals')) AS bands
 FROM combined JOIN 'pooled.csv' p USING(sample,model) JOIN 'review.csv' r USING(sample,model);
COPY (WITH strata AS (
 SELECT model,'duration' AS dimension,if(width>24,'multiday','through24') AS level,hours,mae,rmse,bias FROM 'width.csv'
 UNION ALL SELECT model,'region',region,hours,mae,rmse,bias FROM 'width.csv'
 UNION ALL SELECT model,'peers',if(peers,'present','absent'),hours,mae,rmse,bias FROM 'width.csv')
 SELECT dimension,level,model,sum(hours) AS hours,round(weighted_avg(mae,hours),5) AS mae,
 round(sqrt(weighted_avg(rmse*rmse,hours)),5) AS rmse,round(weighted_avg(bias,hours),5) AS bias
 FROM strata GROUP BY ALL ORDER BY 1,2,3) TO 'diagnostics.csv' (HEADER);
