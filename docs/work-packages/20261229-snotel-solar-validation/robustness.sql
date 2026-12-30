.bail on
-- Leave one station out of the summary. No refitting, model changes or new exclusions.
SET threads=2;
CREATE TEMP TABLE v AS FROM 'site.csv';
COPY (WITH pairs AS (
 SELECT a.sensor,a.fold,a.stamp,a.sample,a.id,a.model,'skill' AS test,a.n,
 a.mae-b.mae AS da,a.rmse-b.rmse AS dr FROM v a JOIN v b USING(sensor,fold,id,sample,stamp)
 WHERE a.model IN ('l3','l5') AND b.model='l0' AND a.sample='lit'
 UNION ALL
 SELECT a.sensor,a.fold,a.stamp,a.sample,a.id,a.model,'timing' AS test,a.n,
 a.mae-b.mae AS da,a.rmse-b.rmse AS dr FROM v a JOIN v b USING(sensor,fold,id,sample,model)
 WHERE a.model IN ('l3','l5') AND a.stamp='start' AND b.stamp='end'),
 omitted AS (SELECT *,(sum(da) OVER g-da)/(count(*) OVER g-1) AS mae_change,
 (sum(dr) OVER g-dr)/(count(*) OVER g-1) AS rmse_change FROM pairs
 WINDOW g AS (PARTITION BY sensor,fold,stamp,sample,model,test))
 SELECT sensor,fold,stamp,sample,model,test,min(n) AS smallest_site,count(*) AS sites,
 countif(mae_change<0 AND rmse_change<0) AS retained,round(max(mae_change),5) AS worst_delta_mae,
 round(max(rmse_change),5) AS worst_delta_rmse FROM omitted GROUP BY ALL ORDER BY 6,1,2,3,4,5)
 TO 'robustness.csv' (HEADER);
