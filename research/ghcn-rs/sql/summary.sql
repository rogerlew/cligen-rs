-- Run inside the published output directory. No access to reserved answers.
SET memory_limit='8GB';
ATTACH 'panels.duckdb' AS obs (READ_ONLY);
ATTACH 'masked.duckdb' AS maskdb (READ_ONLY);
ATTACH 'development.duckdb' AS dev (READ_ONLY);
CREATE TEMP VIEW quality AS FROM obs.quality;
CREATE TEMP VIEW gaps AS FROM obs.gaps;
CREATE TEMP VIEW targets AS FROM obs.targets;
CREATE TEMP TABLE masks AS SELECT station,element,first_hour,role,len(vals) AS span,
    list_count(vals) AS visible,vals[1] IS NULL OR vals[-1] IS NULL AS bad FROM maskdb.inputs;
SELECT IF((SELECT count(*) FROM obs.processed)=5543 AND
   (SELECT count(*) FROM masks)=(SELECT count(*) FROM quality WHERE eligible)
   AND NOT EXISTS (SELECT 1 FROM masks GROUP BY station,element HAVING count(*)<>1)
   AND NOT EXISTS (SELECT 1 FROM masks GROUP BY station HAVING count(DISTINCT role)<>1)
   AND NOT EXISTS (SELECT 1 FROM masks m FULL OUTER JOIN quality q USING(station,element)
       WHERE q.eligible IS DISTINCT FROM (m.role IS NOT NULL) OR bad OR m.first_hour<>q.first_hour
       OR span_hours<>span OR visible>valid_hours OR q.first_hour<timestamp '1980-01-01'
       OR q.last_hour>=timestamp '2026-01-01' OR span_hours<>date_diff('hour',q.first_hour,q.last_hour)+1)
   AND (SELECT sum(valid_hours-visible) FROM masks JOIN quality USING(station,element) WHERE role='dev')=
     (SELECT count(*) FROM dev.answers),'ok',error('input panel mismatch')) AS panel_check;
CREATE TEMP TABLE counts AS
  SELECT station,element,min(first_hour) AS a,max(last_hour) AS b,sum(n_hours) AS missing,
    max(n_hours) AS longest,sum(n_hours) FILTER(n_hours>=720) AS long_total,
    bool_and(n_hours>0 AND date_diff('hour',first_hour,last_hour)+1=n_hours) AS valid FROM gaps GROUP BY 1,2;
SELECT IF(NOT EXISTS (SELECT 1 FROM counts FULL OUTER JOIN quality q USING(station,element)
    WHERE q.span_hours IS NULL OR NOT valid OR q.first_hour>=a OR q.last_hour<=b
    OR coalesce(missing,0)<>span_hours-valid_hours OR coalesce(longest,0)<>max_gap
    OR coalesce(long_total,0)<>long_gap_hours),'ok',error('gap mismatch')) AS gap_check;
SELECT IF(NOT EXISTS (SELECT 1 FROM (SELECT station,start_hour,hours,
    lag(start_hour+hours*interval '1 hour') OVER(PARTITION BY station ORDER BY start_hour) AS prev_end
    FROM maskdb.blocks) WHERE prev_end>=start_hour OR hours NOT IN (1,6,24,168,720)),
    'ok',error('bad blocks')) AS block_check;
COPY (SELECT element,count(*) AS series,countif(valid_hours<87660) AS too_short,
    countif(valid_hours<0.9*span_hours) AS low_coverage,countif(max_gap>2160) AS gap_over_90_days,
    countif(long_gap_hours>0.05*span_hours) AS long_gap_burden,countif(eligible) AS eligible,
    sum(span_hours) FILTER(eligible) AS eligible_span,sum(valid_hours) FILTER(eligible) AS eligible_observations
    FROM quality GROUP BY 1 ORDER BY 1) TO 'national-screening.csv' (HEADER);
