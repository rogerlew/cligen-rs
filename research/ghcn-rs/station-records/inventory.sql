.bail on
SET threads=4;
CREATE TEMP TABLE offsets AS FROM 'offsets.csv';
CREATE TEMP TABLE names AS FROM read_csv('names.tsv',delim='\t',all_varchar=true);
CREATE TEMP TABLE bounds AS
 SELECT station,offset_hours,
 greatest(first_hour + offset_hours * INTERVAL 1 HOUR, TIMESTAMP '1996-01-01') AS first_local,
 least(last_hour + offset_hours * INTERVAL 1 HOUR, TIMESTAMP '2025-12-31 23:00') AS last_local
 FROM targets JOIN offsets USING(station);
SELECT IF(count(*)=202 AND count(DISTINCT station)=202 AND min(last_local-first_local)>INTERVAL 0 HOUR
 AND date_diff('hour',TIMESTAMP '1996-01-01',TIMESTAMP '2026-01-01')=262992,
 'pass',error('roster or leap calendar')) AS roster FROM bounds;

-- Union overlapping rain and temperature gaps before counting hours.
CREATE TEMP TABLE missing AS
 SELECT DISTINCT station,unnest(generate_series(first_hour,last_hour,INTERVAL 1 HOUR))
 + offset_hours * INTERVAL 1 HOUR AS hr
 FROM gaps JOIN offsets USING(station) WHERE element IN ('temperature','precipitation');
CREATE TEMP TABLE annual AS
 WITH axis AS (SELECT station,unnest(generate_series(first_local,last_local,INTERVAL 1 HOUR)) hr FROM bounds)
 SELECT station,year(hr) AS yr,count(*) AS span_hours,count(*)-count(m.hr) AS observed_hours,
 min(hr) FILTER(m.hr IS NULL) AS first_observed,max(hr) FILTER(m.hr IS NULL) AS last_observed,
 date_diff('hour',make_date(yr,1,1),make_date(yr+1,1,1)) AS expected
 FROM axis a LEFT JOIN missing m USING(station,hr) GROUP BY station,year(hr);
CREATE TEMP TABLE records AS
 WITH counts AS (
 SELECT station,min(first_observed) AS first_joint_observation,max(last_observed) AS last_joint_observation,
 count(*) AS years_touched,countif(observed_hours>0) AS years_with_joint_observations,
 countif(span_hours=expected) AS whole_years_in_span,
 countif(observed_hours=expected) AS gap_free_observed_years,
 sum(span_hours) AS span_hours,sum(observed_hours) AS joint_observed_hours,
 sum(span_hours-observed_hours) AS missing_joint_hours
 FROM annual GROUP BY station),
 wind AS (SELECT station,countif(eligible)=6 AS six_eligible FROM quality GROUP BY station)
 SELECT b.station,n.name,n.state,b.* EXCLUDE(station),c.* EXCLUDE(station),six_eligible
 FROM bounds b JOIN names n USING(station) JOIN counts c USING(station) JOIN wind USING(station);
SELECT IF(count(*)=202 AND bool_and(span_hours=date_diff('hour',first_local,last_local)+1 AND
 joint_observed_hours+missing_joint_hours=span_hours AND gap_free_observed_years<=whole_years_in_span
 AND first_joint_observation>=first_local AND last_joint_observation<=last_local),'pass',error('hours')) AS audit FROM records;
COPY (FROM records ORDER BY station) TO 'station-records.csv' (HEADER);
COPY (SELECT station,element,eligible,offset_hours,
 greatest(first_hour + offset_hours * INTERVAL 1 HOUR,TIMESTAMP '1996-01-01') AS first_local,
 least(last_hour + offset_hours * INTERVAL 1 HOUR,TIMESTAMP '2025-12-31 23:00') AS last_local
 FROM quality JOIN offsets USING(station) WHERE eligible ORDER BY station,element)
 TO 'element-spans.csv' (HEADER);
COPY (FROM annual ORDER BY station,yr) TO 'annual.parquet' (FORMAT PARQUET);
SELECT whole_years_in_span,count(*) stations,countif(six_eligible) six FROM records GROUP BY 1 ORDER BY 1;
