CREATE TABLE pool AS SELECT w.*,accepted*1./(hi-lo) AS coverage FROM 'windows.csv' w
 WHERE cohort IN ('USW','USC') AND coverage>=0.20 AND coverage<0.90
 AND NOT EXISTS (SELECT 1 FROM 'prior/sites.csv' s WHERE s.station=w.station AND s.lo<w.hi AND s.hi>w.lo);
CREATE TABLE sample AS FROM pool QUALIFY row_number() OVER(PARTITION BY station ORDER BY sha256('combined-v1/'||station||'/'||first_year))=1;
CREATE TABLE sites AS FROM sample QUALIFY row_number() OVER(PARTITION BY y,x ORDER BY sha256('combined-v1/'||station))=1;
SELECT cohort,count(*),sum(hi-lo),sum(accepted),countif(coverage<0.5),countif(coverage>=0.75),countif(complete_days=0),min(first_year),max(first_year) FROM sites GROUP BY ALL;
COPY (FROM sites ORDER BY station) TO 'sites.csv' (HEADER);
