.bail on
SET threads=8;
SET memory_limit='10GB';
CREATE TEMP TABLE sites AS FROM 'inputs.csv';
CREATE TEMP VIEW h AS SELECT * FROM 'hours.parquet';
-- Wet intervals are adjacent in a storm if fewer than six dry hours separate them.
CREATE TEMP TABLE excluded AS
 WITH wet AS (SELECT sid,t,ticks,temp_c,lead_air FROM
 (SELECT sid,t,ticks,temp_c,lead(temp_c) OVER(PARTITION BY sid ORDER BY t) AS lead_air FROM h) WHERE ticks>0),
 starts AS (SELECT *,if(t-lag(t) OVER(PARTITION BY sid ORDER BY t)<=6,0,1) AS flag FROM wet),
 numbered AS (SELECT *,sum(flag) OVER(PARTITION BY sid ORDER BY t) AS event FROM starts),
 storms AS (SELECT sid,event,min(t) first_wet,max(t) last_wet,min(least(temp_c,lead_air)) AS cold FROM numbered GROUP BY 1,2)
 SELECT sid,first_wet,last_wet FROM storms JOIN sites USING(sid)
 WHERE first_wet<first_t+6 OR last_wet+6>=stop_t OR cold<=3;
CREATE TEMP TABLE selected AS
 WITH months AS (SELECT sid,m,min(t) a,max(t)+1 b,count(*) n,max(ticks) peak,
 date '1996-01-01'+m*interval 1 month AS stamp FROM h GROUP BY sid,m)
 SELECT station,sid,m,a,b,peak FROM months JOIN sites USING(sid)
 WHERE months.n=24*day(last_day(stamp)) AND b<stop_t AND NOT EXISTS
 (SELECT 1 FROM excluded e WHERE e.sid=months.sid AND e.first_wet<=b AND e.last_wet>=a);
COPY (FROM selected ORDER BY station,m) TO 'selected.csv' (HEADER);
COPY (SELECT station,count(m) eligible,countif(peak>0) wet,count(DISTINCT m%12) AS months,sum(peak) peak_sum
 FROM sites LEFT JOIN selected USING(station) GROUP BY 1 ORDER BY eligible,station) TO 'support.csv' (HEADER);
SELECT count(*),countif(wet=0),min(wet),median(wet),max(wet),sum(wet),sum(eligible) FROM 'support.csv';
