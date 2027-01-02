-- All depth comparisons here use integer ticks. One millimeter is 360000 ticks.
SET threads=1;
CREATE TEMP TABLE data AS SELECT *,2*p30/p60 concentration,p60/h60 alignment,2*p30/h60 k
 FROM 'scores.parquet' JOIN 'hourly.parquet' USING(id) ORDER BY id;
SELECT IF(count(*)=6604 AND count(distinct id)=6604 AND min(id)=0 AND max(id)=6603 AND
 bool_and(len(fixed)=48 AND list_sum(fixed)=7200000 AND list_max(fixed)=h60 AND
 concentration BETWEEN 1 AND 2 AND alignment BETWEEN 1 AND 2
 AND starts30[1]=t30 AND starts60[1]=t60 AND abs(k-concentration*alignment)<1e-12),'ok',error('invalid score data')) AS checks FROM data;
CREATE TEMP TABLE sweep AS FROM data WHERE id<6600;
COPY (SELECT id,shape,h60/360000 AS fixed_mm,p30/360000 AS rolling30_mm,p60/360000 AS rolling60_mm,
 round(p30/180000,6) AS peak_mm_h,concentration,alignment,k
 FROM data WHERE id>=6600 ORDER BY id) TO 'controls.csv' (HEADER);
CREATE TEMP TABLE templates AS
 SELECT shape,width_min,gap_min,count(distinct phase) phases,
 min(h60) lo,max(h60) hi,min(p30) depth30,min(p60) depth60,
 min(concentration) conc,min(alignment) a_min,max(alignment) a_max,
 min(k) k_min,max(k) k_max,max(1-p30_5/p30) grid_loss,
 max(p30)-min(p30) span30,max(p60)-min(p60) span60
 FROM sweep GROUP BY ALL;
SELECT IF(count(*)=110 AND bool_and(phases=60 AND span30=0 AND span60=0),
 'ok',error('phase sweep')) AS shifts FROM templates;
COPY (SELECT shape,width_min,gap_min,phases,round(lo/360000,6) h60_min_mm,
 round(hi/360000,6) h60_max_mm,round(depth30/360000,6) p30_mm,round(depth60/360000,6) p60_mm,
 round(conc,6) concentration,round(a_min,6) alignment_min,round(a_max,6) alignment_max,
 round(k_min,6) k_min,round(k_max,6) k_max,round(100*grid_loss,6) max_loss_pct_5min
 FROM templates ORDER BY shape,width_min,gap_min) TO 'templates.csv' (HEADER);
COPY (SELECT phase,round(h60/360000,6) fixed_mm,round(p30/360000,6) p30_mm,
 round(p60/360000,6) p60_mm,round(concentration,6) concentration,
 round(alignment,6) alignment,round(k,6) k FROM sweep
 WHERE shape='uniform' AND width_min=20 ORDER BY phase) TO 'phase.csv' (HEADER);

CREATE TEMP TABLE matched AS
 SELECT fixed,count(*) n,count(distinct p30) peaks,count(distinct t30) times,
 count(distinct p60) peaks60,count(distinct t60) times60,
 len(list_reduce(list(starts30 ORDER BY id),lambda a,b: list_intersect(a,b))) common30,
 len(list_reduce(list(starts60 ORDER BY id),lambda a,b: list_intersect(a,b))) common60,
 min(p30) lo,max(p30) hi
 FROM sweep GROUP BY fixed;
COPY (SELECT count(*) sequences,sum(n) cases,countif(n>1) repeated,sum(if(n>1,n,0)) repeated_cases,
 countif(peaks>1) differing_peaks,sum(if(peaks>1,n,0)) differing_peak_cases,
 countif(hi-lo>=180000) span_ge_1_mm_h,sum(if(hi-lo>=180000,n,0)) cases_ge_1_mm_h,
 countif(times>1) differing_starts,sum(if(times>1,n,0)) differing_start_cases,
 countif(common30=0) no_common_start30,countif(common60=0) no_common_start60,
 countif(peaks60>1) differing_peaks60,countif(times60>1) differing_starts60,
 min(hi-lo) FILTER (WHERE hi>lo)/180000 AS min_nonzero_span_mm_h,
 max(hi-lo)/180000 AS max_rate_span_mm_h
 FROM matched) TO 'ambiguity.csv' (HEADER);
COPY (SELECT countif(lo<hi) phase_sensitive_templates FROM templates) TO 'clock.csv' (HEADER);
COPY (SELECT countif(p30>h60) above_two,countif(p30_5<p30) lower_at_five_min,
 round(100*max(1-p30_5/p30),6) max_loss_pct_5min,
 countif(p60_5<p60) lower_hour_at_five_min,round(100*max(1-p60_5/p60),6) max_loss_hour_pct_5min
 FROM sweep) TO 'grid.csv' (HEADER);
COPY (SELECT p30/180000 AS peak_mm_h,count(*) cases,min(id) example_id
 FROM sweep WHERE fixed=(SELECT fixed FROM data WHERE id=6600)
 GROUP BY p30 ORDER BY p30) TO 'two-hours.csv' (HEADER);
