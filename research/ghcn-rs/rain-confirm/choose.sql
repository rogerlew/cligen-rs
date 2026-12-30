CREATE TABLE unique_cells AS FROM 'windows.csv' WHERE complete_days>=730
 QUALIFY row_number() OVER(PARTITION BY y,x ORDER BY sha256(station))=1;
COPY (FROM unique_cells QUALIFY cohort<>'USC' OR row_number() OVER(PARTITION BY cohort ORDER BY sha256(station))<=512
 ORDER BY station) TO 'sites.csv' (HEADER);
SELECT (SELECT count(*) FROM 'bounds.csv') AS offsets,(SELECT count(*) FROM 'windows.csv') AS supported,count(*) AS cells FROM unique_cells;
