-- Use only the masked development graph, accepted station bounds and gap metadata.
ATTACH 'panels.duckdb' AS obs (READ_ONLY);
ATTACH '../ghcnh-us.duckdb' AS geo (READ_ONLY);
CREATE TEMP VIEW targets AS SELECT station FROM read_csv(getvariable('roster'))
  WHERE fifty=1 AND element='precipitation';
CREATE TEMP TABLE edges AS
SELECT split_part(src,'.',1) AS target, split_part(dst,'.',1) AS donor,
       split_part(src,'.',2) AS variable, meters
FROM read_csv(getvariable('edges'),header=false,auto_detect=false,
      columns={'src':'VARCHAR','dst':'VARCHAR','meters':'INTEGER'})
WHERE split_part(src,'.',1) IN (FROM targets) AND meters>1000 AND meters<=150000;
CREATE TEMP TABLE bounds AS
SELECT station,eligible,greatest(first_hour,timestamp '2019-01-01 08:00') AS a,
       least(last_hour+interval '1 hour',timestamp '2022-01-01 08:00') AS b
FROM obs.quality WHERE element='precipitation' AND station IN (SELECT donor FROM edges);
CREATE TEMP TABLE coverage AS
SELECT bounds.station,eligible,date_diff('hour',a,b)-coalesce(sum(
  date_diff('hour',greatest(g.first_hour,a),least(g.last_hour+interval '1 hour',b))) FILTER (WHERE g.station IS NOT NULL),0) AS accepted
FROM bounds LEFT JOIN obs.gaps g ON g.station=bounds.station AND g.element='precipitation' AND g.last_hour>=a AND g.first_hour<b
WHERE a<b
GROUP BY bounds.station,eligible,a,b;
CREATE TEMP TABLE network AS
WITH candidates AS (
 SELECT target,donor,meters,eligible,accepted
 FROM edges JOIN coverage ON donor=station
 WHERE (variable='precipitation' AND eligible)
 OR (variable='temperature' AND NOT eligible AND 100*accepted>=95*26304)
), ranked AS (
 SELECT *, row_number() OVER (PARTITION BY target ORDER BY meters,donor) AS expanded_rank,
 countif(eligible) OVER (PARTITION BY target ORDER BY meters,donor) AS original_rank
 FROM candidates
)
SELECT target,donor,meters,eligible,accepted,(eligible AND original_rank<=8) AS original,expanded_rank<=8 AS expanded
FROM ranked WHERE expanded_rank<=8 OR (eligible AND original_rank<=8);
SELECT target,donor,meters,eligible,accepted,original,expanded,
       t.lon AS x0,t.lat AS y0,d.lon AS x1,d.lat AS y1
FROM network JOIN geo.stations t ON target=t.station JOIN geo.stations d ON donor=d.station
ORDER BY target,meters,donor;
