.bail on
SET threads=1;
CREATE TABLE c AS SELECT *,mid-y < -720000 AS severe, fixed_mid-y < -720000 AS fixed_severe,
 oracle_mid-y < -720000 AS oracle_severe,y>720*h100 AS requires_crossing,
 (mid-y)/36000. AS err,(fixed_mid-y)/36000. AS fixed_err
 FROM 'clock.parquet' ORDER BY key,minutes;
CREATE TABLE p AS FROM 'predictions.parquet';
SELECT IF(count(*)=2761 AND bool_and(n=12 AND dates=12 AND targets=1),'pass',error('panel')) AS panel
 FROM (SELECT key,count(*) n,count(DISTINCT minutes) dates,count(DISTINCT y) targets FROM c GROUP BY key);
SELECT IF(count(*)=2761 AND countif(c.truth='burst')=494 AND countif(severe)=41 AND
 countif(severe AND c.truth='burst')=40 AND bool_and(c.truth=p.truth AND mid=fixed_mid AND
 abs(y/36000.-actual)<1e-9 AND abs(mid/36000.-peak)<1e-9 AND abs(c.crps-p.crps)<1e-9 AND
 bursts=256*p_burst),'pass',error('continuity mismatch')) AS original
 FROM c JOIN p USING(key) WHERE minutes=0 AND model='I3';
CREATE TABLE original AS
 SELECT c.*,a.peak AS c0,b.peak AS c1,b.p_burst AS c1_prob,a.station
 FROM c JOIN p a USING(key) JOIN p b USING(key)
 WHERE minutes=0 AND a.model='C0' AND b.model='C1';
CREATE TABLE groups0 AS SELECT *,unnest(['all',truth,if(severe,'severe_'||truth,NULL),
 if(severe AND truth='burst',if(y>best_donor,'severe_short','severe_reachable'),NULL)]) cohort FROM original;
COPY (SELECT cohort,count(*) n,count(DISTINCT station) sites,countif(bursts=0) no_burst,
 countif(matched=0) fallback,countif(observed_cross=y) crossing_max,countif(y>top) above_all,
 countif(y>burst_mid) above_burst_median,countif(y>burst95) above_burst95,
 countif(y>burst_max) above_burst_max,countif(y>best_donor) above_donor_max,
 countif(y>best_cross) above_donor_crossing,countif(reaching=0) no_reach,
 countif(reaching=1) one_reaches,median(reaching) median_reaching,median(burst_donors) median_burst_donors,
 round(avg(bursts/256.),5) i3_prob,round(avg(c1_prob),5) c1_prob,
 round(avg(y/36000.),4) actual,round(avg(err),4) bias,
 round(avg(c0-y/36000.),4) c0_bias,round(avg(c1-y/36000.),4) c1_bias,
 round(avg((oracle_mid-y)/36000.),4) oracle_bias,round(avg((burst_mid-y)/36000.),4) burst_mid_bias,
 round(avg((best_donor-y)/36000.),4) donor_max_bias,
 round(avg(crps),5) crps,round(avg(oracle_crps),5) oracle_crps,
 countif(severe) severe,countif(c0-y/36000. < -20) c0_severe,countif(c1-y/36000. < -20) c1_severe,
 countif(oracle_severe) oracle_severe,countif(oracle_severe AND NOT severe) oracle_new,
 countif(mid-y>720000) high,countif(oracle_mid-y>720000) oracle_high
 FROM groups0 WHERE cohort IS NOT NULL GROUP BY cohort ORDER BY cohort) TO 'support.csv' (HEADER);

-- Preserve all original events, even when the shifted maximum drops to 10 mm or less.
COPY (SELECT c.minutes,count(*) n,countif(c.h100<=1000) lighter,countif(c.truth='isolated') isolated,
 countif(c.truth='burst') burst,countif(c.requires_crossing) requires_crossing,
 countif(c.severe) misses,countif(c.severe AND c.truth='burst') burst_misses,
 countif(c.severe AND o.severe) retained,countif(c.severe AND NOT o.severe) new_misses,
 countif(c.fixed_severe) fixed_misses,countif(c.severe AND c.fixed_severe) common_misses,
 countif(c.oracle_severe) oracle_misses,countif(c.y>c.top) above_all,
 round(avg(c.err),4) bias,round(avg(abs(c.err)),4) mae,round(avg(c.crps),5) crps
 FROM c JOIN original o USING(key) GROUP BY c.minutes ORDER BY c.minutes) TO 'offsets.csv' (HEADER);
CREATE TABLE by_event AS SELECT key,countif(severe) misses,countif(fixed_severe) fixed_misses,
 countif(oracle_severe) oracle_misses,countif(truth='burst') bursts,countif(requires_crossing) crossings,
 min(err) lo,max(err) hi,max(h100)-min(h100) h_range,countif(y>top) above_all,
 countif(severe AND truth='burst') burst_misses
 FROM c GROUP BY key;
