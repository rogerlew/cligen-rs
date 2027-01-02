.bail on
-- Pass the key-specific Parquet paths via the CLI. Do not attach the inputs.
SET threads=6;
CREATE TABLE answers AS SELECT block,t,field,mm,qc FROM read_parquet(getvariable('paths')) ORDER BY block,field,t;
CREATE VIEW observed AS FROM answers WHERE qc='V';
CREATE VIEW complete_direct_days AS
 SELECT block,t//24*24 AS day_h,sum(mm) AS observed_mm,countif(mm>0) AS wet_hours,max(mm) AS peak_mm
 FROM observed WHERE field='direct' GROUP BY 1,2 HAVING count(*)=24 AND count(DISTINCT t)=24;
CHECKPOINT;
