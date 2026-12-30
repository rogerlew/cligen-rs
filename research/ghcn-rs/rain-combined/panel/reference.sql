-- Reference score computed only from the native truth keys. No comparator input.
CREATE TABLE k AS
 SELECT left(parse_filename(t.filename),11) AS station,hr,truth
 FROM read_parquet('keys/*.parquet',filename=true) t
 SEMI JOIN 'panel.csv' p ON p.station=left(parse_filename(t.filename),11) WHERE truth IS NOT NULL;
SELECT IF(count(*)=82906 AND count(DISTINCT(station,hr))=82906 AND count(DISTINCT station)=48
 AND sum(round(truth*10)::BIGINT)=90615,'ok',error('panel changed')) FROM k;
COPY (SELECT count(*) AS hours,countif(truth>0) AS wet,round(sum(truth),3) AS measured_mm,
 round(avg(truth),9) AS zero_mae,round(sqrt(avg(truth*truth)),9) AS zero_rmse,
 round(-avg(truth),9) AS zero_bias FROM k) TO '../artifacts/panel-reference.csv' (HEADER);
