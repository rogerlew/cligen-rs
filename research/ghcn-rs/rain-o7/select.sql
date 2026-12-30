CREATE TABLE sites AS SELECT *,accepted/(hi-lo) AS coverage FROM 'windows.csv' WHERE coverage>=0.20
 QUALIFY row_number() OVER(PARTITION BY station ORDER BY coverage>=0.90,sha256('o7-v1/'||station||'/'||first_year))=1;
SELECT cohort,coverage>=0.9 AS high,count(*),sum(hi-lo),sum(accepted),sum(complete_days),min(first_year),max(first_year)
 FROM sites GROUP BY ALL;
COPY (FROM sites ORDER BY station) TO 'sites.csv' (HEADER);
