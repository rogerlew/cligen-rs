.bail on
SET threads=2;
SET memory_limit='1100MB';
-- The mixture of channels at Porter Canyon is diagnostic, never a calibration panel.
COPY (WITH d AS (
 SELECT *,abs(rh-100*exp(17.67*dew/(243.5+dew)-17.67*temp/(243.5+temp))) AS diff
 FROM samples WHERE qd>0 AND qr>0)
 SELECT count(*) AS pairs,countif(dew>temp) AS above_air,countif((flags&32)>0) AS flagged,
 countif(diff>1) AS over1,countif(diff>5) AS over5,countif(diff>10) AS over10,
 round(median(diff),5) AS median_abs,round(quantile_cont(diff,0.95),5) AS p95
 FROM d) TO 'reports/disagreements.csv' (HEADER);
COPY (SELECT route,review,count(*) AS hours,countif(dew>30) AS warm_dew,countif(dew>40) AS over40,
 countif(dew< -50) AS cold_dew,countif(vpd>10) AS high_vpd,
 round(max(dew),4) AS max_dew,round(max(temp),4) AS max_air,round(max(vpd),4) AS max_vpd
 FROM samples GROUP BY 1,2 ORDER BY 1,2) TO 'reports/extremes.csv' (HEADER);
COPY (WITH x AS (SELECT sid,route=6 AS sensorless,t//24 AS d,count(*) AS n,
 countif((flags&96)>0 OR review)>0 AS caution FROM samples GROUP BY 1,2,3)
 SELECT sensorless,countif(n=24) AS complete,countif(n<24) AS partial_days,
 countif(n=24 AND caution) AS review_days FROM x GROUP BY 1 ORDER BY 1)
 TO 'reports/days.csv' (HEADER);
