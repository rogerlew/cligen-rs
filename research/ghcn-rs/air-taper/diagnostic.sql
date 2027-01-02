-- Descriptive post-score accounting only. Identify pairs on which the
-- guard changes one or both endpoints. Compare identical cases across arms.
CREATE TEMP TABLE path_check AS
WITH levels AS (
 SELECT station,idx,max(estimate) FILTER(model='guarded')<>max(estimate) FILTER(model='plain') AS touched
 FROM hourly WHERE metric='air' GROUP BY station,idx
)
SELECT a.station,a.idx,a.touched OR b.touched AS affected
FROM levels a JOIN levels b ON a.station=b.station AND a.idx=b.idx+1;
CREATE TEMP TABLE compared AS
SELECT zone,station,idx,affected,max(abs(pred-obs)) FILTER(model='guarded') guarded,
 max(abs(pred-obs)) FILTER(model='plain') plain,max(abs(pred-obs)) FILTER(model='hard') hard
FROM cases JOIN path_check USING(station,idx)
WHERE metric='air' AND direction='all' AND zone IN ('air_switch','adjoining')
GROUP BY ALL;
SELECT IF(countif(zone='air_switch')=305 AND countif(zone='adjoining')=1860 AND
 bool_and(affected OR guarded=plain),'ok',error('endpoint classification')) FROM compared;
COPY (SELECT zone,affected,count(*) pairs,count(DISTINCT station) sites,
 round(avg(hard),6) hard_mae,round(avg(plain),6) plain_mae,round(avg(guarded),6) guarded_mae
 FROM compared GROUP BY ALL ORDER BY zone,affected) TO 'guard.csv' (header);
