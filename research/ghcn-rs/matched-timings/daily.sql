-- The timed exporter receives only new native predictions and the public
-- shape of the task. SNOTEL already uses local hours, so its shift is zero.
.bail on
SET threads=1;
CREATE TABLE cases AS FROM read_csv('cases.csv',types={'code':'VARCHAR'});
CREATE VIEW forecasts AS
 SELECT @columns@ FROM read_parquet('@output@/*.parquet',filename=true);
CREATE VIEW hours AS SELECT id,DATE '1980-01-01'+((tick+shift)//24)::INT AS date,h.*
 FROM forecasts h JOIN (SELECT DISTINCT id,code,shift FROM cases) sites USING(code);
COPY (SELECT k.id,k.date,@measures@
 FROM cases k JOIN hours USING(id,date)
 GROUP BY k.id,k.date,paired
 HAVING count(*)=24 AND count(DISTINCT tick)=24 AND count(a)=24
 ORDER BY k.id,k.date)
 TO 'daily.csv' (HEADER);
