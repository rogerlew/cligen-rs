-- Evidence for the reviewed episode. Include the two unmodified boundary reports.
SET VARIABLE files=(SELECT list('screen/'||donor||'/panels.parquet') FROM links
 WHERE station='USW00093984' AND element='temperature');
CREATE TEMP TABLE episode AS
 WITH neighbors AS (
 SELECT hr,median(vals[hr-a+1]) AS neighbor_c,count(vals[hr-a+1]) AS donors
 FROM read_parquet(getvariable('files')),range(285148,285184) i(hr)
 WHERE element='temperature' GROUP BY hr)
 SELECT utc_start,local_date,obs_temp_c,temp_c,obs_rh_pct,rh_pct,obs_dew_c,dew_c,review_mask,fill_mask,
 n.donors,n.neighbor_c,g.temperature_2m AS era_c,g.dew_point_2m AS era_dew_c,
 p.lo[1+((utc_start+interval '12 hours')::DATE-date '1996-01-01')] AS prism_min_c,
 p.hi[1+((utc_start+interval '12 hours')::DATE-date '1996-01-01')] AS prism_max_c,
 n.hr BETWEEN 285149 AND 285182 AS reviewed
 FROM hourly h JOIN neighbors n ON date_diff('hour',TIMESTAMP '1980-01-01',utc_start)=n.hr
 JOIN 'grid/485_330.parquet' g ON n.hr=g.hr JOIN 'prism/grid.parquet' p ON h.station=p.station
 WHERE h.station='USW00093984';
SELECT IF(count(*)=36 AND countif(reviewed)=34 AND bool_and(donors=8 AND obs_dew_c=dew_c AND abs(dew_c-era_dew_c)<3
 AND CASE WHEN reviewed THEN (review_mask&7)=3 AND (fill_mask&7)=3 AND obs_temp_c-neighbor_c>=10
 AND abs(temp_c-neighbor_c)<4 AND abs(temp_c-era_c)<4 AND rh_pct BETWEEN 0 AND 100
 ELSE temp_c=obs_temp_c AND rh_pct=obs_rh_pct AND review_mask=0 END),'ok',error('Temple checks')) FROM episode;
COPY (FROM episode ORDER BY utc_start) TO '../artifacts/temple.csv' (HEADER);
