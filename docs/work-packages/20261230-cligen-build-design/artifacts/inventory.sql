-- Run from the repository root. Counts describe the existing archives.
.bail on
ATTACH 'docs/work-packages/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb' AS gh (READ_ONLY);
ATTACH 'docs/work-packages/20261230-snotel-porter/raw/snotel-climate-v3.duckdb' AS sn (READ_ONLY);
SELECT schema_id, (SELECT count(*) FROM gh.stations) AS stations,
       (SELECT count(*) FROM gh.hourly) AS hourly_rows,
       (SELECT count(*) FROM gh.monthly) AS monthly_rows, d.*
FROM gh.identity CROSS JOIN (
  SELECT count(*) AS daily_rows, sum(hours_in_span) AS hours_in_span,
         countif(hours_in_span=24) AS full_dates,
         countif(month(local_date)=2 AND day(local_date)=29) AS leap_dates,
         min(local_date) AS first_date, max(local_date) AS last_date FROM gh.daily
) d
UNION ALL
SELECT schema_id, (SELECT count(*) FROM sn.stations),
       (SELECT count(*) FROM sn.hourly), (SELECT count(*) FROM sn.monthly), d.*
FROM sn.identity CROSS JOIN (
  SELECT count(*),sum(hours_in_span),countif(hours_in_span=24),
         countif(month(local_date)=2 AND day(local_date)=29),
         min(local_date),max(local_date) FROM sn.daily
) d
ORDER BY schema_id;
