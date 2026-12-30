-- Only the released aggregate receipt and public run identity enter this table.
CREATE TABLE registered AS SELECT run,request_sha256,truth,native,masked,workers,method
 FROM read_json_auto('../artifacts/receipts/*.identity');
SELECT IF(count(*)=2 AND count(DISTINCT run)=2 AND count(DISTINCT (truth,native,masked))=1
 AND bool_and(workers=8 AND method='MICE'),'ok',error('request mismatch')) FROM registered;
CREATE TABLE released AS SELECT r.method,hours,sites,precip_mm.mae AS mae,precip_mm.rmse AS rmse,
 precip_mm.bias AS bias,elapsed_ms/1000. AS batch_seconds
 FROM read_json_auto('../artifacts/receipts/????????-????-????-????-????????????.json',union_by_name=true) r
 JOIN registered USING(request_sha256,method)
 WHERE status='ok';
SELECT IF(count(*)=1 AND bool_and(hours=81560 AND sites=48 AND abs(bias)<=mae AND mae<=rmse AND batch_seconds>0),
 'ok',error('no matched aggregate')) FROM released;
COPY (WITH metrics AS (
 SELECT method,mae,rmse,bias,batch_seconds FROM released
 UNION ALL SELECT model,mae,rmse,bias,if(model='O5',(SELECT median(seconds) FROM '../artifacts/native-timing.csv' WHERE workers=8),NULL)
 FROM '../artifacts/hourly.csv' WHERE scope='targeted' AND model IN ('D5','O5','O7') AND sites=48 AND hours=81560
 UNION ALL SELECT 'zero',zero_mae,zero_rmse,zero_bias,NULL FROM '../artifacts/panel-reference.csv')
 SELECT method,hours,round(mae,7) AS mae,round(rmse,7) AS rmse,round(bias,7) AS bias,measured_mm,
 if(method='zero',0,round(measured_mm+hours*bias,2)) AS estimated_mm,
 if(method='zero',0,round(100*(1+hours*bias/measured_mm),3)) AS pct_reported,batch_seconds
 FROM metrics CROSS JOIN '../artifacts/panel-reference.csv' ORDER BY method) TO '../artifacts/comparison.csv' (HEADER);
