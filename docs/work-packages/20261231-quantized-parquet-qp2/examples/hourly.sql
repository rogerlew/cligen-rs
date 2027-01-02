-- Run in DuckDB in the directory containing a verified station.parquet.
-- Replace the date bounds as needed. Keep the complete daily payload.
COPY (
  SELECT station, date, valid_hours, wet_hours, lit_hours, direction_hours,
         [tmin_c,tmax_c,dewmin_c,dewmax_c,wind_max_ms] AS refs,
         precip_total_mm, solar_mj_m2,
         [hex(temp_q8),hex(rh_q8),hex(dew_q8),hex(precip_q8),
          hex(speed_q8),hex(solar_q8),hex(direction_q8)] AS codes,
         hex(exact_hours) AS exact_hex
  FROM 'station.parquet'
  WHERE date >= DATE '1996-01-01' AND date < DATE '2026-01-01'
  ORDER BY date
) TO 'days.jsonl' (FORMAT JSON);
