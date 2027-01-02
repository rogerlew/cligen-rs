-- Run from the package directory. Only development series names are read.
WITH roster AS (
    SELECT split_part(filename, '/', -2) AS station,
           bool_or(element = 'wind_speed') AS speed,
           bool_or(element = 'wind_direction') AS direction
    FROM read_parquet('../20261226-ghcn/raw/hourly/national/mask-1397b0e217b4e086/dev/*/inputs.parquet', filename=true)
    GROUP BY station
)
SELECT CASE WHEN grouping(panel.station IS NULL) = 1 THEN 'all development'
            WHEN panel.station IS NULL THEN 'outside 50'
            ELSE 'regional 50' END AS cohort,
       count(*) AS sites, countif(speed) AS speed, countif(direction) AS direction,
       countif(speed AND direction) AS both
FROM roster LEFT JOIN '../20261228-ghcnh-imputation/artifacts/regional-sites.csv' AS panel USING(station)
GROUP BY GROUPING SETS ((), (panel.station IS NULL))
ORDER BY cohort;

-- Intersect advertised station and sensor ranges in AWDB station time.
-- End dates treated as inclusive. No inferences about valid hourly observations.
WITH windows(label, lo, hi) AS (
    VALUES ('1980-2025', TIMESTAMP '1980-01-01 00:00', TIMESTAMP '2026-01-01 00:00'),
           ('2019-2021', TIMESTAMP '2019-01-01 00:00', TIMESTAMP '2022-01-01 00:00')
), elements AS (
    SELECT stationTriplet, e.elementCode AS code,
           e.beginDate AS start_at, e.endDate AS end_at
    FROM read_json_auto('raw/hourly.json', maximum_depth=-1, timestampformat='%Y-%m-%d %H:%M'),
         unnest(stationElements) AS t(e)
    WHERE e.durationName = 'HOURLY'
)
SELECT label,
       count(DISTINCT s.stationTriplet) AS sntl,
       count(DISTINCT s.stationTriplet) FILTER (
           WHERE greatest(lo, s.beginDate, v.start_at, d.start_at) < hi
             AND greatest(lo, s.beginDate, v.start_at, d.start_at)
                 <= least(s.endDate, v.end_at, d.end_at)
             AND v.code IS NOT NULL AND d.code IS NOT NULL
       ) AS overlapping_hourly_averages
FROM read_json_auto('raw/sntl.json', maximum_depth=-1, timestampformat='%Y-%m-%d %H:%M') s CROSS JOIN windows
LEFT JOIN elements v ON v.stationTriplet = s.stationTriplet AND v.code = 'WSPDV'
LEFT JOIN elements d ON d.stationTriplet = s.stationTriplet AND d.code = 'WDIRV'
WHERE s.beginDate < hi AND s.endDate >= lo
GROUP BY label ORDER BY label;

-- Audit temporal overlap separately from series membership. Hour indices
-- start at 1980-01-01 00Z, list_slice uses inclusive, one-based indexing.
WITH channels AS MATERIALIZED (
    SELECT split_part(filename, '/', -2) AS station, element,
           greatest(a, 341888) AS first_hour,
           list_slice(vals, greatest(1, 341888 - a + 1), 368192 - a) AS visible
    FROM read_parquet('../20261226-ghcn/raw/hourly/national/mask-1397b0e217b4e086/dev/*/inputs.parquet', filename=true)
    WHERE element IN ('wind_speed', 'wind_direction')
      AND a < 368192 AND a + len(vals) > 341888
), paired AS (
    SELECT s.station,
           unnest(list_slice(s.visible, greatest(1, d.first_hour-s.first_hour+1), -1)) AS speed,
           unnest(list_slice(d.visible, greatest(1, s.first_hour-d.first_hour+1), -1)) AS direction
    FROM channels s JOIN channels d USING(station)
    WHERE s.element = 'wind_speed' AND d.element = 'wind_direction'
)
SELECT count(DISTINCT station) AS sites_with_visible_pairs,
       count(*) AS visible_pair_hours
FROM paired WHERE speed IS NOT NULL AND direction IS NOT NULL;
