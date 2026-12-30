.bail on
SET threads=2;
SET memory_limit='1200MB';
ATTACH 'original.duckdb' AS v1 (READ_ONLY);
-- Match reported observations by physical source timestamp. A v1-only hour must
-- hit the exclusive end of the air record. A new hour must be the air start.
CREATE TEMP TABLE delta AS WITH prior AS (
 SELECT sid,t+1 AS t,watts AS old_value,q AS old_grade FROM v1.samples WHERE q>0),
 current_obs AS (SELECT sid,t,watts,q FROM samples WHERE q>0)
 SELECT sid,t,old_value,old_grade,watts,q,first_t,stop_t FROM prior FULL JOIN current_obs USING(sid,t)
 JOIN stations USING(sid);
SELECT if(count(*)=3009711 AND countif(old_grade IS NULL)=16 AND countif(q IS NULL)=19
 AND countif((old_grade IS NULL AND t<>first_t) OR (q IS NULL AND t<>stop_t)
 OR old_grade<>q OR old_value<>watts)=0,'pass',error('source time migration')) AS readings FROM delta;
COPY (SELECT id,countif(old_grade IS NOT NULL AND q IS NOT NULL) AS common,
 countif(old_grade IS NULL) AS gained_at_start,countif(q IS NULL) AS dropped_at_stop,
 min(t) FILTER(q>0) AS first_t_v2,max(t) FILTER(q>0)+1 AS stop_t_v2 FROM delta JOIN stations USING(sid)
 GROUP BY id ORDER BY id) TO 'reports/boundaries.csv' (HEADER);
-- At sites without peers the chosen L5 policy must reduce to the same ERA5
-- values at the same local hours. Check all fallback rows without a large join.
WITH fallback AS (SELECT sid FROM spatial_support WHERE kind='modeled' AND potential_peers=0),
 prior AS (SELECT sid,count(*) AS n,sum(hash(t,watts,q,flags,method,daylight)) AS h
 FROM v1.samples JOIN fallback USING(sid) GROUP BY sid),
 current_obs AS (SELECT sid,count(*) AS n,sum(hash(t,watts,q,flags,method,daylight)) AS h
 FROM samples JOIN fallback USING(sid) GROUP BY sid)
 SELECT if(count(*)=100 AND sum(n)=13918791,'pass',error('ERA5 fallback')) AS fallback
 FROM prior JOIN current_obs USING(sid,n,h);
