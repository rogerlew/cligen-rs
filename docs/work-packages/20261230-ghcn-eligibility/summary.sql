-- Run from the private working directory. Only summaries go into git.
SET memory_limit='4GB';
ATTACH '@HOURLY@/national/panels.duckdb' AS panels (READ_ONLY);
ATTACH '@DAILY@' AS ghcnd (READ_ONLY);
CREATE TEMP TABLE cases AS
SELECT *,overlap_hours>=87660 AS original_rule,paired_hours>=87660 AS paired,
       paired_scenario>=87660 AS paired_z, daily_valid>0 AS daily_ok
FROM 'cases.csv';
SELECT IF(count(*)=5543*4 AND count(DISTINCT(station,yr,split))=5543*4,'ok',error('duplicate or lost case')) FROM cases;
SELECT IF(count(*)=0,'ok',error('original targets differ'))
FROM (FROM cases WHERE yr=1980 AND NOT split AND original_rule) c
FULL OUTER JOIN panels.targets t USING(station) WHERE c.station IS NULL OR t.station IS NULL;
SELECT IF(countif(yr=1980 AND split AND original_rule)=401 AND countif(yr=1980 AND split AND temp_segments>0)=2105
          AND countif(yr=1980 AND split AND rain_segments>0)=810,'ok',error('segment replay failed')) FROM cases;
COPY (SELECT yr,split,countif(temp_segments>0) AS temperature,countif(rain_segments>0) AS precipitation,
      countif(original_rule) AS overlap,countif(checked_hours>0) AS rescreened,countif(paired) AS paired,
      countif(paired AND t.station IS NULL) AS added,countif(NOT paired AND t.station IS NOT NULL) AS lost,
      countif(temp_segments>0 AND daily_id) AS daily_matches,countif(daily_ok) AS daily_pass,
      countif(daily_ok AND NOT paired) AS additional_daily
      FROM cases LEFT JOIN panels.targets t USING(station) GROUP BY 1,2 ORDER BY 1,2)
TO '@ART@/screen.csv' (HEADER);
CREATE TEMP TABLE modern AS
SELECT c.*,t.station IS NOT NULL AS existing,
       TIMESTAMP '1980-01-01'+checked_start*INTERVAL '1 hour' AS first_utc,
       DATE '1980-01-01'+daily_first::INTEGER AS first_day,
       first_day+daily_span::INTEGER AS end_day
FROM cases c LEFT JOIN panels.targets t USING(station) WHERE yr=1996 AND split;
COPY (SELECT station,existing,first_utc,first_utc+checked_hours*INTERVAL '1 hour' AS end_exclusive_utc,
      checked_hours,paired_hours FROM modern WHERE paired ORDER BY station)
TO 'hourly-candidates.csv' (HEADER);
COPY (SELECT station,first_day,end_day-1 AS last_day,daily_span,daily_valid,direct_hours
      FROM modern WHERE daily_ok AND NOT paired ORDER BY station)
TO 'daily-candidates.csv' (HEADER);
COPY (SELECT station,sum(reports) AS reports_1996_on,extra_z AS new_slots,paired_hours,paired_scenario,daily_ok
      FROM modern JOIN 'zeros.csv' USING(station) WHERE temp_segments>0 AND year>=1996
      GROUP BY ALL ORDER BY station) TO '@ART@/zeros.csv' (HEADER);
COPY (SELECT count(*) AS candidates,countif(direct_hours=0) AS no_hours,
      countif(direct_hours>=87660) AS ten_years,countif(2*direct_hours>=24*daily_span) AS half_coverage,
      countif(10*direct_hours>=9*24*daily_span) AS high_coverage,
      round(median(direct_hours/(24*daily_span)),6) AS median_fraction,
      median(daily_span) AS median_days,sum(daily_valid) AS accepted_days
      FROM modern WHERE daily_ok AND NOT paired) TO '@ART@/daily.csv' (HEADER);

-- Return to original eight-character PRCP fields to audit sources inside
-- the selected daily spans. Reconcile the accepted day counts station by station.
CREATE TEMP TABLE months AS SELECT m.station,m.month_start,m.line,c.first_day,c.end_day
FROM ghcnd.monthly m JOIN modern c USING(station) WHERE m.element='PRCP' AND c.daily_ok AND NOT c.paired
AND m.month_start<c.end_day AND last_day(m.month_start)>=c.first_day;
CREATE TEMP TABLE flags AS WITH cells AS (
  SELECT station,month_start+i::INTEGER AS dt,substring(line,22+8*i,8) AS cell
  FROM months CROSS JOIN range(31) d(i)
  WHERE dt BETWEEN first_day AND end_day-1 AND dt<=last_day(month_start)
)
SELECT station,cell[8] AS source,cell[6] AS measurement,count(*) AS days
FROM cells WHERE cell[:5]::INTEGER>=0 AND cell[7]=' ' AND cell[6] NOT IN ('P','I') GROUP BY ALL;
SELECT IF(count(*)=0,'ok',error('daily source mismatch')) FROM modern LEFT JOIN
 (SELECT station,sum(days) AS accepted FROM flags GROUP BY 1) USING(station)
 WHERE daily_ok AND NOT paired AND daily_valid IS DISTINCT FROM accepted;
COPY (SELECT source,if(measurement=' ','blank',measurement) AS measurement_flag,
      count(*) AS stations,sum(days) AS accepted_days FROM flags GROUP BY 1,2 ORDER BY 1,2)
TO '@ART@/daily-sources.csv' (HEADER);
