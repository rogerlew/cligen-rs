.bail on
SET threads=1;
CREATE TABLE expected AS SELECT panel,id,local_day,x,y FROM 'visible.parquet';
CREATE TABLE answers AS FROM 'truth.csv';
CREATE TABLE cases AS FROM 'keys.csv';
CREATE TABLE frozen AS FROM 'native.csv';
SELECT if(count(*)=35966 AND count(*)=count(DISTINCT(panel,id,local_day))
 AND count(*)=(SELECT count(*) FROM frozen),'pass',error('native keys'))
 FROM cases JOIN frozen USING(panel,id,local_day);
-- Native fits only replace hidden values. Keep the visible observations as given.
CREATE TABLE candidate AS SELECT panel,id,local_day,coalesce(p,x) p,coalesce(q,y) q
 FROM expected LEFT JOIN frozen USING(panel,id,local_day) ORDER BY panel,id,local_day;