COPY (SELECT element,eligible,CASE WHEN n_hours=1 THEN '1h' WHEN n_hours<24 THEN '2-23h'
    WHEN n_hours<168 THEN '1d to <7d' WHEN n_hours<720 THEN '7d to <30d' ELSE '30d+' END AS duration,
    count(*) AS gaps,sum(n_hours) AS missing_hours FROM gaps JOIN quality USING(station,element)
    GROUP BY 1,2,3 ORDER BY 1,2,min(n_hours)) TO 'national-gaps.csv' (HEADER);
COPY (SELECT element,year(g.first_hour) AS start_year,month(g.first_hour) AS start_month,
    count(*) AS gaps,sum(n_hours) AS missing_hours,countif(n_hours>=720) AS long_gaps
    FROM gaps g JOIN quality q USING(station,element) WHERE eligible
    GROUP BY 1,2,3 ORDER BY 1,2,3) TO 'national-outage-starts.csv' (HEADER);
COPY (SELECT role,hours,count(DISTINCT station) AS stations,count(*) AS blocks,
    sum(hours) AS station_hours FROM maskdb.blocks GROUP BY 1,2 ORDER BY 1,2) TO 'national-holdout.csv' (HEADER);
COPY (SELECT role,element,count(*) AS stations,sum(span_hours) AS span,
    sum(valid_hours) AS valid,sum(visible) AS visible,sum(valid_hours-visible) AS hidden
    FROM masks JOIN quality USING(station,element) GROUP BY 1,2 ORDER BY 1,2) TO 'national-inputs.csv' (HEADER);
SELECT count(DISTINCT station) AS observed,count(DISTINCT station) FILTER(eligible) AS eligible,
    (SELECT count(*) FROM targets) AS joint,(SELECT count(*) FROM gaps) AS gaps,
    (SELECT count(*) FROM maskdb.blocks) AS blocks FROM quality;
create temp table cuts as
  select station,element,first_hour - interval '1 hour' as stop,0 as lost
  from quality where element in ('temperature','precipitation') and valid_hours>=87660
  union all
  select station,element,g.last_hour,g.n_hours from gaps g join quality q using(station,element)
  where element in ('temperature','precipitation') and q.valid_hours>=87660 and g.n_hours>2160;
create temp table windows_to_check as
  with bounds as (
   select station,element,stop+interval '1 hour' as a,
     lead(stop-lost*interval '1 hour',1,q.last_hour)
     over(partition by station,element order by stop) as b
   from cuts join quality q using(station,element))
  select *,date_diff('hour',a,b)+1 as span from bounds where span>=87660;
create temp table retained as
  select w.station,w.element,a,b,span,span-coalesce(sum(g.n_hours),0) as valid,
  coalesce(sum(g.n_hours) filter(g.n_hours>=720),0) as long_hours
  from windows_to_check w left join gaps g
  on w.station=g.station and w.element=g.element and g.first_hour between a and b
  group by 1,2,3,4,5 having valid>=87660 and valid>=.9::double*span
  and long_hours<=.05::double*span and coalesce(max(g.n_hours),0)<=2160;
create temp table sensitivity as
  select distinct station,element from retained
  union all
  select distinct t.station,'joint' from retained t join retained r using(station)
  where t.element='temperature' and r.element='precipitation'
  and date_diff('hour',greatest(t.a,r.a),least(t.b,r.b))+1>=87660;
create temp table original as
  select station,element from quality where eligible and element in ('temperature','precipitation')
  union all select station,'joint' from targets;
SELECT IF(NOT EXISTS(FROM original EXCEPT FROM sensitivity),'ok',error('lost an eligible station')) AS segment_check;
COPY (SELECT element,count(o.station) AS full_record,count(*) AS allowing_segments,
       countif(o.station IS NULL) AS additional FROM sensitivity s LEFT JOIN original o USING(station,element)
       GROUP BY 1 ORDER BY 1) TO 'national-segments.csv' (HEADER);
