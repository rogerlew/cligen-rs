ATTACH '../prior/grading.duckdb' AS before (READ_ONLY);
CREATE TABLE roster AS SELECT s.station,if(existing,'published',s.cohort) AS origin,
 s.station IN (SELECT station FROM 'alignment.parquet' WHERE pass) AS aligned,applied>0 AS extended,
 old.status='ok' AS previously_fit,old.label<>'insufficient' AS previous_evidence,
 now.label<>'insufficient' AS evidence,now.n AS test_months
 FROM sites s LEFT JOIN '../../../20261230-ghcn-eligibility/raw/hourly-candidates.csv' h USING(station)
 JOIN 'uptake.csv' USING(station)
 JOIN (FROM before.grades WHERE model='hybrid' AND measure='depth_mm') old USING(station)
 JOIN (FROM labels WHERE tol=.10 AND model='o7' AND measure='depth_mm') now USING(station);
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND countif(origin='published')=202
 AND countif(aligned)=1014 AND countif(aligned AND extended)=0 AND countif(previously_fit)=1048
 AND countif(previous_evidence)=746,'ok',error('roster')) FROM roster;
COPY (SELECT coalesce(origin,'all') AS cohort,count(*) AS stations,countif(previously_fit) AS previously_fit,
 countif(aligned) AS aligned,countif(extended) AS extended,countif(NOT (aligned OR extended)) AS fallback_only,
 countif(evidence) AS supported,countif(NOT evidence) AS insufficient,countif(evidence AND NOT previous_evidence) AS gains,
 countif(previous_evidence AND NOT evidence) AS losses,sum(coalesce(test_months,0)) AS complete_months
 FROM roster GROUP BY ROLLUP(origin) ORDER BY 1) TO '../../artifacts/national.csv' (HEADER);
COPY (SELECT coalesce(origin,'all') AS cohort,measure,model,countif(label='lower') AS lower_error,
 countif(label='comparable') AS comparable,countif(label='higher') AS higher_error,countif(label='insufficient') AS insufficient
 FROM labels JOIN roster USING(station) WHERE tol=.10 GROUP BY GROUPING SETS ((origin,measure,model),(measure,model))
 ORDER BY 1,2,3) TO '../../artifacts/national-grades.csv' (HEADER);
COPY (SELECT n.measure,old.label AS previous,n.label AS current_grade,count(*) AS stations
 FROM labels n JOIN before.grades old USING(station,measure) WHERE n.tol=.10 AND n.model='o7' AND old.model='hybrid'
 GROUP BY ALL ORDER BY 1,2,3) TO '../../artifacts/national-changes.csv' (HEADER);
ATTACH 'assessment.duckdb' AS assessment;
CREATE OR REPLACE TABLE assessment.roster AS FROM roster ORDER BY station;
CREATE OR REPLACE TABLE assessment.grades AS FROM labels WHERE tol=.10 ORDER BY station,model,measure;
CREATE OR REPLACE TABLE assessment.months AS FROM months ORDER BY station,dt_month;
SELECT IF(count(*)=6462 AND count(DISTINCT(station,measure,model))=6462,'ok',error('national scores')) FROM assessment.grades;
-- These panels test rain alone, so explicitly reconcile them with the temperature roster.
CREATE TABLE bridge AS WITH panels AS (
 SELECT 'development' AS panel,station,station IN (SELECT station FROM '../combined/alignment.parquet' WHERE pass) AS aligned,
 applied>0 AS extended FROM '../../../20261230-ghcn-rain-obstime/raw/uptake.csv'
 UNION ALL SELECT 'validation',station,station IN (SELECT station FROM '../alignment.parquet' WHERE pass),applied>0 FROM '../uptake.csv')
 SELECT panel,station,CASE WHEN aligned THEN 'same_date' WHEN extended THEN 'extended' ELSE 'fallback' END AS source,
 temp_segments>0 AS temp,station IN (SELECT station FROM roster) AS joint
 FROM panels JOIN '../../../20261230-ghcn-eligibility/raw/cases.csv' USING(station) WHERE yr=1996 AND split;
SELECT IF(count(*)=1864 AND count(DISTINCT station)=1864 AND countif(joint)=0,'ok',error('panel overlap')) FROM bridge;
COPY (SELECT panel,source,count(*) AS stations,countif(temp) AS temperature_screen,countif(joint) AS in_joint_roster
 FROM bridge GROUP BY ALL ORDER BY 1,2) TO '../../artifacts/panels.csv' (HEADER);
SELECT IF(count(*)=0,'ok',error('month support changed'))
 FROM (SELECT station,dt_month,depth,wet,peak FROM months WHERE gap=30) a
 FULL JOIN (SELECT station,dt_month,depth,wet,peak FROM before.months WHERE gap=30) b USING(station,dt_month)
 WHERE a.station IS NULL OR b.station IS NULL OR a.depth<>b.depth OR a.wet<>b.wet OR a.peak<>b.peak;
COPY (SELECT measure,old.label AS previous_label,n.label AS o7_label,count(*) AS stations
 FROM (FROM labels WHERE model='d5' AND tol=.10) old JOIN (FROM labels WHERE model='o7' AND tol=.10) n USING(station,measure)
 GROUP BY ALL ORDER BY ALL) TO '../../artifacts/national-d5.csv' (HEADER);
