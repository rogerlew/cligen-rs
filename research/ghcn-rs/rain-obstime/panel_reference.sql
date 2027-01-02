-- Native scorer only. Use all accepted hidden hours, regardless of gap completeness.
CREATE TABLE k AS SELECT left(parse_filename(t.filename),11) AS station,hr,truth
 FROM read_parquet('prior/keys/*.parquet',filename=true) t
 SEMI JOIN 'panel.csv' p ON p.station=left(parse_filename(t.filename),11) WHERE truth IS NOT NULL;
SELECT IF(count(*)=81560 AND count(DISTINCT(station,hr))=81560 AND count(DISTINCT station)=48
 AND sum(round(truth*10)::BIGINT)=130089,'ok',error('changed panel')) FROM k;
COPY (SELECT count(*) AS hours,countif(truth>0) AS wet,round(sum(truth),3) AS measured_mm,
 round(avg(truth),9) AS zero_mae,round(sqrt(avg(truth*truth)),9) AS zero_rmse,
 round(-avg(truth),9) AS zero_bias FROM k) TO '../artifacts/panel-reference.csv' (HEADER);
