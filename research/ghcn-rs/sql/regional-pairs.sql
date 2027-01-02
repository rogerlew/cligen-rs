-- Pair station metrics on identical sites and masks. Sites get equal weight.
CREATE TEMP VIEW scores AS FROM read_csv(getvariable('scores')) WHERE starts_with(scope,'US');
CREATE TEMP TABLE contrasts AS
SELECT * FROM (VALUES ('temperature','era5','corrected_era5'),
 ('precipitation','full','expanded'),('precipitation','expanded','terrain'),
 ('precipitation','expanded','scaled'),('precipitation','terrain','scaled_terrain'),
 ('precipitation','era5','joint'),('precipitation','corrected_era5','joint'),
 ('precipitation','joint','joint_scaled'),('precipitation','joint','rank'))
 AS c(field,baseline,candidate);
CREATE TEMP TABLE pairs AS
SELECT c.*,x.scope, x.mae-y.mae AS mae,x.rmse-y.rmse AS rmse,
       abs(x.bias)-abs(y.bias) AS absolute_bias,
       abs(x.p99_predicted-x.p99_actual)-abs(y.p99_predicted-y.p99_actual) AS p99,
       x.brier-y.brier AS brier
FROM contrasts c JOIN scores x ON c.field=x.field AND c.candidate=x.method
JOIN scores y ON c.field=y.field AND c.baseline=y.method AND x.scope=y.scope AND x.hours=y.hours;
SELECT field,baseline,candidate,metric,count(*) AS paired_stations,
       countif(delta<0) AS wins,countif(delta=0) AS ties,countif(delta>0) AS losses,
       round(avg(delta),8) AS mean_change
FROM (UNPIVOT pairs ON mae,rmse,absolute_bias,p99,brier INTO NAME metric VALUE delta)
GROUP BY field,baseline,candidate,metric ORDER BY field,baseline,candidate,metric;
