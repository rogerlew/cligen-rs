.bail on
SET threads=1;
-- Trusted tables: expected(panel,id,local_day,x,y), cases(...,second_field)
-- and answers(...,x,y). Candidate: ordered daily rows with p and q.
CREATE MACRO valid(p,x,y) AS isfinite(p) AND p BETWEEN x AND y;
CREATE MACRO delta(a,b) AS ((a-b+540)%360)-180;
SELECT if(list(name ORDER BY cid)=['panel','id','local_day','p','q']
 AND list(type ORDER BY cid)=['VARCHAR','VARCHAR','DATE','DOUBLE','DOUBLE'],
 'pass',error('output_invalid')) AS shape FROM pragma_table_info('candidate');
CREATE TABLE joined AS
 SELECT coalesce(e.panel,o.panel) panel,coalesce(e.id,o.id) id,
 coalesce(e.local_day,o.local_day) local_day,e.x,e.y,o.p,o.q,
 e.n IS NOT NULL AND o.n IS NOT NULL AS aligned
 FROM (SELECT *,row_number() OVER(ORDER BY panel,id,local_day) n FROM expected) e
 FULL JOIN (SELECT *,row_number() OVER() n FROM candidate) o USING(panel,id,local_day,n);
SELECT if(count(*)>0 AND count(*)=count(DISTINCT(panel,id,local_day)) AND countif(
 NOT aligned OR panel IS NULL OR id IS NULL OR local_day IS NULL OR
 panel NOT IN ('temperature','solar','wind') OR
 (p IS NOT NULL AND NOT coalesce(CASE panel
 WHEN 'temperature' THEN valid(p,-100,100)
 WHEN 'wind' THEN valid(p,0,150)
 ELSE valid(p,0,129.6) END,false)) OR
 (q IS NOT NULL AND NOT coalesce(CASE panel
 WHEN 'temperature' THEN valid(q,-100,100) AND p<=q
 WHEN 'wind' THEN valid(q,0,360) ELSE false END,false)))=0,
 'pass',error('output_invalid')) AS exact_axis FROM joined;
WITH visible AS (SELECT panel,id,count(x) a,count(y) b,
 countif(abs(p-x)<=CASE WHEN panel='temperature' THEN 0.3 ELSE 0.1 END) good_a,
 countif(CASE WHEN panel='wind' THEN abs(delta(q,y))<=1 ELSE abs(q-y)<=0.3 END) good_b
 FROM joined GROUP BY 1,2)
SELECT if(countif(a=0 OR (panel<>'solar' AND b=0) OR coalesce(good_a,0)*100<98*a OR coalesce(good_b,0)*100<98*b)=0,
 'pass',error('input_invalid')) AS agreement FROM visible;
CREATE TABLE scored AS SELECT panel,id,local_day,second_field,
 a.x truth,a.y companion,j.p,j.q,j.x visible_x,j.y visible_y
 FROM cases JOIN answers a USING(panel,id,local_day) JOIN joined j USING(panel,id,local_day);
SELECT if(count(*)=(SELECT count(*) FROM cases) AND count(*)=(SELECT count(*) FROM answers)
 AND count(*)=count(DISTINCT(panel,id,local_day)) AND countif(
 second_field IS NULL OR second_field<>(companion IS NOT NULL) OR visible_x IS NOT NULL
 OR visible_y IS NOT NULL OR NOT coalesce(isfinite(truth),false) OR p IS NULL
 OR (second_field AND (q IS NULL OR NOT isfinite(companion))) OR
 (panel='temperature' AND NOT second_field) OR (panel='solar' AND second_field))=0,
 'pass',error('run_failed')) AS all_keys FROM scored;
COPY (WITH errors AS (
 SELECT panel,id,CASE panel WHEN 'temperature' THEN 'tmin_c' WHEN 'wind' THEN 'wind_ms'
 ELSE 'solar_mj' END AS field,p-truth err FROM scored
 UNION ALL SELECT panel,id,if(panel='wind','wind_deg','tmax_c'),
 if(panel='wind',delta(q,companion),q-companion) FROM scored WHERE second_field)
 SELECT panel,field,count(DISTINCT id) sites,count(*) AS days,avg(err) bias,avg(abs(err)) mae,
 sqrt(avg(err*err)) rmse FROM errors GROUP BY 1,2 ORDER BY 1,2)
 TO 'aggregate.json' (FORMAT json,ARRAY true);
