-- Run from raw/hourly/national. Compare only the nine development sites.
SET memory_limit='6GB';
ATTACH 'panels.duckdb' AS obs (READ_ONLY);
ATTACH 'masked.duckdb' AS masked (READ_ONLY);
ATTACH 'development.duckdb' AS dev (READ_ONLY);
ATTACH '../region/panels.duckdb' AS pilot (READ_ONLY);
ATTACH '../region/masked.duckdb' AS pilot_mask (READ_ONLY);
ATTACH '../region/development.duckdb' AS pilot_dev (READ_ONLY);
CREATE TEMP TABLE sites AS FROM pilot.processed;
SELECT IF((SELECT count(*) FROM sites)=9,'ok',error('missing reference')) AS regional;
CREATE TEMP TABLE differences AS
WITH quality AS (FROM obs.quality WHERE station IN (FROM sites)),
gaps AS (FROM obs.gaps WHERE station IN (FROM sites)),
panels AS (FROM obs.panels WHERE station IN (FROM sites)),
inputs AS (FROM masked.inputs WHERE station IN (FROM sites)),
blocks AS (FROM masked.blocks WHERE station IN (FROM sites)),
answers AS (FROM dev.answers WHERE station IN (FROM sites))
SELECT 'quality' AS source,count(*) AS n FROM
 ((FROM quality EXCEPT ALL FROM pilot.quality) UNION ALL (FROM pilot.quality EXCEPT ALL FROM quality))
UNION ALL SELECT 'gaps',count(*) FROM
 ((FROM gaps EXCEPT ALL FROM pilot.gaps) UNION ALL (FROM pilot.gaps EXCEPT ALL FROM gaps))
UNION ALL SELECT 'panels',count(*) FROM
 ((FROM panels EXCEPT ALL FROM pilot.panels) UNION ALL (FROM pilot.panels EXCEPT ALL FROM panels))
UNION ALL SELECT 'inputs',count(*) FROM
 ((FROM inputs EXCEPT ALL FROM pilot_mask.inputs) UNION ALL (FROM pilot_mask.inputs EXCEPT ALL FROM inputs))
UNION ALL SELECT 'blocks',count(*) FROM
 ((FROM blocks EXCEPT ALL FROM pilot_mask.blocks) UNION ALL (FROM pilot_mask.blocks EXCEPT ALL FROM blocks))
UNION ALL SELECT 'development',count(*) FROM
 ((FROM answers EXCEPT ALL FROM pilot_dev.answers) UNION ALL (FROM pilot_dev.answers EXCEPT ALL FROM answers));
FROM differences ORDER BY source;
SELECT IF(sum(n)=0,'ok',error('national and regional outputs differ')) AS parity FROM differences;
