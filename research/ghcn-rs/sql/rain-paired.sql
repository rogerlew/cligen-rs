-- Run from the package's artifacts directory. Compare the same stations within each run.
CREATE TEMP VIEW scores AS
SELECT regexp_extract(filename,'window-(.*).csv',1) AS cohort, * EXCLUDE(filename)
FROM read_csv(['window-all.csv','window-fifty.csv','window-prior.csv'],filename=true)
WHERE station <> 'pooled';
CREATE TEMP TABLE pairs AS
SELECT s.*, b.mae AS control_mae, abs(b.predicted_mm-b.truth_mm) AS control_error,
       abs(s.predicted_mm-s.truth_mm) AS volume_error
FROM scores s JOIN scores b USING(cohort,station,n,truth_mm,truth_p99)
WHERE b.method='full';
SELECT IF(count(*)=202*4+50*6*2 AND count(DISTINCT (cohort,station,method))=count(*),
          'ok',error('unpaired results')) AS paired FROM pairs;
COPY (
 SELECT cohort,method,count(*) AS sites,sum(n) AS hours,
        countif(mae<control_mae) AS mae_wins,countif(mae=control_mae) AS mae_ties,
        countif(mae>control_mae) AS mae_losses,round(avg(mae),6) AS mean_mae,
        round(avg(volume_error),3) AS mean_abs_volume_error_mm,
        countif(volume_error<control_error) AS volume_wins,
        round(avg(abs(predicted_p99-truth_p99)),4) AS mean_abs_p99_error_mm,
        round(100*(sum(predicted_mm)/sum(truth_mm)-1),3) AS pooled_volume_bias_pct,
        countif(predicted_mm<truth_mm) AS volume_low_sites
 FROM pairs GROUP BY cohort,method ORDER BY cohort,method
) TO 'window-paired.csv' (HEADER);
