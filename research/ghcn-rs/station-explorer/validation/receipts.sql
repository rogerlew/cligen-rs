-- Only aggregate receipts from the frozen independent validation packages.
CREATE TEMP TABLE registry AS
WITH temp AS (SELECT * FROM 'receipts/20261228-temperature-validation/artifacts/summary.csv'
 WHERE (cohort,method) IN (('covered','V14'),('outside','V13'))),
 air AS (SELECT * FROM 'receipts/20261229-snotel-s8-validation/artifacts/extrema.csv'
 WHERE fold='new_joint' AND qc=3 AND model='s8'),
 fields AS (SELECT * FROM (VALUES ('min','minimum'),('max','maximum')) f(code,label))
SELECT 'g-'||lower(replace(t.method,'V','T'))||'-'||code AS id,'GHCN' AS network,
 'Daily '||label||' temperature' AS variable,replace(t.method,'V','T') AS method,
 'Masked temperature gaps' AS gap,'2 Jan 2022 to 2 Jan 2025 UTC' AS period,
 'Station-average daily MAE' AS metric,if(code='min',tmin,tmax) AS value,'°C' AS unit,
 sites||if(cohort='covered',' continental sites',' Alaska and Hawaii sites')||', '||hours||' hidden hours' AS sample,
 if(cohort='covered','Hourly MAE narrowly missed the prespecified comparison. PRISM and ERA5 may reuse gauges.',
 'Outside PRISM. Only two Hawaii stations. ERA5 may reuse observations.') AS limitation,
 '20261228-temperature-validation/artifacts/summary.csv' AS source FROM temp t CROSS JOIN fields
UNION ALL
SELECT 's-s8-'||code,'SNOTEL','Daily '||label||' temperature','S8','Whole-day temperature gaps',
 '2022–2025','Pooled daily MAE',if(code='min',tmin_mae,tmax_mae),'°C',
 sites||' new sites, '||days||' verified days',
 'New joint fold. Verified complete days only. S4 had lower pooled hourly error overall. PRISM and daily controls may reuse station readings.',
 '20261229-snotel-s8-validation/artifacts/extrema.csv' FROM air CROSS JOIN fields
UNION ALL
SELECT 'g-h9-'||metric,'GHCN',if(metric='rh','Relative humidity','Dew point'),'H13 · H9 branch',
 'Internal moisture gaps with PRISM','2015–2017','Station-average hourly MAE',h9,if(metric='rh','percentage points','°C'),
 sites||' continental sites, '||cases||' held hours',
 'Tests the shared H9 branch with T14. Grid products may include target observations.',
 '20261228-humidity-validation/artifacts/summary.csv'
 FROM 'receipts/20261228-humidity-validation/artifacts/summary.csv' WHERE cohort='covered' AND metric IN ('rh','td')
UNION ALL
SELECT 's-'||if(model='guarded','r5','r6')||'-'||scenario,'SNOTEL','Relative humidity',
 if(model='guarded','Guarded R5','R6'),
 if(model='guarded','Internal RH gap','No local RH history')||if(scenario='air',', measured air',', simultaneous air outage'),
 '2022–2025','Station-average hourly MAE',station_mae,'percentage points',
 sites||' reserved sites, '||hours||' positive RH hours',
 'Verified positive RH only. Zero runs and dew-point accuracy are outside this test.',
 '20261229-snotel-humidity-validation/artifacts/primary.csv'
 FROM 'receipts/20261229-snotel-humidity-validation/artifacts/primary.csv'
 WHERE fold='joint' AND model IN ('guarded','r6') AND scenario IN ('air','outage')
UNION ALL
SELECT 's-'||model,'SNOTEL','Wind speed',upper(model),if(model='n2','Internal gaps with local anchors or history','Speed without local history'),
 '2022–2025','Station-average hourly MAE',station_mae,'m/s',sites||' reserved sites, '||hours||' hidden hours',
 'Strong winds tend to be underestimated. This measures scalar speed only.',
 '20261229-snotel-wind-validation/artifacts/primary.csv'
 FROM 'receipts/20261229-snotel-wind-validation/artifacts/primary.csv' WHERE fold='joint' AND model IN ('n2','n4')
UNION ALL
SELECT 's-'||lower(model)||'-'||lower(area),'SNOTEL','Daily precipitation',
 if(model='P8','P8 with P7 fallback','P7'),'Daily gauge outages','2022–2025','Pooled daily MAE',mae_mm,'mm',
 sites||if(area='AK',' reserved Alaska sites, ',' reserved continental sites, ')||labels||' verified days',
 if(area='AK','Small Alaska sample. ',if(model='P8','PRISM may reuse hidden gauges and understate error during real outages. ',''))||'Masked outages only. Does not assess hourly timing, peak rates or natural outage reconciliation.',
 '20261229-snotel-validation/artifacts/overall.csv'
 FROM 'receipts/20261229-snotel-validation/artifacts/overall.csv'
 WHERE fold='both' AND field='daily' AND qc='V' AND (area,model) IN (('CONUS','P8'),('AK','P7'),('CONUS','P7'))
UNION ALL
SELECT 's-'||model||'-'||lower(sensor),'SNOTEL','Solar energy · '||sensor,upper(model),
 if(model='l3','Internal gap in a radiation record','No local radiation history'),
 '2022–2025','Pooled 24-hour energy MAE',mae_mj,'MJ/m²',sites||' reserved sites, '||days||' verified blocks',
 'Interval starts. Matched 24-reading blocks can cross local midnight.'||
 if(sensor='SWINV',' The SWINV record has a short history and large energy discrepancies.',''),
 '20261229-snotel-solar-validation/artifacts/energy.csv'
 FROM 'receipts/20261229-snotel-solar-validation/artifacts/energy.csv'
 WHERE fold='joint' AND stamp='start' AND model IN ('l3','l5')
UNION ALL
SELECT 'g-s2','GHCN','Solar energy','S2','Internal gaps with radiation history','2015–2017',
 'Station-average daily MAE',s2,'MJ/m²',sites||' independent sites with complete hidden days',
 'Complete hidden days only. Adjacent observations help most for short gaps.',
 '20261228-solar-validation/artifacts/paired.csv'
 FROM 'receipts/20261228-solar-validation/artifacts/paired.csv' WHERE cohort='all' AND scope='daily-MJ'
UNION ALL
SELECT 'g-'||lower(arm),'GHCN','Solar energy',arm,'Radiation history withheld','2019–2021',
 'Station-average daily MAE',station_mae,'MJ/m²',stations||' withheld sites, '||cases||' days',
 'Full-station transfer test. F0 scores the full uncorrected ERA5 series, not just fallback hours.',
 '20261228-solar-forcing/artifacts/confirm-summary.csv'
 FROM 'receipts/20261228-solar-forcing/artifacts/confirm-summary.csv' WHERE scope='daily' AND arm IN ('F0','F4');
UPDATE registry SET source='docs/work-packages/'||source;
SELECT if(count(*)=24 AND count(DISTINCT id)=24 AND countif(NOT isfinite(value) OR value<=0 OR sample IS NULL)=0,
 'pass',error('Q2 receipt inventory')) AS receipt_gate FROM registry;
