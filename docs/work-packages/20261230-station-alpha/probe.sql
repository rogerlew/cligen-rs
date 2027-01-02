.bail on
SET threads=8;
CREATE TEMP MACRO verify(ok) AS IF(ok, true, error('preflight failure'));
CREATE TEMP MACRO local_day(h, z) AS
    CAST(timestamp '2019-01-01' + (h + z) * interval 1 hour AS DATE);
CREATE TEMP MACRO band(d) AS CASE WHEN d < 1 THEN 0 WHEN d < 5 THEN 1
    WHEN d < 10 THEN 5 WHEN d < 25 THEN 10 WHEN d < 50 THEN 25 ELSE 50 END;
CREATE TEMP TABLE h AS SELECT parse_filename(filename, true) AS station,
    start_hour, depth FROM read_parquet('../20261230-ghcn-rain-rebuild/raw/i7/stage/hourly/US*.parquet', filename=true);
CREATE TEMP TABLE r AS SELECT parse_filename(filename, true) AS station,
    start_hour, five, p30 FROM read_parquet('../20261230-ghcn-rain-rebuild/raw/i7/stage/reference/US*.parquet', filename=true);
CREATE TEMP TABLE pairs AS SELECT station,start_hour,depth,five,p30,"offset" AS z,
    list_sum(depth) AS total, len(depth) AS n
    FROM h JOIN r USING(station,start_hour) JOIN '../20261229-hourly-peaks-i2/artifacts/us.csv' USING(station);
SELECT verify(local_day(0,-5) = date '2018-12-31' AND local_day(5,-5)=date '2019-01-01'
    AND local_day(424*24+5,-5)=date '2020-02-29' AND local_day(35064,0)=date '2023-01-01');
SELECT verify((SELECT count(*) FROM h)=31818 AND (SELECT count(*) FROM r)=31818
    AND count(*)=31818 AND count(distinct (station,start_hour))=31818
    AND count(distinct station)=118 AND sum(n)=591043
    AND countif(start_hour>=0 AND start_hour+n<=35064-48 AND z IS NOT NULL
        AND n>=13 AND list_count(depth)=n AND list_min(depth)>=0
        AND list_sum(depth[:6])=0 AND list_sum(depth[-6:])=0 AND depth[7]>0 AND depth[-7]>0
        AND list_count(five)=12*n AND len(five)=12*n AND list_min(five)>=0
        AND list_sum(five)=total AND p30>0 AND p30<=total)=31818) FROM pairs;
-- Recompute all six-bin moving sums on the five-minute grid.
SELECT verify(countif(p30=list_max(list_transform(range(1, len(five)-4),
    lambda i: list_sum(five[i:i+5]))))=31818) FROM pairs;
SELECT verify(count(*)=8898006 AND count(distinct (station,local_date))=8898006
    AND count(distinct station)=1077 AND min(local_date)=date '1996-01-01'
    AND max(local_date)=date '2025-12-31'
    AND countif(month(local_date)=2 AND day(local_date)=29)=6178
    AND countif(hours_in_span=24)=8895961 AND count(precip_mm)=8895961
    AND countif(hours_in_span=24 AND precip_mm>=0)=8895961) FROM daily;

CREATE TEMP TABLE events AS SELECT station,local_day(start_hour+6,z) AS first_wet,
    local_day(start_hour+n-7,z) AS last_wet, band(total/100) AS lower_mm,
    p30/total AS alpha FROM pairs;
COPY (WITH cells AS (SELECT lower_mm, station, month(first_wet) AS m, count(*) AS n
        FROM events GROUP BY ALL),
    support AS (SELECT lower_mm,countif(n>=20) AS cells_ge20 FROM cells GROUP BY ALL)
    SELECT lower_mm,count(*) AS events,count(distinct station) AS stations,
        round(quantile_cont(alpha,0.1),4) AS p10,round(median(alpha),4) AS p50,
        round(quantile_cont(alpha,0.9),4) AS p90,countif(alpha=1) AS at_one,
        countif(last_wet>first_wet) AS crosses_midnight, any_value(cells_ge20) AS cells_ge20
    FROM events JOIN support USING(lower_mm) GROUP BY lower_mm ORDER BY lower_mm)
    TO 'artifacts/events.csv' (HEADER);
COPY (WITH cells AS (SELECT station, month(local_date) AS m, band(round(precip_mm,9)) AS lower_mm,
        count(*) AS n,countif(rain_fills=0) AS observed
        FROM daily WHERE hours_in_span=24 AND precip_mm>0 GROUP BY ALL)
    SELECT lower_mm,sum(n) AS wet_days,sum(observed) AS no_fill_days,
        countif(n>=20) AS cells_ge20,countif(observed>=20) AS no_fill_cells_ge20
    FROM cells GROUP BY lower_mm ORDER BY lower_mm)
    TO 'artifacts/days.csv' (HEADER);
