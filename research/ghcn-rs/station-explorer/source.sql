-- Bind logical inputs independently of DuckDB storage layout and file paths.
COPY (
 SELECT 'GHCN' AS network, (SELECT schema_id FROM g.identity) AS schema_id,
 (SELECT sha256(string_agg(to_json(r), chr(10) ORDER BY to_json(r))) FROM g.sources r) AS sources,
 (SELECT sha256(string_agg(to_json(r), chr(10) ORDER BY station)) FROM g.stations r) AS roster
 UNION ALL
 SELECT 'SNOTEL', (SELECT schema_id FROM s.identity),
 (SELECT sha256(string_agg(to_json(r), chr(10) ORDER BY to_json(r))) FROM
 (SELECT to_json(t) AS item FROM s.sources t UNION ALL SELECT to_json(p) FROM s.predictors p) r),
 (SELECT sha256(string_agg(to_json(r), chr(10) ORDER BY station)) FROM s.stations r)
 ORDER BY 1) TO 'sources.csv' (HEADER);
