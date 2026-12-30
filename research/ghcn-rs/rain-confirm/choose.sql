CREATE TABLE unique_cells AS FROM 'windows.csv' WHERE complete_days>=730
 QUALIFY row_number() OVER(PARTITION BY y,x ORDER BY sha256(station))=1;
COPY (FROM unique_cells QUALIFY cohort<>'USC' OR row_number() OVER(PARTITION BY cohort ORDER BY sha256(station))<=512
 ORDER BY station) TO 'sites.csv' (HEADER);
SELECT (SELECT count(*) FROM 'bounds.csv') AS offsets,(SELECT count(*) FROM 'windows.csv' WHERE complete_days>=730) AS supported,count(*) AS cells FROM unique_cells;
SELECT IF(count(*)=698 AND count(DISTINCT station)=698 AND count(DISTINCT(y,x))=698
 AND countif(cohort='USC')=512 AND countif(starts_with(station,'USW'))=186
 AND min(complete_days)>=730 AND sum(hi-lo)=29737056 AND sum(accepted)=27999369
 AND sum(complete_days)=1142629,'ok',error('target calendar')) FROM 'sites.csv';
