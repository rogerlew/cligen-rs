-- Run in the pilot output directory with DuckDB 2.0.1.
SET threads = 1;
CREATE TEMP TABLE measurements AS FROM read_csv('blocks.csv',header=true);
SELECT IF(count(*)=8640 AND count(DISTINCT (deck, seq,block_id,arm))=8640,
    true,error('missing or repeated response')) FROM measurements;
CREATE TEMP TABLE contrasts AS
SELECT x.deck, x.seq, x.block_id, x.profile, x.mm, x.start_min,
       x.arm, y.arm AS reference, m.metric, m.test, m.base
FROM measurements x JOIN measurements y USING(deck,seq,block_id,profile,mm,start_min),
LATERAL (VALUES ('runoff', x.runoff,y.runoff), ('peak',x.peak,y.peak),
                ('sediment',x.sediment,y.sediment)) m(metric,test,base)
WHERE y.arm=IF(x.arm='hour','fine','hour') AND x.arm<>'fine';
SELECT IF(count(*)=23328 AND count(test)=count(*) AND count(base)=count(*),
    true,error('unpaired responses')) FROM contrasts;
COPY (
 SELECT deck, reference, arm, panel, metric, count(*) AS blocks,
   sum(base) AS reference_sum, sum(test) AS test_sum,
   100*sum(abs(test-base))/nullif(sum(base),0) AS error_pct,
   100*sum(test-base)/nullif(sum(base),0) AS bias_pct,
   max(abs(test-base)) AS max_abs,
   count(*) FILTER (WHERE base=0 AND test>0) AS false_positive,
   count(*) FILTER (WHERE base>0 AND test=0) AS lost,
   count(*) FILTER (WHERE base>0) AS positives
 FROM contrasts CROSS JOIN (VALUES ('all'),('heavy'),('burst')) s(panel)
 WHERE panel='all' OR (panel='heavy' AND mm>=20) OR (panel='burst' AND profile='burst')
 GROUP BY ALL ORDER BY deck,panel,arm,metric
) TO 'metrics.csv' (HEADER);
COPY (
 SELECT *, abs(test-base) AS err FROM contrasts
 QUALIFY row_number() OVER (PARTITION BY deck,arm,metric
 ORDER BY abs(test-base) DESC,seq,block_id)=1
 ORDER BY deck,arm,metric
) TO 'worst.csv' (HEADER);
