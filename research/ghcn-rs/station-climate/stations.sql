.bail on
SET memory_limit='9GB';
SET threads=6;
BEGIN;
CREATE TEMP TABLE years_by_site AS
 WITH reports AS (
 SELECT station,local_date,utc_start+offset_hours*interval 1 hour AS stamp,
 obs_temp_c IS NOT NULL AND obs_precip_mm IS NOT NULL AS joint
 FROM hourly JOIN sites USING(station))
 SELECT station,year(local_date) AS y,24*dayofyear(make_date(y,12,31)) AS expected,count(*) AS slots,
 min(stamp) FILTER(joint) AS first_observed,max(stamp) FILTER(joint) AS last_observed,countif(joint) AS measured
 FROM reports GROUP BY station,year(local_date);
CREATE TABLE stations AS
 WITH counts AS (
 SELECT station,min(first_observed) AS first_joint_observation,max(last_observed) AS last_joint_observation,
 count(*) AS years_touched,countif(measured>0) AS years_with_joint_observations,
 countif(slots=expected) AS whole_years_in_span,countif(measured=expected) AS gap_free_observed_years,
 sum(measured)::BIGINT AS joint_observed_hours,sum(slots-measured)::BIGINT AS missing_joint_hours
 FROM years_by_site GROUP BY station),
 channels AS (SELECT station,countif(eligible)=6 AS six_eligible FROM element_support GROUP BY station)
 SELECT s.*,c.* EXCLUDE(station),six_eligible FROM sites s JOIN counts c USING(station)
 JOIN channels USING(station) ORDER BY station;
DROP TABLE sites;
CREATE VIEW estimated_rain_extremes AS
 SELECT station,utc_start,local_date,precip_mm,rain_donors,rain_gap,rain_control,review_mask FROM hourly
 WHERE rain_gap>0 AND precip_mm>100;
CREATE TABLE rain_support AS
 SELECT station,year(local_date) AS y,month(local_date) AS m,countif(rain_gap=0) AS observed_hours,
 countif(rain_gap BETWEEN 1 AND 12) AS short_hours,countif(rain_gap>12) AS long_hours,
 countif(rain_control=1) AS daily_hours,countif(rain_control=2) AS shifted_hours,
 countif(rain_gap>0 AND rain_control=0) AS uncontrolled_hours,countif(review_mask&8<>0) AS reviewed_hours,
 countif(rain_gap>0 AND precip_mm>100) AS extreme_estimates
 FROM hourly GROUP BY ALL ORDER BY station,y,m;
SET threads=1;
