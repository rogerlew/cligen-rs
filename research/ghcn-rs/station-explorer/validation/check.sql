CREATE TEMP VIEW links AS FROM 'out/links.parquet';
CREATE TEMP VIEW receipts_out AS FROM 'out/receipts.json';
SELECT if(count(*)=435708 AND count(DISTINCT (network,station,month,parameter))=435708
 AND countif(l.status IS NULL OR e.network IS NULL OR status NOT IN ('linked','partial','observed','unavailable')
 OR (status IN ('linked','partial'))<>(len(receipt_ids)>0)
 OR (status IN ('partial','unavailable') AND len(limitations)=0)
 OR len(receipt_ids)<>list_unique(receipt_ids)
 OR (status='observed' AND (prior_filled>0 OR parameter='mx30_mm_h'))
 OR (network='GHCN' AND family IN ('rain','wet','prev_wet','prev_dry','wind','peak') AND len(receipt_ids)>0)
 OR (family='peak' AND len(receipt_ids)>0))=0,'pass',error('Q2 key or status mismatch')) AS cell_checks
FROM links l FULL JOIN routes e USING(network,station,month,parameter);

WITH matches AS (SELECT network,parameter,unnest(receipt_ids) AS id FROM links)
SELECT if(count(*)=290930 AND count(DISTINCT id)=24
 AND countif(r.network IS DISTINCT FROM m.network OR
 CASE WHEN starts_with(parameter,'tmin') THEN variable<>'Daily minimum temperature'
 WHEN starts_with(parameter,'tmax') THEN variable<>'Daily maximum temperature'
 WHEN starts_with(parameter,'rh') THEN variable<>'Relative humidity'
 WHEN parameter='dew_c' THEN variable<>'Dew point'
 WHEN parameter='daily_precip_mm' THEN variable<>'Daily precipitation'
 WHEN parameter='wind_ms' THEN variable<>'Wind speed'
 WHEN starts_with(parameter,'solar') THEN NOT starts_with(variable,'Solar energy')
 ELSE true END)=0,'pass',error('Q2 evidence scope')) AS scope_checks
 FROM matches m FULL JOIN receipts_out r USING(id);

SELECT if(count(*) FILTER(WHERE network='GHCN' AND family IN ('prev_wet','prev_dry') AND prior_filled>0
 AND filled_hours=0 AND status='unavailable')=213
 AND countif(station='719:OR:SNTL' AND month=4 AND parameter='daily_precip_mm'
 AND status='partial' AND receipt_ids=['s-p8-conus'])=1
 AND countif(station='727:MT:SNTL' AND month=10 AND parameter='wind_ms'
 AND status='partial' AND receipt_ids=['s-n2','s-n4'])=1
 AND countif(station='2170:NV:SNTL' AND parameter='daily_precip_mm' AND status='unavailable')=12
 AND countif(station='734:WA:SNTL' AND month=12 AND parameter='daily_precip_mm'
 AND receipt_ids=['s-p7-conus','s-p8-conus'])=1,
 'pass',error('Q2 route fixtures')) AS exceptions
FROM links JOIN routes USING(network,station,month,parameter);
