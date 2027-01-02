-- From raw/ with the revised database open read-only. The cached prior file is the Temple-only build.
.bail on
SET threads=4;
SET memory_limit='4GB';
ATTACH 'pre-four.duckdb' AS prior (READ_ONLY);
SELECT IF((SELECT inputs_sha256 FROM prior.identity)='6de846bd2ddcfa6721e5d5dfe98486d7ce8aa16e99e5165be08ac52254a05067','ok',error('expected Temple-only comparison build'));
CREATE TEMP TABLE candidates AS
 SELECT station,utc_start,p.temp_c AS prior_temp_c,s.temp_c,p.dew_c AS prior_dew_c,s.dew_c,p.rh_pct AS prior_rh_pct,s.rh_pct,
 s.neighbor_c,s.neighbor_dew_c,s.era_c,s.era_dew_c
 FROM prior.hourly p JOIN '../artifacts/sensors.csv' s USING(station,utc_start)
 WHERE (p.temp_c>50 OR p.dew_c NOT BETWEEN -80 AND 40) AND (abs(p.temp_c-s.era_c)>15 OR abs(p.dew_c-s.era_dew_c)>30);
SELECT IF(count(*)=10 AND count(DISTINCT station)=4 AND bool_and(temp_c<=50 AND dew_c BETWEEN -80 AND 40),
 'ok',error('suspect hours')) FROM candidates;
COPY (FROM candidates ORDER BY station,utc_start) TO '../artifacts/suspect-hours.csv' (HEADER);
CREATE TEMP TABLE targets AS
 SELECT DISTINCT station FROM sensor_review UNION SELECT station FROM links WHERE donor IN (SELECT station FROM sensor_review);
CREATE TEMP TABLE changes AS
 WITH paired AS (
 SELECT station,utc_start,abs(h.temp_c-p.temp_c) AS dt,abs(h.rh_pct-p.rh_pct) AS dr,abs(h.dew_c-p.dew_c) AS dd,
 h.review_mask<>p.review_mask AS review_change
 FROM (SELECT * FROM hourly WHERE station IN (SELECT station FROM targets)) h
 JOIN (SELECT * FROM prior.hourly WHERE station IN (SELECT station FROM targets)) p USING(station,utc_start))
 SELECT station, count(*) AS hours,countif(dt+dr+dd>0) AS changed_hours,
 countif(r.bits IS NULL AND dt+dr+dd>0) AS other_estimates,
 countif(review_change) AS review_changes,max(dt) FILTER(r.bits IS NULL) AS other_max_temp_c,
 max(dr) FILTER(r.bits IS NULL) AS other_max_rh_pct,max(dd) FILTER(r.bits IS NULL) AS other_max_dew_c
 FROM paired p LEFT JOIN (SELECT station,bits,unnest(range(begin_utc,end_exclusive_utc,interval '1 hour')) AS utc_start FROM sensor_review) r USING(station,utc_start)
 GROUP BY station;
COPY (FROM changes ORDER BY station) TO '../artifacts/refit.csv' (HEADER);
