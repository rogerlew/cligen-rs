.bail on
CREATE TEMP TABLE bounds AS
SELECT *,six_first-offset_hours*INTERVAL 1 HOUR AS lo,
 six_last-offset_hours*INTERVAL 1 HOUR AS hi
FROM 'pilot.csv';
SELECT IF(count(*)=50 AND count(DISTINCT station)=50
 AND bool_and(six_first>='1996-01-01' AND six_last<'2026-01-01'
 AND six_span_hours=date_diff('hour',lo,hi)+1)
 AND sum(six_span_hours)=11512696 AND sum(six_years)=1240
 AND sum(date_diff('day',six_first,six_last)+1)=479732,'pass',error('calendar')) AS calendar
FROM bounds SEMI JOIN 'dev.parquet' USING(station);
CREATE TEMP TABLE expected AS
SELECT q.station,q.element,eligible,six_span_hours AS hours,
 six_span_hours-coalesce(sum(date_diff('hour',greatest(lo,g.first_hour),least(hi,g.last_hour))+1),0)::BIGINT AS observed
FROM bounds JOIN quality q USING(station)
LEFT JOIN gaps g ON q.station=g.station AND q.element=g.element AND g.first_hour<=hi AND g.last_hour>=lo
WHERE q.first_hour<=lo AND q.last_hour>=hi
GROUP BY q.station,q.element,eligible,six_span_hours;
SELECT IF(count(*)=300 AND countif(eligible)=264,'pass',error('mask')) AS elements FROM expected;
COPY (FROM expected ORDER BY station,element) TO 'expected.parquet' (FORMAT PARQUET);
COPY (SELECT element,sum(hours) axis,sum(observed) observed,countif(eligible) screened
 FROM expected GROUP BY ALL ORDER BY element) TO 'support.csv' (HEADER);
