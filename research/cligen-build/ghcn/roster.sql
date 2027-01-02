-- No assumed-zero scenario enters the selected roster.
CREATE TEMP TABLE candidates AS
 SELECT station,IF(paired_hours>=87660,'hourly','daily') AS cohort,
 IF(cohort='hourly',checked_start,daily_first*24) AS lo,
 IF(cohort='hourly',checked_start+checked_hours,(daily_first+daily_span)*24) AS hi
 FROM 'cases.csv' WHERE yr=1996 AND split AND (paired_hours>=87660 OR daily_valid>0);
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND countif(cohort='hourly')=421,
 'ok',error('eligibility')) FROM candidates;
COPY (SELECT r.*,round((lat+90)*4)::INT y,round((lon+180)*4)::INT x,offset_hours
 FROM candidates r JOIN 'stations.csv' USING(station) JOIN 'offsets.csv' USING(station) ORDER BY station)
 TO 'base.csv' (HEADER);
