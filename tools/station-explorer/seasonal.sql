-- US 2027 summary units, restricted to whole local years for each station.
-- Use the assembled daily series, including any leap days. Q1 has separate
-- denominators and also retains eligible data from partial years.
SET threads=10;
CREATE TEMP VIEW days AS
  SELECT 'GHCN' AS network, station, local_date, hours_in_span, precip_mm, tmax_c, tmin_c FROM g.daily
  UNION ALL
  SELECT 'SNOTEL', station, local_date, hours_in_span, precip_mm, tmax_c, tmin_c FROM s.daily_controls;
CREATE TEMP TABLE eligible AS
  SELECT network, station, y, month(local_date) AS m, local_date, precip_mm, tmax_c, tmin_c
  FROM days d JOIN annual a USING(network, station)
  WHERE a.days = a.calendar_days AND year(d.local_date) = a.y AND d.hours_in_span = 24;
SELECT if(count(*)=12980412 AND count(DISTINCT (network,station,local_date))=count(*)
  AND countif(precip_mm IS NULL OR tmax_c IS NULL OR tmin_c IS NULL)=0
  AND countif(m=2 AND day(local_date)=29)=9407,
  'ok',error('Unexpected summary day coverage')) FROM eligible;
COPY (
  SELECT network, station, coalesce(m,0) AS month, min(y) AS first_year, max(y) AS last_year,
    count(DISTINCT y) AS years,
    sum(precip_mm ORDER BY local_date)/count(DISTINCT y) AS mm,
    countif(precip_mm>0)/count(DISTINCT y) AS wet,
    avg(tmax_c ORDER BY local_date) AS high, avg(tmin_c ORDER BY local_date) AS low
  FROM eligible GROUP BY GROUPING SETS ((network,station), (network,station,m))
  ORDER BY network,station,month
) TO 'seasonal.ndjson' (FORMAT JSON);
