.bail on
-- Reconcile the frozen reports and combine disjoint years before averaging across sites.
-- The score and timing decisions use full precision in l-validation-score.sql.
SET threads=2;
SET memory_limit='750MB';
CREATE TEMP TABLE rows_by_fold AS FROM 'site.csv';
WITH check_site AS (SELECT sensor,fold,stamp,model,sample,count(*) AS k,sum(n) AS total,
 avg(mae) AS a,avg(rmse) AS r,avg(bias) AS b FROM rows_by_fold GROUP BY ALL)
 SELECT if(count(*)=60 AND countif(k<>sites OR total<>hours OR abs(a-mae)>0.000011 OR
 abs(r-rmse)>0.000011 OR abs(b-bias)>0.000011)=0,'pass',error('fold reconciliation')) AS folds
 FROM check_site JOIN 'metrics.csv' USING(sensor,fold,stamp,model,sample);
CREATE TEMP TABLE sites AS SELECT sensor,id,stamp,model,sample,sum(n) AS n,
 weighted_avg(mae,n) AS mae,sqrt(weighted_avg(rmse^2,n)) AS rmse,weighted_avg(bias,n) AS bias
 FROM rows_by_fold GROUP BY ALL;
COPY (SELECT if(grouping(a.sensor)=1,'combined',a.sensor) AS sensor,a.sample,a.stamp,a.model,
 count(*) AS sites,sum(a.n) AS hours,round(avg(a.mae),3) AS mae,round(avg(a.rmse),3) AS rmse,
 round(avg(a.bias),3) AS bias,countif(a.mae<b.mae AND a.rmse<b.rmse) AS beat_grid,
 countif(a.mae=b.mae AND a.rmse=b.rmse) AS tied_grid,
 countif(a.mae<c.mae AND a.rmse<c.rmse) AS beat_other_clock
 FROM sites a JOIN sites b USING(sensor,id,sample,stamp)
 JOIN sites c ON c.sensor=a.sensor AND c.id=a.id AND c.sample=a.sample AND c.model=a.model AND c.stamp<>a.stamp
 WHERE b.model='l0'
 GROUP BY GROUPING SETS ((a.sensor,a.sample,a.stamp,a.model),(a.sample,a.stamp,a.model)) ORDER BY 1,2,3,4)
 TO 'combined.csv' (HEADER);
COPY (SELECT sensor,stamp,model,segment,sum(hours) AS hours,round(weighted_avg(observed,hours),3) AS observed,
 round(weighted_avg(mae,hours),3) AS mae,round(sqrt(weighted_avg(rmse^2,hours)),3) AS rmse,
 round(weighted_avg(bias,hours),3) AS bias
 FROM 'pooled.csv' GROUP BY ALL ORDER BY 1,4,2,3) TO 'segments.csv' (HEADER);
COPY (SELECT stamp,model,sum(days) AS days,round(weighted_avg(mae_mj,days),4) AS mae,
 round(sqrt(weighted_avg(rmse_mj^2,days)),4) AS rmse,round(weighted_avg(bias_mj,days),4) AS bias
 FROM 'energy.csv' GROUP BY ALL ORDER BY 1,2) TO 'blocks.csv' (HEADER);
