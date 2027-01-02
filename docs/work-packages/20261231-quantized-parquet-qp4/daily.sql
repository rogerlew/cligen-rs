-- Run from a directory containing a link named delivery to the checked release.
-- All sums and extrema refer to in-span hours only.
CREATE TEMP VIEW weather_days AS
SELECT network,station,date,valid_hours,bit_count(valid_hours) AS hours,
       precip_total_mm,solar_mj_m2,tmin_c,tmax_c,rhmin_pct,rhmax_pct,wind_mean_ms
FROM read_parquet('delivery/stations/*.parquet');
CREATE TEMP VIEW complete_days AS FROM weather_days WHERE valid_hours=16777215;
-- Example local daily series. No hourly arrays or custom decoder required.
COPY (SELECT network,station,date,precip_total_mm,solar_mj_m2,tmin_c,tmax_c
      FROM complete_days WHERE (network,station) IN (('GHCN','USW00000209'),('SNOTEL','2170:NV:SNTL'))
      AND date BETWEEN DATE '2020-02-28' AND DATE '2020-03-01'
      ORDER BY network,station,date) TO 'days.parquet' (COMPRESSION ZSTD);
