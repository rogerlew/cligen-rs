.bail on
SET threads=1;
WITH x AS (SELECT *,date_diff('hour',TIMESTAMP '2000-02-29',local_time) AS j FROM station_hours)
SELECT if(count(*)=336 AND count(startup_prior)=6 AND countif(speed_method=7)=6
 AND countif(bearing_method=7)=6
 AND countif(sid=0 AND j BETWEEN 1 AND 3 AND startup_prior=0 AND speed_method=7 AND bearing_method=7)=3
 AND countif(sid=1 AND j BETWEEN 7 AND 9 AND startup_prior=6 AND speed_method=7 AND bearing_method=7)=3
 AND countif(sid IN (2,3,4) AND speed_method=2)=9
 AND countif(sid=3 AND j=8 AND bearing=360 AND bearing_method=5)=1
 AND countif(sid=5 AND speed_method=4 AND bearing_method=2)=3
 AND countif(sid=6 AND speed_method=4)=48
 AND countif(speed_method=5)=225,'pass',error('policy routing')) AS synthetic FROM x;
