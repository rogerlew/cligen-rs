.bail on
-- Run with DuckDB from artifacts/. Only published six-decimal aggregates enter.
SET threads=1;
CREATE TEMP VIEW strata AS
 SELECT scenario,model,'region' AS category,region AS cohort,hours,mae FROM 'width.csv'
 UNION ALL SELECT scenario,model,'gap',if(multiday,'multiday','through24'),hours,mae FROM 'duration.csv'
 UNION ALL SELECT scenario,model,'peer',if(has_peers,'available','absent'),hours,mae FROM 'duration.csv'
 UNION ALL SELECT scenario,model,'verified','inclusive',hours,inclusive_mae FROM 'grades.csv' WHERE qr=3
 UNION ALL SELECT scenario,model,'verified','zero',zeros,zero_mae FROM 'grades.csv' WHERE qr=3;
CREATE TEMP TABLE summary AS SELECT scenario,category,cohort,model,sum(hours) AS hours,
 sum(hours*mae)/sum(hours) AS mae FROM strata GROUP BY ALL;
SELECT if(count(*)=96 AND countif(mae IS NULL)=0,'pass',error('missing summary')) AS covered FROM summary;
WITH pairs AS (SELECT scenario,model,category,sum(hours) AS n,sum(hours*mae)/sum(hours) AS overall
 FROM summary WHERE category<>'verified' GROUP BY ALL)
SELECT if(count(*)=36 AND countif(n<>p.hours OR abs(overall-p.mae)>0.000002)=0,
 'pass',error('marginal mismatch')) AS pooled FROM pairs JOIN 'pooled.csv' p USING(scenario,model);
SELECT if(count(*)=24 AND countif(d.pass<>(a.station_mae<b.station_mae AND a.station_mae<c.station_mae)
 OR abs(a.station_mae-b.station_mae-d.delta_simple)>0.000002 OR
 abs(a.station_mae-c.station_mae-d.delta_era)>0.000002)=0,'pass',error('decision mismatch')) AS decisions
 FROM 'decision.csv' d JOIN 'primary.csv' a USING(fold,scenario,model)
 JOIN 'primary.csv' b ON b.fold=d.fold AND b.scenario=d.scenario AND b.model=d.reference
 JOIN 'primary.csv' c ON c.fold=d.fold AND c.scenario=d.scenario AND c.model='r0';
COPY (PIVOT summary ON model USING round(max(mae),3) GROUP BY scenario,category,cohort,hours
 ORDER BY 1,2,3) TO 'diagnostics.csv' (HEADER);
