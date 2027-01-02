.bail on
SET threads=2;
SET memory_limit='1200MB';
-- These parity gates apply only to the pinned development snapshot.
SELECT if(count(*)=70017322 AND countif(qs>0)=6803369 AND countif(qd>0)=7800060
 AND sum(hash(s))=645768584042871347081448038,
 'pass',error('v1 samples changed')) AS parity
 FROM (SELECT * EXCLUDE(startup_prior) FROM samples) s;
SELECT if(count(*)=534 AND sum(hash(s))=4961342262576298701953,
 'pass',error('v1 stations changed')) AS panel FROM stations s;
COPY (SELECT kind,speed_method,bearing_method,startup_prior,count(*) AS hours
 FROM station_hours GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/routes.csv' (HEADER);
SELECT if(count(startup_prior)=0 AND countif(speed_method=7 OR bearing_method=7)=0,
 'pass',error('unexpected natural N7 route')) AS applicability FROM 'reports/routes.csv';
