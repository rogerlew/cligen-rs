SELECT IF(count(*)=345906 AND count(distinct(sid,dt))=345906 AND count(distinct sid)=652,1,error('SNOTEL day drift')) FROM potential;
COPY (WITH panels AS (SELECT 'all' panel,* FROM potential UNION ALL SELECT 'ge25mm',* FROM potential WHERE p>=25
 UNION ALL SELECT 'ge50mm',* FROM potential WHERE p>=50), support AS (
 SELECT panel,sid,count(*) wet,countif(complete) tick_days,countif(monotone) valid,countif(agree) consistent FROM panels GROUP BY ALL)
 SELECT panel,count(*) sites,sum(wet) wet,sum(tick_days) tick_days,sum(valid) valid,sum(consistent) consistent,
 countif(consistent>0) any_site,countif(consistent>=20) twenty_site,median(consistent) typical
 FROM support GROUP BY panel ORDER BY panel) TO 'gauge.csv' (HEADER);