COPY (SELECT misses,count(*) events,countif(o.severe) original_severe,
 countif(o.severe AND o.truth='burst') original_burst_miss,sum(e.burst_misses) burst_misses,
 round(avg(e.h_range/100.),4) mean_h_range,round(avg(e.hi-e.lo),4) mean_peak_range
 FROM by_event e JOIN original o USING(key) GROUP BY misses ORDER BY misses) TO 'persistence.csv' (HEADER);
COPY (WITH pairs AS (SELECT a.key,(b.minutes-a.minutes+60)%60 lag_minutes,
 b.severe AS still_severe,b.requires_crossing,b.truth='burst' AS burst,
 b.h100-a.h100 dh,b.err-a.err change_mm_h,b.fixed_err-a.fixed_err fixed_change
 FROM c a JOIN c b USING(key) WHERE a.severe)
 SELECT lag_minutes,count(*) anchors,count(DISTINCT key) events,countif(still_severe) retained,
 countif(requires_crossing) crossings,countif(burst) burst,
 round(avg(dh/100.),4) mean_h_change,round(avg(change_mm_h),4) mean_peak_change,
 round(avg(fixed_change),4) fixed_mean_peak_change
 FROM pairs GROUP BY lag_minutes ORDER BY lag_minutes) TO 'anchors.csv' (HEADER);

-- Compare both clock contexts within the same events. Each event has equal weight.
COPY (WITH paired AS (
 SELECT key,avg(err) FILTER(requires_crossing) e1,avg(err) FILTER(NOT requires_crossing) e0,
 avg(fixed_err) FILTER(requires_crossing) f1,avg(fixed_err) FILTER(NOT requires_crossing) f0,
 avg(severe::INT) FILTER(requires_crossing) m1,avg(severe::INT) FILTER(NOT requires_crossing) m0,
 avg(h100/100.) FILTER(requires_crossing) h1,avg(h100/100.) FILTER(NOT requires_crossing) h0
 FROM c GROUP BY key HAVING bool_or(requires_crossing) AND NOT bool_and(requires_crossing))
 SELECT count(*) events,round(avg(h1),4) h_cross,round(avg(h0),4) h_other,round(avg(e1),4) bias_cross,
 round(avg(e0),4) bias_other,round(avg(e1-e0),4) delta,round(avg(f1-f0),4) fixed_delta,
 countif(e1<e0) lower,countif(f1<f0) fixed_lower,round(avg(m1),6) miss_rate_cross,
 round(avg(m0),6) miss_rate_other FROM paired) TO 'within.csv' (HEADER);
COPY (SELECT o.station,o.key,o.truth,round(o.y/36000.,3) actual,o.h100/100. h,
 round(o.mid/36000.,3) i3,round(o.c0,3) c0,round(o.c1,3) c1,
 o.bursts,o.burst_donors,o.reaching,round(o.burst_mid/36000.,3) burst_median,
 round(o.burst95/36000.,3) burst95,round(o.burst_max/36000.,3) burst_max,
 round(o.best_donor/36000.,3) donor_max,round(o.best_cross/36000.,3) crossing_max,
 round(o.top/36000.,3) all_max,e.misses,e.fixed_misses,e.oracle_misses,e.crossings
 FROM original o JOIN by_event e USING(key) WHERE o.severe ORDER BY o.err,o.key) TO 'misses.csv' (HEADER);

-- Compare the original and shifted predictions without conditioning on a miss.
COPY (WITH shifts AS (
 SELECT c.minutes,abs(c.mid-o.mid)/36000. delta,abs(c.fixed_mid-o.mid)/36000. fixed_delta,
 abs(c.mid-c.fixed_mid)/36000. rematch_delta,c.severe,c.fixed_severe,c.oracle_severe,
 c.severe AND c.requires_crossing AS missed_crossing,c.severe AND c.truth='burst' AS missed_burst,
 c.severe AND NOT c.fixed_severe AS new_on_rematch,c.fixed_severe AND NOT c.severe AS fixed_on_rematch,
 c.severe AND c.fixed_severe AS shared,c.y>c.top AS above_all,greatest(0,c.y-c.top)/36000. deficit
 FROM c JOIN original o USING(key))
 SELECT if(minutes=0,'original','shifted') AS clocks,count(*) n,
 round(avg(delta),4) mean_absolute_change,round(avg(fixed_delta),4) same_donors_change,
 round(avg(rematch_delta),4) rematch_change,countif(severe) misses,countif(missed_crossing) missed_crossing,
 countif(missed_burst) missed_burst,countif(fixed_severe) fixed_misses,countif(shared) shared,
 countif(new_on_rematch) new_on_rematch,countif(fixed_on_rematch) fixed_on_rematch,
 countif(oracle_severe) oracle_misses,countif(above_all) beyond_draws,
 round(max(deficit),4) largest_shortfall
 FROM shifts GROUP BY clocks ORDER BY clocks) TO 'sensitivity.csv' (HEADER);
