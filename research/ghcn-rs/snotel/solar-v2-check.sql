.bail on
SET threads=2;
SET memory_limit='1200MB';
SELECT if(count(*)=1 AND bool_and(archive='SNOTEL-solar-development-v2' AND interior=3 AND external=5
 AND awdb_epoch_hours=date_diff('hour',TIMESTAMP '1970-01-01',TIMESTAMP '1980-01-01')),
 'pass',error('metadata or interval origin')) AS policy FROM metadata;
-- A reported midnight belongs to the new day, even at a leap boundary.
WITH fixture(local_stamp,expected) AS (VALUES
 (TIMESTAMP '1996-01-01 00:00',140256),(TIMESTAMP '2000-02-29 00:00',176736),
 (TIMESTAMP '2000-03-01 00:00',176760),(TIMESTAMP '2021-12-31 23:00',368183),
 (TIMESTAMP '2022-01-01 00:00',368184))
 SELECT if(bool_and(date_diff('hour',TIMESTAMP '1970-01-01',local_stamp)-awdb_epoch_hours=expected
 AND TIMESTAMP '1980-01-01'+expected*INTERVAL 1 HOUR=local_stamp),
 'pass',error('midnight or leap day')) AS clock FROM fixture CROSS JOIN metadata;

WITH bounds AS (SELECT sid,min(t) FILTER(q>0) AS a,max(t) FILTER(q>0)+1 AS b,
 min(t) AS lo,max(t)+1 AS hi,count(*) AS n FROM samples GROUP BY sid)
 SELECT if(count(*)=534 AND countif(a IS DISTINCT FROM r_first OR b IS DISTINCT FROM r_stop
 OR lo<>start_h OR hi<>end_h OR hi-lo<>n OR (kind='measured' AND (lo<>a OR hi<>b))
 OR (kind='modeled' AND (lo<>first_t OR hi<>stop_t)))=0,
 'pass',error('solar channel support')) AS bounds FROM bounds JOIN (SELECT sid,r_first,r_stop,start_h,end_h,first_t,stop_t,kind FROM stations) USING(sid);

-- Recompute from integer hour bins independently of the timestamp view.
CREATE TEMP TABLE expected AS
 SELECT sid,t//24 AS day_index,sum(watts)*0.0036 AS mj,countif(q>0) AS reported,
 countif(q=3) AS verified,bit_or(flags) AS warnings
 FROM samples GROUP BY sid,day_index HAVING count(*)=24;
WITH actual AS (SELECT sid,date_diff('day',DATE '1980-01-01',local_date) AS day_index,
 energy_mj_m2,reported_hours,verified_hours,flags FROM station_days JOIN stations USING(id,kind))
 SELECT if(count(*)=3001908 AND countif(mj IS NULL OR energy_mj_m2 IS NULL OR abs(mj-energy_mj_m2)>1e-9
 OR reported<>reported_hours OR verified<>verified_hours OR warnings<>flags)=0,
 'pass',error('daily energy, grades or flags')) AS daily
 FROM expected FULL JOIN actual USING(sid,day_index);
COPY (SELECT kind,count(*) AS days,countif(flags=0) AS unflagged_days,
 countif(flags&1>0) AS excessive_total,countif(flags&2>0) AS high,countif(flags&4>0) AS dark_spike,
 countif(flags&8>0) AS zero_day,round(max(energy_mj_m2) FILTER(flags=0),5) AS max_unflagged_mj
 FROM station_days GROUP BY kind ORDER BY 1) TO 'reports/warnings.csv' (HEADER);
