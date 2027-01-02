.bail on
-- Post-score diagnostics. Run from artifacts with only the rounded group tables.
SET threads=2;
COPY (SELECT fold,control,model,sum(days) AS days,
 round(sum(days*(tmin_mae+tmax_mae))/sum(days)/2,4) AS mean_extrema_mae,
 sum(crossing_errors) AS crossing_errors
 FROM 'daily.csv' WHERE qc=3 AND model IN ('s4','s6','s7','outage')
 GROUP BY ALL ORDER BY 1,2,3) TO 'control-extrema.csv' (HEADER);
COPY (SELECT fold,region,model,sum(days) AS days,
 round(sum(days*(tmin_mae+tmax_mae))/sum(days)/2,4) AS mean_extrema_mae
 FROM 'daily.csv' WHERE qc=3 AND model IN ('s4','s7','s2','outage')
 GROUP BY ALL ORDER BY 1,2,3) TO 'regional-extrema.csv' (HEADER);
