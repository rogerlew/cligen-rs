-- AWDB fixed local hours, 1980 epoch. Wind labels the end, solar the start.
WITH axis AS (SELECT t, timestamp '1980-01-01' + t*interval 1 hour AS h
 FROM range(140256,368184) a(t))
SELECT if(count(*)=227928 AND min(h)='1996-01-01' AND max(h)='2021-12-31 23:00'
 AND countif(month(h)=2 AND day(h)=29)=168
 AND countif(date_diff('day',date '1980-01-01',h)<>t//24 OR hour(h)<>t%24)=0
 AND date_diff('hour',date '1970-01-01',date '1980-01-01')=87648,
 'pass',error('local axis')) AS calendar FROM axis;
WITH test AS (SELECT i,t FROM range(5) a(i),range(24) b(t)),
 samples AS (SELECT i,if(i=3 AND t=23,22,t) AS h FROM test
 WHERE NOT (i=1 AND t=0 OR i=2 AND t=23 OR i=4 AND t=12)),
 days AS (SELECT i FROM samples GROUP BY i HAVING count(*)=24 AND count(DISTINCT h)=24)
SELECT if(list(i)=[0],'pass',error('incomplete boundary, missing or duplicate')) AS eligibility FROM days;
