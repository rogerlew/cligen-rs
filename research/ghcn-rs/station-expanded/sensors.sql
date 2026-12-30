-- Only the four follow-up stations. Temple has its own evidence ledger.
SET threads=3;
CREATE TEMP TABLE flagged AS
 SELECT station,stamp AS utc_start,date_diff('hour',timestamp '1980-01-01',stamp) AS hr,bits,
 'grid/'||round((latitude+90)*4)::INT||'_'||round((longitude+180)*4)::INT||'.parquet' AS grid_file
 FROM sensor_review JOIN stations USING(station),
 LATERAL range(begin_utc,end_exclusive_utc,interval '1 hour') t(stamp)
 WHERE station<>'USW00093984';
SET VARIABLE panels=(SELECT list(DISTINCT 'screen/'||donor||'/panels.parquet') FROM links
 WHERE station IN (SELECT station FROM flagged));
SET VARIABLE cells=(SELECT list(DISTINCT grid_file) FROM flagged);
CREATE TEMP TABLE regional AS
 SELECT station,hr,median(vals[hr-a+1]) FILTER(element='temperature') AS neighbor_c,
 median(vals[hr-a+1]) FILTER(element='dew_point_temperature') AS neighbor_dew_c,
 count(vals[hr-a+1]) FILTER(element='temperature') AS n_temp,
 count(vals[hr-a+1]) FILTER(element='dew_point_temperature') AS n_dew
 FROM (SELECT split_part(filename,'/',2) AS donor,element,a,vals
 FROM read_parquet(getvariable('panels'),filename=true)) p
 JOIN links USING(donor,element) JOIN flagged USING(station) GROUP BY station,hr;
CREATE TEMP TABLE ledger AS
 SELECT h.station,utc_start,local_date,bits,obs_temp_c,temp_c,obs_dew_c,dew_c,obs_rh_pct,rh_pct,review_mask,fill_mask,
 n_temp,neighbor_c,n_dew,neighbor_dew_c,g.temperature_2m AS era_c,g.dew_point_2m AS era_dew_c,
 p.lo[1+((utc_start+interval '12 hours')::DATE-date '1996-01-01')] AS prism_min_c,
 p.hi[1+((utc_start+interval '12 hours')::DATE-date '1996-01-01')] AS prism_max_c
 FROM hourly h JOIN flagged USING(station,utc_start) JOIN regional USING(station,hr)
 JOIN read_parquet(getvariable('cells'),filename=true) g USING(hr) JOIN 'prism/grid.parquet' p USING(station)
 WHERE grid_file=g.filename;
SELECT IF(count(*)=39 AND count(DISTINCT (station,utc_start))=39 AND count(DISTINCT station)=4
 AND countif(bits=7)=34 AND countif(bits=3)=4 AND countif(bits=4)=1
 AND bool_and((review_mask&7)=bits AND (fill_mask&bits)=bits
 AND n_temp>=7 AND n_dew>=7 AND abs(temp_c-neighbor_c)<5 AND abs(dew_c-neighbor_dew_c)<3
 AND CASE WHEN bits&1=0 THEN temp_c=obs_temp_c ELSE abs(obs_temp_c-neighbor_c)>=6 END
 AND CASE WHEN bits&4=0 THEN dew_c=obs_dew_c ELSE abs(obs_dew_c-neighbor_dew_c)>=6 END),
 'ok',error('follow-up sensor review')) FROM ledger;
COPY (FROM ledger ORDER BY station,utc_start) TO '../artifacts/sensors.csv' (HEADER);
