-- Fix writer order independently of DuckDB's parallel scan scheduling.
SET threads=1;
COPY (FROM q0_stations ORDER BY network,station) TO 'catalog.json' (FORMAT JSON, ARRAY);
-- DuckDB writes HUGEINT as DOUBLE in Parquet. Keep exact integer counts.
COPY (SELECT * REPLACE(wet_days::BIGINT AS wet_days,wet_antecedents::BIGINT AS wet_antecedents,
 dry_antecedents::BIGINT AS dry_antecedents) FROM profiles ORDER BY network,station,month) TO 'monthly.parquet' (COMPRESSION ZSTD);
COPY (SELECT * REPLACE(wet_days::BIGINT AS wet_days) FROM q0_observed_monthly ORDER BY network,station,month) TO 'observed_monthly.parquet' (COMPRESSION ZSTD);
COPY (FROM q0_annual ORDER BY network,station,y) TO 'annual.parquet' (COMPRESSION ZSTD);
COPY (FROM q0_support ORDER BY network,station,y,m) TO 'support.parquet' (COMPRESSION ZSTD);
COPY (SELECT a.network,src.schema_id,src.sources AS sources_sha256,src.roster AS roster_sha256,
 stations,dates,complete_days,leap_days,hours_total,monthly_profiles,support_months
 FROM expected_axis a JOIN 'sources.csv' src USING(network)
 JOIN (SELECT network,count(*) AS monthly_profiles FROM profiles GROUP BY 1) USING(network)
 JOIN (SELECT network,count(*) AS support_months FROM q0_support GROUP BY 1) USING(network)
 ORDER BY network) TO 'inventory.json' (FORMAT JSON, ARRAY);
