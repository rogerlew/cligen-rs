-- Run in raw/ using only previously validated aggregate receipts.
CREATE TABLE reference AS FROM '../artifacts/panel-reference.csv';
CREATE TABLE external_metrics AS SELECT method,request_sha256,hours,sites,
  precip_mm.mae AS mae,precip_mm.rmse AS rmse,precip_mm.bias AS bias,
  elapsed_ms/1000. AS batch_seconds
 FROM read_json_auto('../artifacts/receipts/????????-????-????-????-????????????.json',union_by_name=true)
 WHERE status='ok';
SELECT IF(count(*)>=1 AND count(DISTINCT method)=count(*) AND bool_and(hours=82906 AND sites=48
 AND abs(bias)<=mae AND mae<=rmse AND batch_seconds>0),'ok',error('unmatched release')) FROM external_metrics;
COPY (WITH metrics AS (
 SELECT method,mae,rmse,bias,batch_seconds FROM external_metrics
 UNION ALL SELECT 'D5',mae,rmse,bias,(SELECT median(seconds) FROM '../artifacts/native-timing.csv' WHERE workers=8)
 FROM '../artifacts/hourly.csv' WHERE scope='panel' AND model='D5' AND stations=48 AND hours=82906
 UNION ALL SELECT 'zero',zero_mae,zero_rmse,zero_bias,NULL FROM reference)
 SELECT method,hours,round(mae,7) AS mae,round(rmse,7) AS rmse,round(bias,7) AS bias,measured_mm,
 if(method='zero',0,round(measured_mm+hours*bias,2)) AS estimated_mm,if(method='zero',0,round(100*(1+hours*bias/measured_mm),3)) AS pct_reported,
 batch_seconds FROM metrics CROSS JOIN reference ORDER BY method) TO '../artifacts/comparison.csv' (HEADER);
